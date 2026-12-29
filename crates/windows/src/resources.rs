//! Read-only snapshots. GetSystemTimes includes idle ticks in kernel time.
use serde_json::{Value, json};
use windows_sys::Win32::{
    Foundation::FILETIME,
    System::{
        SystemInformation::{GetTickCount64, GlobalMemoryStatusEx, MEMORYSTATUSEX},
        Threading::GetSystemTimes,
    },
};

#[derive(Clone, Copy)]
struct Times {
    idle: u64,
    kernel: u64,
    user: u64,
}
impl Times {
    fn busy_since(self, old: Self) -> Option<f64> {
        let total = self
            .kernel
            .checked_sub(old.kernel)?
            .checked_add(self.user.checked_sub(old.user)?)?;
        let used = total.checked_sub(self.idle.checked_sub(old.idle)?)?;
        if total == 0 {
            return None;
        }
        Some(100.0 * used as f64 / total as f64)
    }
}
fn ticks(t: FILETIME) -> u64 {
    (u64::from(t.dwHighDateTime) << 32) | u64::from(t.dwLowDateTime)
}

#[derive(Default)]
pub struct Monitor(Option<Times>);
impl Monitor {
    pub fn sample(&mut self, reset: bool) -> Result<Value, String> {
        let mut idle = FILETIME::default();
        let mut kernel = FILETIME::default();
        let mut user = FILETIME::default();
        let mut memory = MEMORYSTATUSEX {
            dwLength: std::mem::size_of::<MEMORYSTATUSEX>() as u32,
            ..Default::default()
        };
        // SAFETY: the three distinct writable FILETIMEs and sized memory structure
        // live through the synchronous calls. Windows retains no pointers.
        if unsafe {
            GetSystemTimes(&mut idle, &mut kernel, &mut user) == 0
                || GlobalMemoryStatusEx(&mut memory) == 0
        } {
            self.0 = None;
            return Err(format!("3: {}", std::io::Error::last_os_error()));
        }
        let current = Times {
            idle: ticks(idle),
            kernel: ticks(kernel),
            user: ticks(user),
        };
        let previous = self.0.replace(current);
        let cpu = previous
            .filter(|_| !reset)
            .and_then(|old| current.busy_since(old));
        // SAFETY: GetTickCount64 takes no arguments and returns a value.
        let up = unsafe { GetTickCount64() } / 1000;
        Ok(
            json!({"cpuPercent":cpu,"memoryTotalBytes":memory.ullTotalPhys,"memoryAvailableBytes":memory.ullAvailPhys,"uptimeSeconds":up}),
        )
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn cpu_excludes_idle_and_rejects_stale_counters() {
        let start = Times {
            idle: 5,
            kernel: 10,
            user: 5,
        };
        let end = Times {
            idle: 20,
            kernel: 26,
            user: 9,
        };
        assert_eq!(end.busy_since(start), Some(25.0));
        assert_eq!(end.busy_since(end), None);
        assert_eq!(start.busy_since(end), None);
        assert_eq!(Times { idle: 50, ..end }.busy_since(start), None);
    }
    #[test]
    fn first_sample_reports_memory_without_guessing_cpu() {
        let mut monitor = Monitor::default();
        let snapshot = monitor.sample(true).unwrap();
        assert!(snapshot["cpuPercent"].is_null());
        assert!(snapshot["memoryTotalBytes"].as_u64().unwrap() > 0);
        assert!(monitor.sample(true).unwrap()["cpuPercent"].is_null());
    }
}
