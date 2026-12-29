//! Windows presentation boundary. Hosts a framework view on the original STA.
//! Input from the presentation assembly is plain data, never markup or commands.
use serde_json::{Value, json};
use std::{ffi::c_void, os::windows::ffi::OsStrExt, ptr::null_mut};
use windows_sys::{
    Win32::{
        System::Com::{COINIT_APARTMENTTHREADED, CoInitializeEx, CoTaskMemAlloc, CoUninitialize},
        UI::WindowsAndMessaging::{MB_ICONERROR, MessageBoxW},
    },
    core::GUID,
};
type Host = *mut *const *const c_void;
#[link(name = "mscoree", kind = "raw-dylib")]
unsafe extern "system" {
    fn CorBindToRuntimeEx(
        version: *const u16,
        flavor: *const u16,
        flags: u32,
        class: *const GUID,
        iid: *const GUID,
        host: *mut Host,
    ) -> i32;
}
fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}
pub fn failure(s: &str) {
    // SAFETY: both UTF-16 buffers are terminated and live through MessageBoxW.
    unsafe {
        MessageBoxW(
            null_mut(),
            wide(s).as_ptr(),
            wide("RustDeck Systems").as_ptr(),
            MB_ICONERROR,
        );
    }
}
extern "system" fn dispatch(p: *const u16, n: i32) -> *mut u16 {
    if p.is_null() || !(0..=1048576).contains(&n) {
        return null_mut();
    }
    // SAFETY: the managed delegate pins its LPWStr for this call and passes UTF-16 code units.
    let text = String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p, n as usize) });
    let answer = serde_json::from_str::<Value>(&text)
        .map_err(|e| e.to_string())
        .and_then(super::handle)
        .unwrap_or_else(|e| json!({"error":e}));
    let buf = wide(&answer.to_string());
    // SAFETY: ownership of this buffer passes to Marshal.FreeCoTaskMem on return.
    unsafe {
        let dest = CoTaskMemAlloc(buf.len() * 2).cast::<u16>();
        if !dest.is_null() {
            std::ptr::copy_nonoverlapping(buf.as_ptr(), dest, buf.len());
        }
        dest
    }
}
pub fn run() -> Result<(), String> {
    let path = std::env::current_exe()
        .map_err(|e| e.to_string())?
        .with_file_name("RustDeck.View.dll");
    if !path.is_file() {
        return Err(
            "RustDeck.View.dll is missing. Extract the complete package before starting.".into(),
        );
    }
    let file: Vec<_> = path.as_os_str().encode_wide().chain([0]).collect();
    let mut host: Host = null_mut();
    let cls = GUID::from_u128(0x90f1a06e_7712_4762_86b5_7a5eba6bdb02);
    let iid = GUID::from_u128(0x90f1a06c_7712_4762_86b5_7a5eba6bdb02);
    // SAFETY: ICLRRuntimeHost inherits IUnknown. Slots 3 and 11 are Start and
    // ExecuteInDefaultAppDomain. The pinned function address is valid for this process.
    unsafe {
        let init = CoInitializeEx(null_mut(), COINIT_APARTMENTTHREADED as u32);
        let mut hr = CorBindToRuntimeEx(
            wide("v4.0.30319").as_ptr(),
            wide("wks").as_ptr(),
            0,
            &cls,
            &iid,
            &mut host,
        );
        if hr >= 0 && !host.is_null() {
            let vt = *host;
            let start: extern "system" fn(Host) -> i32 = std::mem::transmute(*vt.add(3));
            let execute: extern "system" fn(
                Host,
                *const u16,
                *const u16,
                *const u16,
                *const u16,
                *mut u32,
            ) -> i32 = std::mem::transmute(*vt.add(11));
            let release: extern "system" fn(Host) -> u32 = std::mem::transmute(*vt.add(2));
            hr = start(host);
            if hr >= 0 {
                let mut ret = 0;
                hr = execute(
                    host,
                    file.as_ptr(),
                    wide("RustDeck.View").as_ptr(),
                    wide("Run").as_ptr(),
                    wide(&(dispatch as *const () as usize).to_string()).as_ptr(),
                    &mut ret,
                );
            }
            release(host);
        }
        if init >= 0 {
            CoUninitialize();
        }
        if hr < 0 {
            return Err(format!(
                "Windows presentation could not start (0x{hr:08X}). Check .NET Framework 4.8 and the portable files."
            ));
        }
    }
    Ok(())
}
