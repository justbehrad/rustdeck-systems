//! Typed values below HKEY_CURRENT_USER. Callers pass constants only. No key, name or
//! data ever comes from a profile, the console or the user interface.
use crate::{custom, error, write_error};
use std::ffi::c_void;
use windows::{
    Win32::{
        Foundation::{ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_SUCCESS, LPARAM, WPARAM},
        System::Registry::{
            HKEY_CURRENT_USER, REG_DWORD, REG_ROUTINE_FLAGS, REG_SZ, REG_VALUE_TYPE,
            RRF_RT_REG_DWORD, RRF_RT_REG_SZ, RegGetValueW, RegSetKeyValueW,
        },
        UI::WindowsAndMessaging::{
            HWND_BROADCAST, SMTO_ABORTIFHUNG, SendMessageTimeoutW, WM_SETTINGCHANGE,
        },
    },
    core::{HSTRING, PCWSTR},
};

/// Returns the number of bytes written, or nothing when the value does not exist.
fn get(
    key: &str,
    name: &str,
    accepted: REG_ROUTINE_FLAGS,
    data: *mut c_void,
    capacity: usize,
) -> Result<Option<usize>, String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    let mut size = capacity as u32;
    // SAFETY: both strings are terminated and outlive the call. The caller passes a live,
    // aligned buffer of exactly `capacity` writable bytes, and Windows writes no more.
    let result = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            accepted,
            None,
            Some(data),
            Some(&raw mut size),
        )
    };
    match result {
        ERROR_SUCCESS => Ok(Some(size as usize)),
        ERROR_FILE_NOT_FOUND => Ok(None),
        ERROR_MORE_DATA => Err(custom()),
        e => Err(error("RegGetValue", e.into())),
    }
}

pub(crate) fn word(key: &str, name: &str) -> Result<Option<u32>, String> {
    let mut data = 0_u32;
    let size = size_of::<u32>();
    let read = get(
        key,
        name,
        RRF_RT_REG_DWORD,
        (&raw mut data).cast::<c_void>(),
        size,
    )?;
    Ok(read.map(|_| data))
}

/// A short string. Longer data is not one of our documented values.
pub(crate) fn text(key: &str, name: &str) -> Result<Option<String>, String> {
    let mut data = [0_u16; 128];
    let size = size_of_val(&data);
    let read = get(
        key,
        name,
        RRF_RT_REG_SZ,
        data.as_mut_ptr().cast::<c_void>(),
        size,
    )?;
    let Some(bytes) = read else { return Ok(None) };
    // RegGetValue always terminates the string and counts the terminator.
    let length = data[..bytes / 2]
        .iter()
        .position(|c| *c == 0)
        .ok_or_else(custom)?;
    String::from_utf16(&data[..length])
        .map(Some)
        .map_err(|_| custom())
}

fn set(key: &str, name: &str, kind: REG_VALUE_TYPE, data: &[u8]) -> Result<(), String> {
    let (key, name) = (HSTRING::from(key), HSTRING::from(name));
    // SAFETY: both strings are terminated, and data points to exactly the bytes whose
    // length is passed. Everything outlives this synchronous call.
    unsafe {
        RegSetKeyValueW(
            HKEY_CURRENT_USER,
            &key,
            &name,
            kind.0,
            Some(data.as_ptr().cast::<c_void>()),
            data.len() as u32,
        )
    }
    .ok()
    .map_err(|e| write_error("RegSetKeyValue", e))
}

pub(crate) fn set_word(key: &str, name: &str, value: u32) -> Result<(), String> {
    set(key, name, REG_DWORD, &value.to_le_bytes())
}

pub(crate) fn set_text(key: &str, name: &str, value: &str) -> Result<(), String> {
    let data: Vec<u8> = value
        .encode_utf16()
        .chain([0])
        .flat_map(u16::to_le_bytes)
        .collect();
    set(key, name, REG_SZ, &data)
}

/// Tells running programs which area changed. The value is already stored, so a program
/// that does not answer in time is not an error.
pub(crate) fn announce(area: &str) {
    if area.is_empty() {
        return;
    }
    let area = HSTRING::from(area);
    // SAFETY: WM_SETTINGCHANGE carries a terminated string that User32 copies for each
    // receiver. It outlives this call, which waits a bounded time per window.
    unsafe {
        SendMessageTimeoutW(
            HWND_BROADCAST,
            WM_SETTINGCHANGE,
            WPARAM(0),
            LPARAM(PCWSTR(area.as_ptr()).0 as isize),
            SMTO_ABORTIFHUNG,
            100,
            None,
        );
    }
}
