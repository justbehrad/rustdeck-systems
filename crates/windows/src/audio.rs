//! An endpoint is always addressed by the ID captured at review time.
//! Neither friendly names nor the current default are write targets.
use super::{Input, Output, error, write_error};
use serde_json::{Value, json};
use windows::{
    Win32::{
        Devices::FunctionDiscovery::PKEY_Device_FriendlyName,
        Media::Audio::{Endpoints::IAudioEndpointVolume, *},
        System::Com::{
            StructuredStorage::{PropVariantClear, PropVariantToStringAlloc},
            *,
        },
    },
    core::{Interface, PCWSTR, PWSTR},
};

pub(super) fn enumerator() -> Result<IMMDeviceEnumerator, String> {
    // SAFETY: the provider or subscription owns an initialized apartment.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_INPROC_SERVER) }
        .map_err(|e| error("MMDeviceEnumerator", e))
}

fn take_text(text: PWSTR) -> Result<String, String> {
    if text.is_null() {
        return Err("3: Missing endpoint text".into());
    }
    // SAFETY: only GetId and PropVariantToStringAlloc outputs are passed here.
    // These are terminated, COM-allocated strings. Always release on conversion failure.
    unsafe {
        let owned = text
            .to_string()
            .map_err(|_| "3: Invalid UTF-16 in endpoint text".to_owned());
        CoTaskMemFree(Some(text.0.cast()));
        owned
    }
}

pub(super) fn id(device: &IMMDevice) -> Result<String, String> {
    // SAFETY: caller keeps device alive, take_text frees its allocated return value.
    take_text(unsafe { device.GetId() }.map_err(|e| error("GetId", e))?)
}

fn name(device: &IMMDevice) -> Result<String, String> {
    // SAFETY: the borrowed device and property store outlive GetValue. The owning
    // PROPVARIANT is cleared after making an independent copy of the string.
    unsafe {
        let store = device
            .OpenPropertyStore(STGM_READ)
            .map_err(|e| error("OpenPropertyStore", e))?;
        let mut property = store
            .GetValue(&PKEY_Device_FriendlyName)
            .map_err(|e| error("GetValue", e))?;
        let text = PropVariantToStringAlloc(&property).map_err(|e| error("FriendlyName", e));
        let _ = PropVariantClear(&mut property);
        take_text(text?)
    }
}

pub(super) fn active(en: &IMMDeviceEnumerator) -> Result<Vec<IMMDevice>, String> {
    connected(en, eRender)
}
fn connected(en: &IMMDeviceEnumerator, flow: EDataFlow) -> Result<Vec<IMMDevice>, String> {
    // SAFETY: collection owns the enumerated references until Item clones them.
    unsafe {
        let devices = en
            .EnumAudioEndpoints(flow, DEVICE_STATE_ACTIVE)
            .map_err(|e| error("EnumAudioEndpoints", e))?;
        let count = devices.GetCount().map_err(|e| error("GetCount", e))?;
        (0..count)
            .map(|i| {
                devices
                    .Item(i)
                    .map_err(|e| error("IMMDeviceCollection::Item", e))
            })
            .collect()
    }
}

/// The endpoint Windows uses for a role now. It is only shown, never a write target.
fn preferred(en: &IMMDeviceEnumerator, flow: EDataFlow, role: ERole) -> Option<String> {
    // SAFETY: no raw memory is shared, and the returned device is an owned reference.
    unsafe { en.GetDefaultAudioEndpoint(flow, role) }
        .ok()
        .and_then(|d| id(&d).ok())
}

pub(super) fn outputs(en: &IMMDeviceEnumerator) -> Result<Vec<Output>, String> {
    list(en, eRender)
}

/// Inputs with their level. A device that vanishes meanwhile keeps its name without a level.
pub(super) fn inputs(en: &IMMDeviceEnumerator) -> Result<Vec<Input>, String> {
    let calls = preferred(en, eCapture, eCommunications);
    let list = list(en, eCapture)?.into_iter().map(|device| {
        let control = open(en, &device.id, eCapture).ok();
        let value = |id| Some(read(control.as_ref()?, id).ok()?.0);
        Input {
            calls: calls.as_ref() == Some(&device.id),
            volume: value("audio.volume").and_then(|v| v.as_u64()),
            mute: value("audio.mute").and_then(|v| v.as_bool()),
            device,
        }
    });
    Ok(list.collect())
}

fn list(en: &IMMDeviceEnumerator, flow: EDataFlow) -> Result<Vec<Output>, String> {
    let default = preferred(en, flow, eMultimedia);
    let mut list = Vec::new();
    for device in connected(en, flow)? {
        let id = id(&device)?;
        let name = name(&device)
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| format!("Audio #{}", list.len() + 1));
        list.push(Output {
            default: default.as_ref() == Some(&id),
            id,
            name,
        });
    }
    distinguish(&mut list);
    Ok(list)
}

fn distinguish(list: &mut [Output]) {
    list.sort_by(|a, b| a.name.cmp(&b.name).then(a.id.cmp(&b.id)));
    for group in list.chunk_by_mut(|a, b| a.name == b.name) {
        if group.len() > 1 {
            for (index, output) in group.iter_mut().enumerate() {
                output.name.push_str(&format!(" · #{}", index + 1));
            }
        }
    }
}

pub(super) fn activate(device: &IMMDevice) -> Result<IAudioEndpointVolume, String> {
    // SAFETY: EndpointVolume requires no activation parameters.
    unsafe { device.Activate(CLSCTX_ALL, None) }.map_err(|e| error("IAudioEndpointVolume", e))
}

pub(super) fn endpoint(
    en: &IMMDeviceEnumerator,
    target: &str,
) -> Result<IAudioEndpointVolume, String> {
    open(en, target, eRender)
}
fn open(
    en: &IMMDeviceEnumerator,
    target: &str,
    flow: EDataFlow,
) -> Result<IAudioEndpointVolume, String> {
    let wide: Vec<_> = target.encode_utf16().chain([0]).collect();
    // SAFETY: wide is a live terminated buffer for this synchronous lookup.
    // Reject disconnected and aliased endpoints and the other direction even on stale input.
    unsafe {
        let device = en
            .GetDevice(PCWSTR(wide.as_ptr()))
            .map_err(|e| error("Output unavailable", e))?;
        let direction: IMMEndpoint = device.cast().map_err(|e| error("IMMEndpoint", e))?;
        if device.GetState().map_err(|e| error("GetState", e))? != DEVICE_STATE_ACTIVE
            || direction
                .GetDataFlow()
                .map_err(|e| error("GetDataFlow", e))?
                != flow
            || id(&device)? != target
        {
            return Err("3: Output disconnected. Reconnect it or select another output.".into());
        }
        activate(&device)
    }
}

pub(super) fn read(endpoint: &IAudioEndpointVolume, id: &str) -> Result<(Value, Value), String> {
    // SAFETY: the endpoint is an owned render interface for this apartment.
    unsafe {
        if id == "audio.mute" {
            let value = json!(
                endpoint
                    .GetMute()
                    .map_err(|e| error("GetMute", e))?
                    .as_bool()
            );
            return Ok((value.clone(), value));
        }
        let scalar = endpoint
            .GetMasterVolumeLevelScalar()
            .map_err(|e| error("GetMasterVolumeLevelScalar", e))?;
        if !(0.0..=1.0).contains(&scalar) {
            return Err("3: Invalid volume scalar returned by device".into());
        }
        Ok((
            json!((scalar * 100.0).round() as u32),
            json!(f64::from(scalar)),
        ))
    }
}

// Integers are user percentages. Floats are raw recovery values from a previous read.
fn scalar(value: &Value) -> Result<f32, String> {
    domain::validate_write("audio.volume", value)?;
    let v = value.as_f64().ok_or("2: Expected volume")?;
    Ok(if value.is_f64() {
        v as f32
    } else {
        (v / 100.0) as f32
    })
}

pub(super) fn write(
    endpoint: &IAudioEndpointVolume,
    id: &str,
    value: &Value,
) -> Result<(), String> {
    // SAFETY: both calls accept a null event context and no retained arguments.
    // The operations are deliberately independent. Never infer mute from volume.
    unsafe {
        if id == "audio.mute" {
            endpoint
                .SetMute(
                    value.as_bool().ok_or("2: Expected mute state")?,
                    std::ptr::null(),
                )
                .map_err(|e| write_error("SetMute", e))
        } else {
            endpoint
                .SetMasterVolumeLevelScalar(scalar(value)?, std::ptr::null())
                .map_err(|e| write_error("SetMasterVolumeLevelScalar", e))
        }
    }
}

pub(super) fn verified(endpoint: &IAudioEndpointVolume, raw: &Value, requested: &Value) -> bool {
    let (Ok(goal), Some(actual)) = (scalar(requested), raw.as_f64()) else {
        return false;
    };
    let (mut index, mut count) = (0, 0);
    // SAFETY: both mutable UINTs are unique and valid until the method returns.
    let steps = unsafe { endpoint.GetVolumeStepInfo(&mut index, &mut count) }
        .is_ok()
        .then_some(count)
        .filter(|n| *n > 1 && index < *n);
    matches_scalar(actual as f32, goal, requested.is_f64(), steps)
}

fn matches_scalar(actual: f32, goal: f32, restore: bool, steps: Option<u32>) -> bool {
    // Endpoint steps are audio-tapered. Use at most half a nominal scalar
    // interval, never more than the displayed precision. Exact raw restores
    // and devices without reported steps only allow float roundoff.
    let mut tolerance = f32::EPSILON * 2.0;
    if let Some(count) = steps
        && !restore
    {
        if (actual * 100.0).round() != (goal * 100.0).round() {
            return false;
        }
        tolerance += (0.5 / (count - 1) as f32).min(0.005);
    }
    (actual - goal).abs() <= tolerance
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn percentages_and_scalars_stay_distinct() {
        assert_eq!(scalar(&json!(1)).unwrap(), 0.01);
        assert_eq!(scalar(&json!(1.0)).unwrap(), 1.0);
        assert!(scalar(&json!(1.1)).is_err());
        assert!(scalar(&json!(101)).is_err());
        assert!(matches_scalar(0.319, 0.32, false, Some(101)));
        assert!(!matches_scalar(0.319, 0.32, true, Some(101)));
        assert!(!matches_scalar(0.319, 0.32, false, Some(1001)));
        assert!(!matches_scalar(0.42, 0.32, false, Some(2)));
        assert!(!matches_scalar(0.32, 0.321, false, None));
    }
    #[test]
    fn same_name_outputs_keep_identity() {
        let mut list = ["b", "a"].map(|id| Output {
            id: id.into(),
            name: "Monitor".into(),
            default: id == "b",
        });
        distinguish(&mut list);
        assert_ne!(list[0].name, list[1].name);
        assert_eq!(list[1].id, "b");
        assert!(list[1].default);
    }
}
