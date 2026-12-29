//! Push-only MMDevice and endpoint volume notifications.
//! No callbacks hold Rust window pointers, query a device or wait on a lock.
use crate::{Apartment, audio, error};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, PROPERTYKEY, WPARAM},
        Media::Audio::{Endpoints::*, *},
        UI::WindowsAndMessaging::{PostMessageW, WM_APP},
    },
    core::{PCWSTR, implement},
};

#[implement(IMMNotificationClient, IAudioEndpointVolumeCallback)]
struct Listener {
    window: isize,
    message: u32,
}

impl Listener {
    fn post(&self, kind: usize) -> windows::core::Result<()> {
        // SAFETY: user32 validates the opaque HWND. No pointers or borrowed
        // callback buffers cross threads, and stale messages carry no data.
        let _ = unsafe {
            PostMessageW(
                Some(HWND(self.window as *mut _)),
                self.message,
                WPARAM(kind),
                LPARAM(0),
            )
        };
        Ok(())
    }
}

impl IMMNotificationClient_Impl for Listener_Impl {
    fn OnDeviceStateChanged(&self, _: &PCWSTR, _: DEVICE_STATE) -> windows::core::Result<()> {
        self.post(1)
    }
    fn OnDeviceAdded(&self, _: &PCWSTR) -> windows::core::Result<()> {
        self.post(1)
    }
    fn OnDeviceRemoved(&self, _: &PCWSTR) -> windows::core::Result<()> {
        self.post(1)
    }
    fn OnDefaultDeviceChanged(
        &self,
        flow: EDataFlow,
        _: ERole,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        if flow == eRender {
            self.post(1)
        } else {
            Ok(())
        }
    }
    fn OnPropertyValueChanged(&self, _: &PCWSTR, key: &PROPERTYKEY) -> windows::core::Result<()> {
        if *key == windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName {
            self.post(1)
        } else {
            Ok(())
        }
    }
}
impl IAudioEndpointVolumeCallback_Impl for Listener_Impl {
    fn OnNotify(&self, _: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        self.post(2)
    }
}

/// Drop on the creating thread before destroying the window. All COM references
/// are fields declared before the apartment, so the apartment is released last.
pub struct Subscription {
    notifier: IMMNotificationClient,
    callback: IAudioEndpointVolumeCallback,
    endpoints: Vec<IAudioEndpointVolume>,
    devices: IMMDeviceEnumerator,
    _apartment: Apartment,
}

impl Drop for Subscription {
    fn drop(&mut self) {
        // SAFETY: all registrations are paired and both callback references
        // remain alive until the last unregister call has completed.
        unsafe {
            let _ = self
                .devices
                .UnregisterEndpointNotificationCallback(&self.notifier);
            for endpoint in &self.endpoints {
                let _ = endpoint.UnregisterControlChangeNotify(&self.callback);
            }
        }
    }
}

/// On wParam 1, renew this guard to cover newly attached endpoints.
/// On wParam 2, refresh the current output without changing its identity.
pub fn subscribe(hwnd: isize, msg: u32) -> Result<Subscription, String> {
    use windows::core::Interface;
    if hwnd == 0 || !(WM_APP..=0xbfff).contains(&msg) {
        return Err("2: Expected a private window message".into());
    }
    let apartment = Apartment::new()?;
    let devices = audio::enumerator()?;
    let notifier: IMMNotificationClient = Listener {
        window: hwnd,
        message: msg,
    }
    .into();
    let callback = notifier
        .cast()
        .map_err(|e| error("IAudioEndpointVolumeCallback", e))?;
    // SAFETY: Subscription keeps both the enumerator and listener alive.
    unsafe { devices.RegisterEndpointNotificationCallback(&notifier) }
        .map_err(|e| error("RegisterEndpointNotificationCallback", e))?;
    let mut guard = Subscription {
        notifier,
        callback,
        endpoints: Vec::new(),
        devices,
        _apartment: apartment,
    };
    guard.refresh()?;
    Ok(guard)
}

impl Subscription {
    /// Refresh device subscriptions in response to a topology change.
    pub fn refresh(&mut self) -> Result<(), String> {
        let devices = audio::active(&self.devices)?;
        // SAFETY: all changes happen outside callbacks in the parent apartment.
        unsafe {
            for endpoint in self.endpoints.drain(..) {
                let _ = endpoint.UnregisterControlChangeNotify(&self.callback);
            }
            for device in devices {
                // A disappearing endpoint must not disable notifications for others.
                if let Ok(endpoint) = audio::activate(&device)
                    && endpoint.RegisterControlChangeNotify(&self.callback).is_ok()
                {
                    self.endpoints.push(endpoint);
                }
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "read-only Core Audio subscription on an interactive Windows desktop"]
    fn register_refresh_and_unsubscribe() {
        use windows::{Win32::UI::WindowsAndMessaging::*, core::w};
        // SAFETY: private message-only window created and destroyed on this
        // test thread. No callback survives the subscription scope.
        let hidden = unsafe {
            CreateWindowExW(
                WINDOW_EX_STYLE(0),
                w!("STATIC"),
                None,
                WINDOW_STYLE(0),
                0,
                0,
                1,
                1,
                Some(HWND_MESSAGE),
                None,
                None,
                None,
            )
        }
        .unwrap();
        {
            let mut subscription = subscribe(hidden.0 as isize, WM_APP + 100).unwrap();
            subscription.refresh().unwrap();
        }
        unsafe { DestroyWindow(hidden) }.unwrap();
    }
}
