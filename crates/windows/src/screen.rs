//! Brightness of the main display, set on the display itself. Power plans are not involved.
//!
//! A built-in panel answers through the documented WMI brightness classes. Microsoft's page for
//! IOCTL_VIDEO_QUERY_DISPLAY_BRIGHTNESS says that Windows Vista removed it and names them as its
//! replacement. An external monitor answers through the monitor configuration functions (DDC/CI).
//!
//! Both can be slow or never return, so they only run on a helper thread:
//! * A caller waits for `LIMIT` at most and then says that the display did not answer in time.
//! * There is one helper at a time. While it is out, callers hear the same without waiting.
//! * A hung helper is left alone. Ending a thread inside a driver call would leave the monitor
//!   handle and its locks behind. Once the call returns, the helper closes everything it opened.
//!   Its late answer still counts if the displays are the same and it is no older than `FRESH`.
//! * A write that its caller gave up before the one call is never sent, see `Gate`.
use super::{Reading, error, word};
use serde_json::{Value, json};
use std::{
    marker::PhantomData,
    sync::{
        Arc, LazyLock, Mutex, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError},
    },
    thread,
    time::{Duration, Instant},
};
use windows::{
    Win32::{
        Devices::Display::*,
        Foundation::{
            DEVPROPKEY, ERROR_ACCESS_DENIED, ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS, HANDLE,
            LPARAM, RECT,
        },
        Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFOEXW},
        System::Com::{
            CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx,
            CoUninitialize,
        },
        UI::WindowsAndMessaging::MONITORINFOF_PRIMARY,
    },
    core::{BOOL, Error, GUID, PCWSTR, w},
};

/// How long a caller waits for a display. A write waits as long for the call and then for its result.
const LIMIT: Duration = Duration::from_millis(700);
/// How long a reading is used again.
const FRESH: Duration = Duration::from_secs(3);
/// How long a display that keeps missing the limit is left alone.
const PAUSE: Duration = Duration::from_secs(30);
/// Fresh readings after a write, since some monitors report the old value for a moment.
const TRIES: u32 = 5;
const SETTLE: Duration = Duration::from_millis(60);

/// Why there is no value, or why a change did not happen.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Reason {
    NoControl,
    Shared,
    Unnamed,
    /// Fewer steps than whole percentages.
    Coarse,
    /// A value that no whole percentage would restore.
    Between,
    /// The panel lacks the requested level. These are its nearest ones.
    Missing(u32, Vec<u32>),
    Changing,
    Late,
    /// A question failed, with the error code of Windows if there is one.
    Failed(u32),
    /// The call that changes the value failed, and the value is still the old one.
    Refused(u32),
    /// The value can be read, but the monitor did not say that it can be set.
    Unsure,
    /// An earlier question still occupies the helper, so nothing was sent.
    Busy,
    /// The caller gave up before the one call, so nothing was sent.
    NotSent,
    Moved,
    Unconfirmed,
}
impl Reason {
    /// True for what only another display configuration can change.
    fn lasts(&self) -> bool {
        matches!(
            self,
            Self::NoControl | Self::Shared | Self::Unnamed | Self::Coarse
        )
    }
    fn text(&self) -> String {
        match self {
            Self::NoControl => "3: The main display has no brightness control that Windows can use. If its own menu has a DDC/CI option, turn it on and restart RustDeck.".into(),
            Self::Shared => "3: Several monitors share this output, so its brightness does not belong to one display. Extend the desktop instead of duplicating it.".into(),
            Self::Unnamed => "3: Windows does not identify the main display, so its brightness could not be restored safely.".into(),
            Self::Coarse => "3: This monitor has too few brightness steps for exact percentages. Use its own buttons.".into(),
            Self::Between => "3: The display reports a custom value between two whole percentages that cannot be restored here. Change it once with its own buttons.".into(),
            Self::Missing(percent, nearest) => format!(
                "2: This display has no brightness level of exactly {percent}. Nearest: {}.",
                nearest.iter().map(u32::to_string).collect::<Vec<_>>().join(" or ")
            ),
            Self::Changing => "3: The display configuration is changing. Refresh again.".into(),
            Self::Late => "3: The display did not answer in time. Try again, or restart RustDeck if this stays.".into(),
            Self::Failed(0) => "3: The display could not be asked for its brightness. Try again.".into(),
            Self::Failed(code) => format!("3: The display could not be asked for its brightness (0x{code:08X}). Try again."),
            Self::Refused(code) => format!("3: The display refused the new brightness and kept the old one (0x{code:08X}). Its picture mode may not allow a change."),
            Self::Unsure => "3: The monitor did not confirm that its brightness can be set. Nothing was changed. Try again.".into(),
            Self::Busy => "3: The display is still busy with an earlier request. Nothing was changed. Try again.".into(),
            Self::NotSent => "3: The display did not answer in time. Nothing was changed. Try again.".into(),
            Self::Moved => "4: The main display changed. Review again.".into(),
            Self::Unconfirmed => "5: The display did not confirm the new brightness. Check it before you try again.".into(),
        }
    }
}
fn failed(e: Error) -> Reason {
    Reason::Failed(e.code().0 as u32)
}

/// What a display counts in.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Scale {
    /// Lowest and highest value of a monitor, in its own unit.
    Range(u32, u32),
    /// The levels of a panel, sorted. Windows documents them as percentages already.
    Levels(Vec<u32>),
}
impl Scale {
    /// Steps between both ends. 101 percentages need at least 100 of them.
    fn steps(low: u32, high: u32) -> Result<u64, Reason> {
        match high.checked_sub(low) {
            None | Some(0) => Err(Reason::NoControl),
            Some(steps) if steps < 100 => Err(Reason::Coarse),
            Some(steps) => Ok(steps.into()),
        }
    }
    /// The value of the display for a whole percentage. Nothing is rounded to another percentage.
    fn native(&self, percent: u32) -> Result<u32, Reason> {
        match self {
            Self::Range(low, high) => {
                let steps = Self::steps(*low, *high)?;
                Ok(low + ((u64::from(percent.min(100)) * steps + 50) / 100) as u32)
            }
            Self::Levels(levels) if levels.contains(&percent) => Ok(percent),
            Self::Levels(levels) => {
                let below = levels.iter().rfind(|level| **level < percent);
                let above = levels.iter().find(|level| **level > percent);
                let nearest: Vec<_> = below.into_iter().chain(above).copied().collect();
                if nearest.is_empty() {
                    return Err(Reason::NoControl);
                }
                Err(Reason::Missing(percent, nearest))
            }
        }
    }
    /// The percentage to show, but only if requesting it would restore exactly this value.
    fn percent(&self, native: u32) -> Result<u32, Reason> {
        match self {
            Self::Range(low, high) => {
                let steps = Self::steps(*low, *high)?;
                if !(*low..=*high).contains(&native) {
                    return Err(Reason::Between);
                }
                let percent = ((u64::from(native - low) * 100 + steps / 2) / steps) as u32;
                if self.native(percent)? != native {
                    return Err(Reason::Between);
                }
                Ok(percent)
            }
            Self::Levels(levels) if levels.contains(&native) => Ok(native),
            Self::Levels(_) => Err(Reason::Between),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
struct Level {
    scale: Scale,
    native: u32,
}
impl Level {
    fn percent(&self) -> Result<u32, Reason> {
        self.scale.percent(self.native)
    }
}

/// A monitor that shows the main desktop area.
#[derive(Debug, Clone, PartialEq, Eq)]
struct Display {
    /// GDI name, such as \\.\DISPLAY1. It can move to another monitor, so it only finds one.
    area: String,
    /// Device path of the monitor and the owner of the value.
    owner: String,
    built_in: bool,
}
/// The current display configuration, as far as an answer depends on it.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct View {
    /// Adapter and number of the source and the target of every active path.
    active: Vec<[(i32, u32, u32); 2]>,
    /// More than one while the main display is duplicated.
    main: Vec<Display>,
}
impl View {
    /// The one physical display this setting is about.
    fn display(&self) -> Result<&Display, Reason> {
        match self.main.as_slice() {
            [] => Err(Reason::Changing),
            [display] if display.owner.is_empty() => Err(Reason::Unnamed),
            [display] => Ok(display),
            _ => Err(Reason::Shared),
        }
    }
}

/// What a helper says. Times are counted by `clock`.
#[derive(Debug, Clone, PartialEq)]
enum Report {
    Answer(Duration, Result<u32, Reason>),
    /// Whether the monitor lists brightness among its capabilities. Asked once per
    /// configuration and after the value, because some monitors need seconds for it.
    Capable(bool),
    Done(Result<(), Reason>),
}

/// What is known about the current display configuration.
#[derive(Debug, Default)]
struct Memory {
    view: View,
    answer: Option<(Duration, Result<u32, Reason>)>,
    capable: Option<bool>,
    /// Questions in a row that missed the limit, and when the last one did.
    misses: u32,
    missed: Duration,
}
impl Memory {
    /// Another configuration starts without any knowledge.
    fn enter(&mut self, view: &View) {
        if self.view != *view {
            *self = Self {
                view: view.clone(),
                ..Self::default()
            };
        }
    }
    fn learn(&mut self, view: &View, report: &Report) {
        if self.view != *view {
            return;
        }
        match report {
            Report::Answer(at, answer) => self.answer = Some((*at, answer.clone())),
            Report::Capable(capable) => self.capable = Some(*capable),
            Report::Done(_) => {}
        }
    }
    fn miss(&mut self, now: Duration) {
        self.misses += 1;
        self.missed = now;
    }
    /// The answer without asking the display, or None if it has to be asked.
    fn recall(&self, now: Duration, busy: bool) -> Option<Result<u32, Reason>> {
        if self.capable == Some(false) {
            return Some(Err(Reason::NoControl));
        }
        if let Some((at, answer)) = &self.answer {
            let lasts = answer.as_ref().is_err_and(Reason::lasts);
            if lasts || now.saturating_sub(*at) <= FRESH {
                return Some(answer.clone());
            }
        }
        let resting = self.misses > 1 && now.saturating_sub(self.missed) < PAUSE;
        (busy || resting).then_some(Err(Reason::Late))
    }
}

/// Decides once whether a write is sent or given up. Helper and caller both try to take it and
/// only the first one succeeds, so a caller that takes it can promise that nothing was sent.
#[derive(Default)]
struct Gate(AtomicBool);
impl Gate {
    fn take(&self) -> bool {
        !self.0.swap(true, Ordering::AcqRel)
    }
}

/// One physical display while a helper talks to it.
trait Device {
    fn level(&self) -> Result<Level, Reason>;
    /// The only call that changes something. The next `level` decides whether it worked.
    fn set(&self, native: u32) -> Result<(), Reason>;
    /// Whether the display lists brightness among its capabilities, or None if it did not say.
    fn capable(&self) -> Option<bool> {
        Some(true)
    }
}

/// Changes the brightness with one call and confirms it with fresh readings. Also returns the
/// last reading, so nobody has to ask the display again for it.
fn change(
    device: &dyn Device,
    percent: u32,
    same: &dyn Fn() -> bool,
    gate: &Gate,
) -> (Option<Result<u32, Reason>>, Result<(), Reason>) {
    let ready = device.level().and_then(|before| {
        before.percent()?; // Undo has to be able to request this value again.
        Ok((before.scale.native(percent)?, before))
    });
    let (native, before) = match ready {
        Ok(ready) => ready,
        Err(reason) => return (None, Err(reason)),
    };
    if !same() {
        return (None, Err(Reason::Moved));
    }
    if !gate.take() {
        return (None, Err(Reason::NotSent));
    }
    let sent = device.set(native);
    let mut last = None;
    for attempt in 0..TRIES {
        if attempt > 0 {
            thread::sleep(SETTLE);
        }
        if let Ok(now) = device.level() {
            if now.native == native && now.scale == before.scale {
                return (Some(Ok(percent)), Ok(()));
            }
            last = Some(now);
        }
    }
    // Only a refused call that also left the value alone is certainly not a change.
    let reason = match sent {
        Err(reason) if last.as_ref() == Some(&before) => reason,
        _ => Reason::Unconfirmed,
    };
    (last.map(|now| now.percent()), Err(reason))
}

type Job = Box<dyn FnOnce(&Sender<Report>) + Send>;

#[derive(Debug, PartialEq)]
enum Waited<T> {
    Got(T),
    Late,
    /// The helper is done, or broke off without the awaited report.
    Ended,
}

#[derive(Default)]
struct State {
    memory: Memory,
    /// The helper that is out, with the configuration it was sent for.
    helper: Option<(View, Receiver<Report>)>,
}
impl State {
    /// Takes in what the helper said meanwhile and notices when it is done.
    fn collect(&mut self) {
        while let Some((view, reports)) = &self.helper {
            match reports.try_recv() {
                Ok(report) => self.memory.learn(view, &report),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.helper = None,
            }
        }
    }
    fn start(&mut self, job: Job) -> Result<(), Reason> {
        let (sender, reports) = mpsc::channel();
        thread::Builder::new()
            .name("display".into())
            .spawn(move || job(&sender))
            .map_err(|e| Reason::Failed(e.raw_os_error().unwrap_or_default() as u32))?;
        self.helper = Some((self.memory.view.clone(), reports));
        Ok(())
    }
    fn wait<T>(&mut self, limit: Duration, pick: fn(Report) -> Option<T>) -> Waited<T> {
        let end = Instant::now() + limit;
        while let Some((view, reports)) = &self.helper {
            match reports.recv_timeout(end.saturating_duration_since(Instant::now())) {
                Ok(report) => {
                    self.memory.learn(view, &report);
                    if let Some(found) = pick(report) {
                        return Waited::Got(found);
                    }
                }
                Err(RecvTimeoutError::Timeout) => return Waited::Late,
                Err(RecvTimeoutError::Disconnected) => self.helper = None,
            }
        }
        Waited::Ended
    }
    /// After its last word the thread of a helper ends within microseconds. Until then the next
    /// caller would find it busy, and a refused change could look like an uncertain one.
    fn finish(&mut self, limit: Duration) {
        let _ = self.wait(limit, |_| None::<()>);
    }
    /// `ask` gets whether the capabilities of the monitor are still unknown.
    fn read(
        &mut self,
        view: &View,
        clock: &dyn Fn() -> Duration,
        limit: Duration,
        ask: impl FnOnce(bool) -> Job,
    ) -> Result<u32, Reason> {
        self.collect();
        self.memory.enter(view);
        if let Some(answer) = self.memory.recall(clock(), self.helper.is_some()) {
            return answer;
        }
        let explore = self.memory.capable.is_none();
        self.start(ask(explore))?;
        match self.wait(limit, |report| match report {
            Report::Answer(_, answer) => Some(answer),
            _ => None,
        }) {
            Waited::Got(answer) => {
                self.memory.misses = 0;
                // The question about the capabilities follows and can take seconds.
                if !explore {
                    self.finish(limit);
                }
                answer
            }
            Waited::Late => {
                self.memory.miss(clock());
                Err(Reason::Late)
            }
            Waited::Ended => Err(Reason::Failed(0)),
        }
    }
    fn write(
        &mut self,
        view: &View,
        limit: Duration,
        send: impl FnOnce(bool, Arc<Gate>) -> Job,
    ) -> Result<(), Reason> {
        self.collect();
        self.memory.enter(view);
        // The helper of the last reading may still ask for the capabilities.
        if self.wait(limit, |_| None::<()>) != Waited::Ended {
            return Err(Reason::Busy);
        }
        if self.memory.capable == Some(false) {
            return Err(Reason::NoControl);
        }
        // From here on only a reading after the write may be shown.
        self.memory.answer = None;
        let gate = Arc::new(Gate::default());
        self.start(send(self.memory.capable.is_none(), gate.clone()))?;
        let done = |report| match report {
            Report::Done(result) => Some(result),
            _ => None,
        };
        match self.wait(limit, done) {
            Waited::Got(result) => {
                self.finish(limit);
                return result;
            }
            _ if gate.take() => return Err(Reason::NotSent),
            // Sent just now or a moment ago. Its confirmation gets the same time.
            Waited::Late => {}
            Waited::Ended => return Err(Reason::Unconfirmed),
        }
        match self.wait(limit, done) {
            Waited::Got(result) => {
                self.finish(limit);
                result
            }
            _ => Err(Reason::Unconfirmed),
        }
    }
}

static STATE: LazyLock<Mutex<State>> = LazyLock::new(Mutex::default);

/// Time since the first use.
fn clock() -> Duration {
    static START: LazyLock<Instant> = LazyLock::new(Instant::now);
    START.elapsed()
}

/// UTF-16 up to the first NUL.
pub(super) fn text(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|c| *c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

/// Paths and modes of the current display configuration.
pub(super) fn active()
-> Result<(Vec<DISPLAYCONFIG_PATH_INFO>, Vec<DISPLAYCONFIG_MODE_INFO>), String> {
    let flags = QDC_ONLY_ACTIVE_PATHS;
    // Buffer sizes can change during hot-plug. Bound retries to avoid
    // starving other reads during repeated topology changes.
    for _ in 0..3 {
        let (mut np, mut nm) = (0, 0);
        // SAFETY: each count has its own writable UINT. Returned lengths
        // are used as capacities for the immediately following query.
        unsafe { GetDisplayConfigBufferSizes(flags, &mut np, &mut nm) }
            .ok()
            .map_err(|e| error("GetDisplayConfigBufferSizes", e))?;
        if np == 0 || nm == 0 {
            return Err("3: No active displays".into());
        }
        let mut paths = vec![DISPLAYCONFIG_PATH_INFO::default(); np as usize];
        let mut modes = vec![DISPLAYCONFIG_MODE_INFO::default(); nm as usize];
        // SAFETY: buffers match both input counts. The topology ID must be
        // null when requesting active paths.
        let result = unsafe {
            QueryDisplayConfig(
                flags,
                &mut np,
                paths.as_mut_ptr(),
                &mut nm,
                modes.as_mut_ptr(),
                None,
            )
        };
        if result == ERROR_INSUFFICIENT_BUFFER {
            continue;
        }
        if result == ERROR_ACCESS_DENIED {
            return Err("3: Windows does not describe the displays of a remote session.".into());
        }
        if result != ERROR_SUCCESS {
            return Err(format!("3: QueryDisplayConfig ({})", result.0));
        }
        paths.truncate(np as usize);
        modes.truncate(nm as usize);
        return Ok((paths, modes));
    }
    Err(Reason::Changing.text())
}

/// GDI name of the desktop area a path shows.
pub(super) fn area(source: &DISPLAYCONFIG_PATH_SOURCE_INFO) -> Option<String> {
    let mut name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
            size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
            adapterId: source.adapterId,
            id: source.id,
        },
        ..Default::default()
    };
    // SAFETY: the header is the first field of the packet, which is writable for the entire
    // advertised size. The pointer covers the full packet.
    (unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) } == 0)
        .then(|| text(&name.viewGdiDeviceName))
}

/// Connector, name and device path of the monitor at the end of a path.
pub(super) fn target(
    target: &DISPLAYCONFIG_PATH_TARGET_INFO,
) -> Option<DISPLAYCONFIG_TARGET_DEVICE_NAME> {
    let mut name = DISPLAYCONFIG_TARGET_DEVICE_NAME {
        header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
            r#type: DISPLAYCONFIG_DEVICE_INFO_GET_TARGET_NAME,
            size: size_of::<DISPLAYCONFIG_TARGET_DEVICE_NAME>() as u32,
            adapterId: target.adapterId,
            id: target.id,
        },
        ..Default::default()
    };
    // SAFETY: as in `area`.
    (unsafe { DisplayConfigGetDeviceInfo((&raw mut name).cast()) } == 0).then_some(name)
}

/// An area of the desktop. Duplicated displays share one.
pub(super) struct Area {
    pub monitor: HMONITOR,
    pub name: String,
    pub main: bool,
}
pub(super) fn areas() -> Vec<Area> {
    unsafe extern "system" fn add(monitor: HMONITOR, _: HDC, _: *mut RECT, list: LPARAM) -> BOOL {
        // SAFETY: `list` is the vector below, which nothing else uses during the enumeration.
        unsafe { (*(list.0 as *mut Vec<HMONITOR>)).push(monitor) };
        true.into()
    }
    let mut monitors: Vec<HMONITOR> = Vec::new();
    // SAFETY: Windows calls `add` only before the function returns, with the pointer given here.
    let _ = unsafe {
        EnumDisplayMonitors(
            None,
            None,
            Some(add),
            LPARAM((&raw mut monitors).expose_provenance() as isize),
        )
    };
    monitors
        .into_iter()
        .filter_map(|monitor| {
            let mut info = MONITORINFOEXW::default();
            info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
            // SAFETY: cbSize selects the extended structure, which is writable in full.
            unsafe { GetMonitorInfoW(monitor, (&raw mut info).cast()) }
                .as_bool()
                .then(|| Area {
                    monitor,
                    name: text(&info.szDevice),
                    main: info.monitorInfo.dwFlags & MONITORINFOF_PRIMARY != 0,
                })
        })
        .collect()
}

/// Asks Windows only, never a monitor.
fn current() -> Result<View, String> {
    let (paths, _) = active()?;
    let main = areas()
        .into_iter()
        .find(|area| area.main)
        .ok_or_else(|| Reason::Changing.text())?
        .name;
    let internal = [
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_INTERNAL,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_LVDS,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_DISPLAYPORT_EMBEDDED,
        DISPLAYCONFIG_OUTPUT_TECHNOLOGY_UDI_EMBEDDED,
    ];
    let mut view = View::default();
    for path in &paths {
        let (from, to) = (&path.sourceInfo, &path.targetInfo);
        view.active.push([
            (from.adapterId.HighPart, from.adapterId.LowPart, from.id),
            (to.adapterId.HighPart, to.adapterId.LowPart, to.id),
        ]);
        // A path of unknown origin could duplicate the main display, so it is not skipped.
        if area(from).ok_or_else(|| Reason::Changing.text())? != main {
            continue;
        }
        let name = target(to);
        view.main.push(Display {
            area: main.clone(),
            owner: name
                .as_ref()
                .map(|name| text(&name.monitorDevicePath))
                .unwrap_or_default(),
            built_in: name.is_some_and(|name| internal.contains(&name.outputTechnology)),
        });
    }
    Ok(view)
}

/// One external monitor. Its handle is closed on every way out, also after a hung call.
struct Monitor([PHYSICAL_MONITOR; 1]);
impl Monitor {
    fn open(area: &str) -> Result<Self, Reason> {
        let monitor = areas()
            .into_iter()
            .find(|found| found.main && found.name == area)
            .ok_or(Reason::Changing)?
            .monitor;
        let mut count = 0;
        // SAFETY: `count` is one writable DWORD.
        unsafe { GetNumberOfPhysicalMonitorsFromHMONITOR(monitor, &mut count) }.map_err(failed)?;
        match count {
            0 => return Err(Reason::NoControl),
            1 => {}
            _ => return Err(Reason::Shared),
        }
        let mut list = [PHYSICAL_MONITOR::default()];
        // SAFETY: the array has the one element that Windows announced. Success hands over the
        // handles, which `drop` closes.
        unsafe { GetPhysicalMonitorsFromHMONITOR(monitor, &mut list) }.map_err(failed)?;
        Ok(Self(list))
    }
    fn handle(&self) -> HANDLE {
        self.0[0].hPhysicalMonitor
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        // SAFETY: the unchanged array of a successful GetPhysicalMonitorsFromHMONITOR, once.
        let _ = unsafe { DestroyPhysicalMonitors(&self.0) };
    }
}
impl Device for Monitor {
    fn level(&self) -> Result<Level, Reason> {
        let (mut low, mut native, mut high) = (0, 0, 0);
        // SAFETY: the handle is open and every value has its own writable DWORD.
        if unsafe { GetMonitorBrightness(self.handle(), &mut low, &mut native, &mut high) } == 0 {
            return Err(failed(Error::from_thread()));
        }
        Ok(Level {
            scale: Scale::Range(low, high),
            native,
        })
    }
    fn set(&self, native: u32) -> Result<(), Reason> {
        // SAFETY: the handle is open.
        if unsafe { SetMonitorBrightness(self.handle(), native) } == 0 {
            return Err(Reason::Refused(Error::from_thread().code().0 as u32));
        }
        Ok(())
    }
    fn capable(&self) -> Option<bool> {
        let (mut functions, mut colors) = (0, 0);
        // SAFETY: the handle is open and both results have their own writable DWORD.
        let known = unsafe { GetMonitorCapabilities(self.handle(), &mut functions, &mut colors) };
        (known != 0).then_some(functions & MC_CAPS_BRIGHTNESS != 0)
    }
}

/// The WMI scripting objects need a single-threaded apartment. It must outlive them.
struct Sta(PhantomData<*const ()>);
impl Sta {
    fn new() -> Result<Self, Reason> {
        // SAFETY: only the helper thread is initialized, which has no apartment yet.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }
            .ok()
            .map_err(failed)?;
        Ok(Self(PhantomData))
    }
}
impl Drop for Sta {
    fn drop(&mut self) {
        // SAFETY: balances the successful call in `new` on the same thread.
        unsafe { CoUninitialize() }
    }
}

/// The small part of COM automation that the WMI scripting objects need, with the layouts of
/// oaidl.h. The windows crate has it behind Win32_System_Ole, which this crate does not enable.
mod automation {
    // Names and parameters are those of the documented interface.
    #![allow(non_snake_case, clippy::too_many_arguments)]
    use std::{ffi::c_void, mem::ManuallyDrop, ptr::null_mut};
    use windows::Win32::System::Variant::{
        VARENUM, VT_ARRAY, VT_BSTR, VT_DISPATCH, VT_EMPTY, VT_I4, VT_UI1, VT_UI4, VT_VARIANT,
    };
    use windows_core::{BSTR, GUID, HRESULT, Interface, PCWSTR, link};

    link!("oleaut32.dll" "system" fn VariantClear(value: *mut Variant) -> HRESULT);
    link!("oleaut32.dll" "system" fn VariantChangeType(to: *mut Variant, from: *const Variant, flags: u16, kind: u16) -> HRESULT);
    link!("oleaut32.dll" "system" fn SafeArrayGetLBound(array: *const c_void, dimension: u32, bound: *mut i32) -> HRESULT);
    link!("oleaut32.dll" "system" fn SafeArrayGetUBound(array: *const c_void, dimension: u32, bound: *mut i32) -> HRESULT);
    link!("oleaut32.dll" "system" fn SafeArrayGetElement(array: *const c_void, index: *const i32, element: *mut c_void) -> HRESULT);

    /// VARIANT. It owns its content and frees it.
    #[repr(C)]
    pub struct Variant {
        kind: u16,
        reserved: [u16; 3],
        value: Content,
    }
    #[repr(C)]
    union Content {
        number: i32,
        pointer: *mut c_void,
        /// The largest member is a record of two pointers, the strictest one a 64-bit number.
        record: [*mut c_void; 2],
        wide: u64,
    }
    impl Variant {
        fn new(kind: VARENUM, value: Content) -> Self {
            Self {
                kind: kind.0,
                reserved: [0; 3],
                value,
            }
        }
        fn empty() -> Self {
            Self::new(
                VT_EMPTY,
                Content {
                    record: [null_mut(); 2],
                },
            )
        }
        fn is(&self, kind: VARENUM) -> bool {
            self.kind == kind.0
        }
        pub fn number(&self) -> Option<u32> {
            let mut number = Self::empty();
            // SAFETY: both are initialized, and the empty target receives a plain number.
            let converted = unsafe { VariantChangeType(&mut number, self, 0, VT_UI4.0) };
            if converted.is_err() || !number.is(VT_UI4) {
                return None;
            }
            // SAFETY: the type says that the content is a 32-bit number.
            Some(unsafe { number.value.number } as u32)
        }
        pub fn text(&self) -> Option<String> {
            // SAFETY: the type says that the pointer is a BSTR. It stays owned by self.
            self.is(VT_BSTR).then(|| {
                unsafe { ManuallyDrop::new(BSTR::from_raw(self.value.pointer.cast())) }.to_string()
            })
        }
        pub fn object(&self) -> Option<IAutomation> {
            if !self.is(VT_DISPATCH) {
                return None;
            }
            // SAFETY: the type says that the pointer is an IDispatch or null. The clone holds a
            // reference of its own.
            unsafe { IAutomation::from_raw_borrowed(&self.value.pointer).cloned() }
        }
        /// A one-dimensional array of numbers. WMI scripting wraps each one into a VARIANT.
        pub fn numbers(&self) -> Option<Vec<u32>> {
            let wrapped = self.is(VARENUM(VT_ARRAY.0 | VT_VARIANT.0));
            if !wrapped && !self.is(VARENUM(VT_ARRAY.0 | VT_UI1.0)) {
                return None;
            }
            // SAFETY: the type says that the pointer is a SAFEARRAY, which lives as long as self.
            let array = unsafe { self.value.pointer };
            let (mut low, mut high) = (0, -1);
            // SAFETY: each bound has its own writable number.
            let known = unsafe {
                SafeArrayGetLBound(array, 1, &mut low).is_ok()
                    && SafeArrayGetUBound(array, 1, &mut high).is_ok()
            };
            if !known {
                return None;
            }
            (low..=high)
                .map(|index| {
                    let (mut element, mut byte) = (Self::empty(), 0u8);
                    let place: *mut c_void = if wrapped {
                        (&raw mut element).cast()
                    } else {
                        (&raw mut byte).cast()
                    };
                    // SAFETY: the index is within the bounds and `place` has the type of the
                    // elements. A copied VARIANT frees itself.
                    if unsafe { SafeArrayGetElement(array, &index, place) }.is_err() {
                        return None;
                    }
                    if wrapped {
                        element.number()
                    } else {
                        Some(byte.into())
                    }
                })
                .collect()
        }
    }
    impl From<u32> for Variant {
        fn from(number: u32) -> Self {
            Self::new(
                VT_I4,
                Content {
                    number: number as i32,
                },
            )
        }
    }
    impl From<&str> for Variant {
        fn from(text: &str) -> Self {
            let pointer = BSTR::from(text).into_raw().cast_mut().cast();
            Self::new(VT_BSTR, Content { pointer })
        }
    }
    impl Drop for Variant {
        fn drop(&mut self) {
            // SAFETY: self is initialized and owns its content. Nobody uses it afterwards.
            let _ = unsafe { VariantClear(self) };
        }
    }

    /// DISPPARAMS
    #[repr(C)]
    pub struct Parameters {
        values: *mut Variant,
        names: *mut i32,
        count: u32,
        named: u32,
    }
    /// IDispatch
    #[windows_core::interface("00020400-0000-0000-c000-000000000046")]
    pub unsafe trait IAutomation: windows_core::IUnknown {
        fn GetTypeInfoCount(&self, count: *mut u32) -> HRESULT;
        fn GetTypeInfo(&self, index: u32, locale: u32, info: *mut *mut c_void) -> HRESULT;
        fn GetIDsOfNames(
            &self,
            reserved: *const GUID,
            names: *const PCWSTR,
            count: u32,
            locale: u32,
            members: *mut i32,
        ) -> HRESULT;
        fn Invoke(
            &self,
            member: i32,
            reserved: *const GUID,
            locale: u32,
            flags: u16,
            parameters: *const Parameters,
            result: *mut Variant,
            exception: *mut c_void,
            argument: *mut u32,
        ) -> HRESULT;
    }

    /// Reads a property or calls a method of a scripting object.
    pub fn call(
        object: &IAutomation,
        name: PCWSTR,
        mut values: Vec<Variant>,
    ) -> windows_core::Result<Variant> {
        const USER_LOCALE: u32 = 0x400;
        const METHOD_OR_PROPERTY: u16 = 3;
        values.reverse(); // Invoke wants the last one first.
        let parameters = Parameters {
            values: values.as_mut_ptr(),
            names: null_mut(),
            count: values.len() as u32,
            named: 0,
        };
        let (none, mut member, mut result) = (GUID::zeroed(), 0, Variant::empty());
        // SAFETY: `name` is one NUL-terminated string for one number. `parameters` describes the
        // live vector and `result` is empty. The last two pointers are optional.
        unsafe {
            object
                .GetIDsOfNames(&none, &name, 1, USER_LOCALE, &mut member)
                .ok()?;
            object
                .Invoke(
                    member,
                    &none,
                    USER_LOCALE,
                    METHOD_OR_PROPERTY,
                    &parameters,
                    &mut result,
                    null_mut(),
                    null_mut(),
                )
                .ok()?;
        }
        Ok(result)
    }
}
use automation::{IAutomation, Variant, call};

/// The object behind a property or returned by a method.
fn child(object: &IAutomation, name: PCWSTR, values: Vec<Variant>) -> Result<IAutomation, Reason> {
    call(object, name, values)
        .map_err(failed)?
        .object()
        .ok_or(Reason::NoControl)
}

/// WMI names the instances of a monitor after its device instance, with a counter.
fn same_device(name: &str, device: &str) -> bool {
    name.get(..device.len())
        .is_some_and(|start| !device.is_empty() && start.eq_ignore_ascii_case(device))
        && name[device.len()..]
            .strip_prefix('_')
            .is_some_and(|rest| !rest.is_empty() && rest.bytes().all(|b| b.is_ascii_digit()))
}

/// Device instance behind the device path of a monitor, from its documented property.
fn instance(owner: &str) -> Option<String> {
    windows_core::link!("cfgmgr32.dll" "system" fn CM_Get_Device_Interface_PropertyW(interface: PCWSTR, key: *const DEVPROPKEY, kind: *mut u32, buffer: *mut u8, size: *mut u32, flags: u32) -> u32);
    const INSTANCE_ID: DEVPROPKEY = DEVPROPKEY {
        fmtid: GUID::from_u128(0x78c34fc8_104a_4aca_9ea4_524d52996e57),
        pid: 256,
    };
    const STRING: u32 = 0x12;
    let path: Vec<u16> = owner.encode_utf16().chain([0]).collect();
    let mut buffer = [0u16; 256];
    let (mut kind, mut size) = (0, size_of_val(&buffer) as u32);
    // SAFETY: `path` is NUL terminated. `size` is the length of the writable buffer in bytes.
    let result = unsafe {
        CM_Get_Device_Interface_PropertyW(
            PCWSTR(path.as_ptr()),
            &INSTANCE_ID,
            &mut kind,
            buffer.as_mut_ptr().cast(),
            &mut size,
            0,
        )
    };
    (result == 0 && kind == STRING).then(|| text(&buffer))
}

/// A connection to WMI on this computer.
fn connect(namespace: &str) -> Result<IAutomation, Reason> {
    const LOCATOR: GUID = GUID::from_u128(0x76a64158_cb41_11d1_8b02_00600806d9b6);
    // SAFETY: the caller holds an apartment on this thread.
    let locator: IAutomation =
        unsafe { CoCreateInstance(&LOCATOR, None, CLSCTX_INPROC_SERVER) }.map_err(failed)?;
    child(
        &locator,
        w!("ConnectServer"),
        vec![".".into(), namespace.into()],
    )
}
/// The active entry of one monitor in a WMI class, or no control if the class has none for it.
fn entry(service: &IAutomation, class: &str, device: &str) -> Result<IAutomation, Reason> {
    let query = format!("SELECT * FROM {class} WHERE Active = TRUE");
    let found = child(service, w!("ExecQuery"), vec![query.as_str().into()])?;
    // Without a built-in panel already counting fails, as unsupported.
    let count = call(&found, w!("Count"), vec![])
        .ok()
        .and_then(|count| count.number())
        .ok_or(Reason::NoControl)?;
    for index in 0..count.min(16) {
        let item = child(&found, w!("ItemIndex"), vec![index.into()])?;
        let name = call(&item, w!("InstanceName"), vec![]).map_err(failed)?;
        if name.text().is_some_and(|name| same_device(&name, device)) {
            return Ok(item);
        }
    }
    Err(Reason::NoControl)
}

/// The built-in panel. `Sta` has to outlive it.
struct Panel {
    service: IAutomation,
    device: String,
    /// Found in advance, so that a write is a single call.
    methods: IAutomation,
}
impl Panel {
    /// Display drivers use the namespace root\wmi.
    fn open(namespace: &str, owner: &str) -> Result<Self, Reason> {
        let device = instance(owner).ok_or(Reason::Unnamed)?;
        let service = connect(namespace)?;
        Ok(Self {
            methods: entry(&service, "WmiMonitorBrightnessMethods", &device)?,
            service,
            device,
        })
    }
}
impl Device for Panel {
    fn level(&self) -> Result<Level, Reason> {
        let item = entry(&self.service, "WmiMonitorBrightness", &self.device)?;
        let property = |name| call(&item, name, vec![]).map_err(failed);
        let mut levels = property(w!("Level"))?.numbers().ok_or(Reason::NoControl)?;
        levels.retain(|level| *level <= 100);
        levels.sort_unstable();
        levels.dedup();
        Ok(Level {
            scale: Scale::Levels(levels),
            native: property(w!("CurrentBrightness"))?
                .number()
                .ok_or(Reason::NoControl)?,
        })
    }
    fn set(&self, native: u32) -> Result<(), Reason> {
        // Seconds, as in the example on the page of WmiSetBrightness. The method has no result.
        const TIMEOUT: u32 = 5;
        call(
            &self.methods,
            w!("WmiSetBrightness"),
            vec![TIMEOUT.into(), native.into()],
        )
        .map(drop)
        .map_err(|e| Reason::Refused(e.code().0 as u32))
    }
}

/// Opens the display, uses it and closes it again. Only for the helper.
fn with<T>(display: &Display, use_it: impl FnOnce(&dyn Device) -> T) -> Result<T, Reason> {
    if display.built_in {
        let _apartment = Sta::new()?;
        // The later variable is dropped first, so the apartment outlives the panel.
        let panel = Panel::open("root\\wmi", &display.owner)?;
        return Ok(use_it(&panel));
    }
    Ok(use_it(&Monitor::open(&display.area)?))
}

/// Nobody may be listening any more. That is fine, the next reading asks again.
fn tell(out: &Sender<Report>, report: Report) {
    let _ = out.send(report);
}

/// `explore` also asks for the capabilities of the monitor.
fn ask(display: Display, explore: bool) -> Job {
    Box::new(move |out| {
        let used = with(&display, |device| question(device, explore, out));
        if let Err(reason) = used {
            tell(out, Report::Answer(clock(), Err(reason)));
        }
    })
}
fn question(device: &dyn Device, explore: bool, out: &Sender<Report>) {
    let answer = device.level().and_then(|level| level.percent());
    // A monitor that fails to answer may just not support it, so its capabilities decide.
    let unclear = explore && matches!(answer, Err(Reason::Failed(_)));
    if !unclear {
        tell(out, Report::Answer(clock(), answer.clone()));
    }
    if !explore || answer.as_ref().is_err_and(Reason::lasts) {
        return;
    }
    // This function fails without DDC/CI. A monitor that just gave its value does have it, so
    // there a failure proves nothing and the next question tries again.
    let capable = device.capable().or(unclear.then_some(false));
    if let Some(capable) = capable {
        tell(out, Report::Capable(capable));
    }
    if unclear {
        let answer = answer.map_err(|reason| match capable {
            Some(false) => Reason::NoControl,
            _ => reason,
        });
        tell(out, Report::Answer(clock(), answer));
    }
}

fn send(display: Display, view: View, percent: u32, explore: bool, gate: Arc<Gate>) -> Job {
    Box::new(move |out| {
        let same = || current().is_ok_and(|now| now == view);
        let result = with(&display, |device| {
            order(device, percent, explore, &same, &gate, out)
        });
        tell(out, Report::Done(result.unwrap_or_else(Err)));
    })
}
fn order(
    device: &dyn Device,
    percent: u32,
    explore: bool,
    same: &dyn Fn() -> bool,
    gate: &Gate,
    out: &Sender<Report>,
) -> Result<(), Reason> {
    if explore {
        let capable = device.capable().ok_or(Reason::Unsure)?;
        tell(out, Report::Capable(capable));
        if !capable {
            return Err(Reason::NoControl);
        }
    }
    let (seen, result) = change(device, percent, same, gate);
    if let Some(seen) = seen {
        tell(out, Report::Answer(clock(), seen));
    }
    result
}

fn check(id: &str) -> Result<(), String> {
    if id != "screen.brightness" {
        return Err("2: Unknown display setting.".into());
    }
    Ok(())
}

pub(super) fn read(id: &str) -> Result<Reading, String> {
    check(id)?;
    let view = current()?;
    let display = view.display().map_err(|reason| reason.text())?;
    let percent = STATE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .read(&view, &clock, LIMIT, |explore| {
            ask(display.clone(), explore)
        })
        .map_err(|reason| reason.text())?;
    Ok(Reading::of(&display.owner, json!(percent)))
}

pub(super) fn write_checked(id: &str, value: &Value, scope: &str) -> Result<(), String> {
    check(id)?;
    let percent = word(value)?;
    if percent > 100 {
        return Err("2: Brightness goes from 0 to 100.".into());
    }
    let view = current()?;
    let display = view.display().map_err(|reason| reason.text())?;
    if display.owner != scope {
        return Err(Reason::Moved.text());
    }
    STATE
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .write(&view, LIMIT, |explore, gate| {
            send(display.clone(), view.clone(), percent, explore, gate)
        })
        .map_err(|reason| reason.text())
}
pub(super) fn write(_id: &str, _value: &Value) -> Result<(), String> {
    Err("4: Review the brightness of the current display before changing it.".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        cell::Cell,
        sync::atomic::{AtomicU32, Ordering::SeqCst},
    };

    const SHORT: Duration = Duration::from_millis(40);
    /// Long enough for a thread that has nothing to wait for, also on a busy machine.
    const LONG: Duration = Duration::from_secs(20);

    fn at(seconds: u64) -> Duration {
        Duration::from_secs(seconds)
    }
    fn display(owner: &str) -> Display {
        Display {
            area: r"\\.\DISPLAY1".into(),
            owner: owner.into(),
            built_in: false,
        }
    }
    fn view(owner: &str) -> View {
        View {
            active: vec![[(0, 1, 0), (0, 1, 7)]],
            main: vec![display(owner)],
        }
    }

    #[test]
    fn every_percentage_survives_the_unit_of_the_monitor() {
        for low in 0..=255 {
            for high in 0..=255 {
                let scale = Scale::Range(low, high);
                if high < low + 100 {
                    let reason = if high > low {
                        Reason::Coarse
                    } else {
                        Reason::NoControl
                    };
                    assert_eq!(scale.native(50), Err(reason.clone()), "{low}..={high}");
                    assert_eq!(scale.percent(low), Err(reason), "{low}..={high}");
                    continue;
                }
                let mut last = None;
                for percent in 0..=100 {
                    let native = scale.native(percent).unwrap();
                    assert!((low..=high).contains(&native), "{low}..={high}: {percent}");
                    assert!(last < Some(native), "{low}..={high}: {percent}");
                    assert_eq!(scale.percent(native), Ok(percent), "{low}..={high}");
                    last = Some(native);
                }
                assert_eq!(scale.native(0), Ok(low));
                assert_eq!(scale.native(100), Ok(high));
            }
        }
    }

    #[test]
    fn a_shown_value_can_always_be_restored_exactly() {
        for (low, high) in [(0, 100), (0, 255), (20, 121), (0, 1_000), (0, u32::MAX)] {
            let scale = Scale::Range(low, high);
            let natives = (low..=high).take(70_000).chain([high - 1, high]);
            let mut shown = 0;
            for native in natives {
                match scale.percent(native) {
                    Ok(percent) => {
                        assert_eq!(scale.native(percent), Ok(native), "{low}..={high}");
                        shown += 1;
                    }
                    Err(reason) => assert_eq!(reason, Reason::Between),
                }
            }
            assert!(shown > 0);
        }
        // With one step per percentage nothing is ever in between.
        assert!((0..=100).all(|n| Scale::Range(0, 100).percent(n) == Ok(n)));
        let wide = Scale::Range(0, 255);
        assert_eq!(wide.percent(128), Ok(50));
        assert_eq!(wide.percent(129), Err(Reason::Between));
        assert_eq!(wide.percent(256), Err(Reason::Between));
    }

    #[test]
    fn a_panel_only_accepts_its_own_levels() {
        let panel = Scale::Levels(vec![10, 20, 30, 40]);
        assert_eq!(panel.native(20), Ok(20));
        assert_eq!(panel.percent(40), Ok(40));
        assert_eq!(panel.percent(33), Err(Reason::Between));
        for (percent, nearest) in [(0, vec![10]), (33, vec![30, 40]), (100, vec![40])] {
            assert_eq!(
                panel.native(percent),
                Err(Reason::Missing(percent, nearest))
            );
        }
        assert_eq!(Scale::Levels(vec![]).native(5), Err(Reason::NoControl));
        assert!(
            Reason::Missing(33, vec![30, 40])
                .text()
                .ends_with("30 or 40.")
        );
    }

    #[test]
    fn only_one_identified_display_owns_the_value() {
        assert_eq!(view("a").display().unwrap().owner, "a");
        assert_eq!(view("").display(), Err(Reason::Unnamed));
        assert_eq!(View::default().display(), Err(Reason::Changing));
        let mut duplicated = view("a");
        duplicated.main.push(display("b"));
        assert_eq!(duplicated.display(), Err(Reason::Shared));
        // The same monitor on the main area, but a second one next to it.
        let mut extended = view("a");
        extended.active.push([(0, 1, 1), (0, 1, 8)]);
        assert_eq!(extended.display().unwrap().owner, "a");
        assert_ne!(extended, view("a"));
    }

    #[test]
    fn answers_are_remembered_for_as_long_as_they_can_be_true() {
        let mut memory = Memory::default();
        let here = view("a");
        memory.enter(&here);
        assert_eq!(memory.recall(at(0), false), None);
        memory.learn(&here, &Report::Answer(at(10), Ok(40)));
        assert_eq!(memory.recall(at(10), false), Some(Ok(40)));
        assert_eq!(memory.recall(at(13), true), Some(Ok(40)));
        assert_eq!(memory.recall(at(14), false), None);
        // Never a second question while the first one is open.
        assert_eq!(memory.recall(at(14), true), Some(Err(Reason::Late)));

        // A temporary failure is asked again soon, a missing control only elsewhere.
        memory.learn(&here, &Report::Answer(at(20), Err(Reason::Failed(5))));
        assert_eq!(memory.recall(at(22), false), Some(Err(Reason::Failed(5))));
        assert_eq!(memory.recall(at(24), false), None);
        for reason in [Reason::NoControl, Reason::Shared, Reason::Coarse] {
            memory.learn(&here, &Report::Answer(at(30), Err(reason.clone())));
            assert_eq!(memory.recall(at(90_000), false), Some(Err(reason)));
        }
        memory.learn(&view("b"), &Report::Answer(at(90_000), Ok(70)));
        assert_eq!(
            memory.recall(at(90_000), false),
            Some(Err(Reason::Coarse)),
            "an answer about other displays"
        );
        memory.enter(&view("b"));
        assert_eq!(memory.recall(at(90_001), false), None);

        // Capabilities can arrive after the value and then decide.
        memory.learn(&view("b"), &Report::Answer(at(90_001), Ok(70)));
        memory.learn(&view("b"), &Report::Capable(false));
        assert_eq!(
            memory.recall(at(90_001), false),
            Some(Err(Reason::NoControl))
        );
    }

    #[test]
    fn a_display_that_keeps_missing_the_limit_is_left_alone_for_a_while() {
        let mut memory = Memory::default();
        memory.miss(at(1));
        assert_eq!(memory.recall(at(2), false), None);
        memory.miss(at(2));
        assert_eq!(memory.recall(at(31), false), Some(Err(Reason::Late)));
        assert_eq!(memory.recall(at(32), false), None);
        memory.enter(&view("another"));
        memory.miss(at(40));
        assert_eq!(memory.recall(at(41), false), None);
    }

    fn answers(answer: u32, time: u64) -> impl FnOnce(bool) -> Job {
        move |_| Box::new(move |out| tell(out, Report::Answer(at(time), Ok(answer))))
    }
    fn nobody(_: bool) -> Job {
        panic!("asked again")
    }

    #[test]
    fn a_hung_helper_blocks_nobody_and_never_gets_company() {
        let mut state = State::default();
        let (release, hold) = mpsc::channel::<()>();
        let first = state.read(&view("a"), &|| at(1), SHORT, |_| {
            Box::new(move |out| {
                let _ = hold.recv();
                tell(out, Report::Answer(at(9), Ok(40)));
            })
        });
        assert_eq!(first, Err(Reason::Late));
        let begin = Instant::now();
        for owner in ["a", "a", "b"] {
            let next = state.read(&view(owner), &|| at(2), LONG, nobody);
            assert_eq!(next, Err(Reason::Late));
        }
        let write = state.write(&view("a"), SHORT, |_, _| panic!("a second helper"));
        assert_eq!(write, Err(Reason::Busy));
        assert!(begin.elapsed() < LONG / 2);

        // The late answer counts while it is fresh and about the same displays.
        release.send(()).unwrap();
        assert_eq!(state.wait(LONG, |_| None::<()>), Waited::Ended);
        assert_eq!(state.read(&view("a"), &|| at(10), LONG, nobody), Ok(40));
        assert_eq!(
            state.read(&view("a"), &|| at(20), LONG, answers(41, 20)),
            Ok(41)
        );
        assert_eq!(state.wait(LONG, |_| None::<()>), Waited::Ended);
        assert_eq!(
            state.read(&view("b"), &|| at(20), LONG, answers(70, 20)),
            Ok(70)
        );
    }

    #[test]
    fn a_helper_that_breaks_off_is_an_error_and_can_be_replaced() {
        let mut state = State::default();
        let broken = state.read(&view("a"), &|| at(1), LONG, |_| Box::new(|_| {}));
        assert_eq!(broken, Err(Reason::Failed(0)));
        assert_eq!(
            state.read(&view("a"), &|| at(1), LONG, answers(5, 1)),
            Ok(5)
        );
        let write = state.write(&view("a"), LONG, |_, _| Box::new(|_| {}));
        assert_eq!(write, Err(Reason::NotSent));
        let write = state.write(&view("a"), LONG, |_, gate| {
            Box::new(move |_| assert!(gate.take()))
        });
        assert_eq!(write, Err(Reason::Unconfirmed));
    }

    #[test]
    fn capabilities_are_asked_once_and_after_the_value() {
        let mut state = State::default();
        let (release, hold) = mpsc::channel::<()>();
        let slow = |explore: bool| -> Job {
            assert!(explore);
            Box::new(move |out| {
                tell(out, Report::Answer(at(1), Ok(40)));
                let _ = hold.recv();
                tell(out, Report::Capable(true));
            })
        };
        assert_eq!(state.read(&view("a"), &|| at(1), LONG, slow), Ok(40));
        release.send(()).unwrap();
        // A write waits for the helper instead of refusing at once.
        let sent = state.write(&view("a"), LONG, |explore, _| {
            assert!(!explore);
            Box::new(|out| tell(out, Report::Done(Ok(()))))
        });
        assert_eq!(sent, Ok(()));
        assert!(
            state.helper.is_none(),
            "nobody is left behind after a write"
        );
        // The reading from before the write must not be shown again.
        assert_eq!(
            state.read(&view("a"), &|| at(2), LONG, |explore| {
                assert!(!explore);
                answers(55, 2)(explore)
            }),
            Ok(55)
        );
    }

    /// A monitor that counts writes and can take a while to show them.
    struct Fake {
        range: (u32, u32),
        shown: Cell<u32>,
        next: Cell<u32>,
        delay: Cell<u32>,
        calls: Cell<u32>,
        refuses: bool,
    }
    fn fake(shown: u32) -> Fake {
        Fake {
            range: (0, 100),
            shown: Cell::new(shown),
            next: Cell::new(shown),
            delay: Cell::new(0),
            calls: Cell::new(0),
            refuses: false,
        }
    }
    impl Device for Fake {
        fn level(&self) -> Result<Level, Reason> {
            if self.calls.get() > 0 {
                if self.delay.get() > 0 {
                    self.delay.set(self.delay.get() - 1);
                } else {
                    self.shown.set(self.next.get());
                }
            }
            Ok(Level {
                scale: Scale::Range(self.range.0, self.range.1),
                native: self.shown.get(),
            })
        }
        fn set(&self, native: u32) -> Result<(), Reason> {
            self.calls.set(self.calls.get() + 1);
            if self.refuses {
                return Err(Reason::Refused(31));
            }
            self.next.set(native);
            Ok(())
        }
    }

    /// A monitor that says as much about itself as the test allows.
    struct Terse(Result<u32, Reason>, Option<bool>);
    impl Device for Terse {
        fn level(&self) -> Result<Level, Reason> {
            self.0.clone().map(|native| Level {
                scale: Scale::Range(0, 100),
                native,
            })
        }
        fn set(&self, _: u32) -> Result<(), Reason> {
            panic!("a write without a confirmed capability")
        }
        fn capable(&self) -> Option<bool> {
            self.1
        }
    }

    #[test]
    fn capabilities_decide_what_an_unanswered_question_means() {
        let failure = Err(Reason::Failed(5));
        let none = Err(Reason::NoControl);
        for (value, capable, explore, answer, learned) in [
            (Ok(40), Some(true), true, Ok(40), Some(true)),
            (Ok(40), Some(false), true, Ok(40), Some(false)),
            // It has just answered, so a failure proves nothing about what it supports.
            (Ok(40), None, true, Ok(40), None),
            (Ok(40), Some(false), false, Ok(40), None),
            (
                failure.clone(),
                Some(true),
                true,
                failure.clone(),
                Some(true),
            ),
            (
                failure.clone(),
                Some(false),
                true,
                none.clone(),
                Some(false),
            ),
            (failure.clone(), None, true, none.clone(), Some(false)),
            (failure.clone(), None, false, failure, None),
            (none.clone(), Some(true), true, none, None),
        ] {
            let (out, reports) = mpsc::channel();
            question(&Terse(value, capable), explore, &out);
            drop(out);
            let mut found = (None, None);
            for report in reports {
                match report {
                    Report::Answer(_, answer) => assert!(found.0.replace(answer).is_none()),
                    Report::Capable(capable) => assert!(found.1.replace(capable).is_none()),
                    Report::Done(_) => panic!("not a write"),
                }
            }
            assert_eq!(found, (Some(answer), learned));
        }
        for (capable, reason) in [(None, Reason::Unsure), (Some(false), Reason::NoControl)] {
            let (out, _reports) = mpsc::channel();
            let monitor = Terse(Ok(40), capable);
            let result = order(&monitor, 20, true, &|| true, &Gate::default(), &out);
            assert_eq!(result, Err(reason));
        }
    }

    #[test]
    fn one_write_is_confirmed_by_a_fresh_reading() {
        let monitor = Fake {
            range: (0, 255),
            delay: Cell::new(2),
            ..fake(128)
        };
        let result = change(&monitor, 20, &|| true, &Gate::default());
        assert_eq!(result, (Some(Ok(20)), Ok(())));
        assert_eq!((monitor.shown.get(), monitor.calls.get()), (51, 1));
        // Undo restores the exact value of the monitor.
        let result = change(&monitor, 50, &|| true, &Gate::default());
        assert_eq!(result, (Some(Ok(50)), Ok(())));
        assert_eq!((monitor.shown.get(), monitor.calls.get()), (128, 2));
    }

    #[test]
    fn an_unconfirmed_write_is_never_repeated_or_called_unchanged() {
        let slow = Fake {
            delay: Cell::new(100),
            ..fake(40)
        };
        let result = change(&slow, 20, &|| true, &Gate::default());
        assert_eq!(result, (Some(Ok(40)), Err(Reason::Unconfirmed)));
        assert_eq!(slow.calls.get(), 1);
        // Only a refused call that also left the value alone is no change.
        let locked = Fake {
            refuses: true,
            ..fake(40)
        };
        let result = change(&locked, 20, &|| true, &Gate::default());
        assert_eq!(result, (Some(Ok(40)), Err(Reason::Refused(31))));
        assert_eq!(locked.calls.get(), 1);
    }

    #[test]
    fn nothing_is_sent_to_another_display_or_without_a_way_back() {
        for (monitor, percent, same, expected) in [
            (fake(40), 20, false, Reason::Moved),
            (
                Fake {
                    range: (0, 255),
                    ..fake(129)
                },
                20,
                true,
                Reason::Between,
            ),
            (
                Fake {
                    range: (0, 50),
                    ..fake(25)
                },
                20,
                true,
                Reason::Coarse,
            ),
        ] {
            let result = change(&monitor, percent, &|| same, &Gate::default());
            assert_eq!(result, (None, Err(expected)));
            assert_eq!(monitor.calls.get(), 0);
        }
    }

    #[test]
    fn a_write_that_was_given_up_is_never_sent() {
        let mut state = State::default();
        let (release, hold) = mpsc::channel::<()>();
        let calls = Arc::new(AtomicU32::new(0));
        let seen = calls.clone();
        let result = state.write(&view("a"), SHORT, |_, gate| {
            Box::new(move |out| {
                let monitor = fake(40);
                let wait = || hold.recv().is_ok();
                let (_, result) = change(&monitor, 20, &wait, &gate);
                seen.store(1 + monitor.calls.get(), SeqCst);
                tell(out, Report::Done(result));
            })
        });
        assert_eq!(result, Err(Reason::NotSent));
        assert!(Reason::NotSent.text().contains("Nothing was changed"));
        release.send(()).unwrap();
        assert_eq!(state.wait(LONG, |_| None::<()>), Waited::Ended);
        assert_eq!(calls.load(SeqCst), 1, "the helper ran to its end, no call");
    }

    #[test]
    fn a_write_that_hangs_after_it_was_sent_is_reported_as_uncertain() {
        let mut state = State::default();
        state.memory.enter(&view("a"));
        let before = Report::Answer(at(1), Ok(40));
        state.memory.learn(&view("a"), &before);
        let (release, hold) = mpsc::channel::<()>();
        let result = state.write(&view("a"), SHORT, |_, gate| {
            // Taken before the thread starts, so a slow machine cannot change the outcome.
            assert!(gate.take());
            Box::new(move |out| {
                let _ = hold.recv();
                tell(out, Report::Answer(at(3), Ok(20)));
                tell(out, Report::Done(Ok(())));
            })
        });
        assert_eq!(result, Err(Reason::Unconfirmed));
        assert!(Reason::Unconfirmed.text().starts_with("5:"));
        // The value from before the write is not offered as the current one.
        let next = state.read(&view("a"), &|| at(2), SHORT, nobody);
        assert_eq!(next, Err(Reason::Late));
        release.send(()).unwrap();
        assert_eq!(state.wait(LONG, |_| None::<()>), Waited::Ended);
        assert_eq!(state.read(&view("a"), &|| at(4), SHORT, nobody), Ok(20));
    }

    #[test]
    fn every_reason_says_what_happened_to_the_setting() {
        let reasons = [
            (Reason::NoControl, "3:", true),
            (Reason::Shared, "3:", true),
            (Reason::Unnamed, "3:", true),
            (Reason::Coarse, "3:", true),
            (Reason::Between, "3:", false),
            (Reason::Missing(33, vec![30, 40]), "2:", false),
            (Reason::Changing, "3:", false),
            (Reason::Late, "3:", false),
            (Reason::Failed(0), "3:", false),
            (Reason::Failed(0xC026_2584), "3:", false),
            (Reason::Refused(0xC026_2584), "3:", false),
            (Reason::Unsure, "3:", false),
            (Reason::Busy, "3:", false),
            (Reason::NotSent, "3:", false),
            (Reason::Moved, "4:", false),
            (Reason::Unconfirmed, "5:", false),
        ];
        let mut texts = std::collections::BTreeSet::new();
        for (reason, code, lasts) in reasons {
            let text = reason.text();
            assert!(text.starts_with(code) && text.ends_with('.'), "{text}");
            assert_eq!(reason.lasts(), lasts, "{text}");
            assert!(texts.insert(text));
        }
    }

    #[test]
    fn a_wmi_instance_has_to_be_the_same_device() {
        let device = r"DISPLAY\LEN40BA\4&1D653659&0&UID8388688";
        assert!(same_device(
            r"DISPLAY\LEN40BA\4&1d653659&0&UID8388688_0",
            device
        ));
        for other in [
            "",
            "_0",
            device,
            r"DISPLAY\LEN40BA\4&1d653659&0&UID8388688_",
            r"DISPLAY\LEN40BA\4&1d653659&0&UID83886880_0",
            r"DISPLAY\LEN40BA\4&1d653659&0&UID8388688_0x",
            r"DISPLAY\LEN40BA\4&1d653659&0&UID8388689_0",
        ] {
            assert!(!same_device(other, device), "{other}");
        }
        assert!(!same_device("_0", ""));
    }

    #[test]
    fn unknown_settings_and_values_are_refused_before_any_display_is_asked() {
        assert!(read("screen.other").unwrap_err().starts_with("2:"));
        for (id, value) in [
            ("screen.other", json!(5)),
            ("screen.brightness", json!(101)),
            ("screen.brightness", json!(true)),
        ] {
            assert!(
                write_checked(id, &value, "x")
                    .unwrap_err()
                    .starts_with("2:")
            );
        }
        assert!(
            write("screen.brightness", &json!(5))
                .unwrap_err()
                .starts_with("4:")
        );
    }

    /// Lab only. This exercises the WMI and brightness paths, including a write attempt.
    /// Never change brightness or process priority on a personal workstation.
    #[test]
    #[ignore = "changes brightness and process priority on a disposable Windows desktop"]
    fn live_screen() {
        assert_eq!(
            std::env::var("RUSTDECK_DISPOSABLE_ACCOUNT").as_deref(),
            Ok("yes"),
            "This test can change monitor brightness. Use a disposable test device."
        );
        let timed = |label: &str, work: &dyn Fn() -> String| {
            let begin = Instant::now();
            let result = work();
            println!("{label}: {result} [{:.1?}]", begin.elapsed());
        };
        timed("displays", &|| format!("{:?}", current().unwrap()));
        for round in 1..=6 {
            timed(&format!("reading {round}"), &|| {
                format!("{:?}", read("screen.brightness"))
            });
        }
        let view = current().unwrap();
        let display = view.main[0].clone();
        println!("owner refused: {:?}", {
            write_checked("screen.brightness", &json!(50), "another display")
        });
        timed("write without control", &|| {
            format!(
                "{:?}",
                write_checked("screen.brightness", &json!(50), &display.owner)
            )
        });
        for built_in in [false, true] {
            let display = Display {
                built_in,
                ..display.clone()
            };
            timed(&format!("fresh question, built_in {built_in}"), &|| {
                let (sender, reports) = mpsc::channel();
                let job = ask(display.clone(), true);
                thread::spawn(move || job(&sender)).join().unwrap();
                format!("{:?}", reports.iter().collect::<Vec<_>>())
            });
        }
        let _apartment = Sta::new().unwrap();
        let device = instance(&display.owner).unwrap();
        timed("WMI identity and array", &|| {
            let service = connect("root\\wmi").unwrap();
            let item = entry(&service, "WmiMonitorID", &device).unwrap();
            let name = call(&item, w!("InstanceName"), vec![]).unwrap().text();
            let maker = call(&item, w!("ManufacturerName"), vec![]).unwrap();
            format!("{device} is {name:?} {:?}", maker.numbers())
        });
        let path = format!("Win32_Process.Handle={}", std::process::id());
        let service = connect("root\\cimv2").unwrap();
        let this = || child(&service, w!("Get"), vec![path.as_str().into()]).unwrap();
        for (class, expected) in [(16_384, 6), (32, 8)] {
            let result = call(&this(), w!("SetPriority"), vec![class.into()]).unwrap();
            let now = call(&this(), w!("Priority"), vec![]).unwrap().number();
            assert_eq!((result.number(), now), (Some(0), Some(expected)));
        }
    }

    /// Runs the code for a built-in panel against tests/direct/panel.ps1: a WMI namespace of its
    /// own that holds the classes of the display driver and one stored panel. No driver is behind
    /// it, so a change has to be refused and must leave the value alone.
    #[test]
    #[ignore = "needs the WMI stand-in of tests/direct/panel.ps1"]
    fn live_panel() {
        assert_eq!(
            std::env::var("RUSTDECK_DISPOSABLE_ACCOUNT").as_deref(),
            Ok("yes"),
            "Use the WMI stand-in on a disposable test device."
        );
        let Ok(namespace) = std::env::var("RUSTDECK_PANEL") else {
            return println!("Skipped. RUSTDECK_PANEL names no WMI namespace.");
        };
        let _apartment = Sta::new().unwrap();
        let owner = current().unwrap().main[0].owner.clone();
        let begin = Instant::now();
        let panel = Panel::open(&namespace, &owner).unwrap();
        let before = panel.level().unwrap();
        println!("read in {:.1?}: {before:?}", begin.elapsed());
        assert_eq!(
            before.scale,
            Scale::Levels((0..=10).map(|n| n * 10).collect())
        );
        assert_eq!(before.percent(), Ok(40));
        let (seen, result) = change(&panel, 70, &|| true, &Gate::default());
        println!("70: {seen:?} {result:?}");
        assert_eq!(seen, Some(Ok(40)));
        assert!(matches!(result, Err(Reason::Refused(_))));
        let missing = change(&panel, 55, &|| true, &Gate::default());
        assert_eq!(missing, (None, Err(Reason::Missing(55, vec![50, 60]))));
        assert!(Panel::open(&namespace, "another monitor").is_err());
    }
}
