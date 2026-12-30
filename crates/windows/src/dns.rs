//! DNS settings that Windows stores for one adapter. Reads only and sends no query.
//!
//! GetInterfaceDnsSettings answers for the GUID it is given, so a reading can never belong to
//! another adapter. Its page asks for empty flags, but the IPv6 half is returned only with
//! DNS_SETTING_IPV6 set (verified on build 26100). SetInterfaceDnsSettings needs administrator
//! rights, which this application never requests, so there is no setter here.
use crate::network;
use serde_json::{Value, json};
use std::net::IpAddr;
use windows_sys::{
    Win32::{Foundation::NO_ERROR, NetworkManagement::IpHelper::*},
    core::GUID,
};

/// One successful reading. Windows owns its strings and lists until they are given back.
struct Settings(DNS_INTERFACE_SETTINGS3);
impl Settings {
    fn read(adapter: GUID, v6: bool) -> Result<Self, String> {
        let mut settings = DNS_INTERFACE_SETTINGS3 {
            Version: DNS_INTERFACE_SETTINGS_VERSION3,
            Flags: if v6 { u64::from(DNS_SETTING_IPV6) } else { 0 },
            ..Default::default()
        };
        // SAFETY: version 3 names exactly this structure, which stays writable during the call.
        let rc = unsafe { GetInterfaceDnsSettings(adapter, (&raw mut settings).cast()) };
        if rc != NO_ERROR {
            return Err(network::err("GetInterfaceDnsSettings", rc));
        }
        Ok(Self(settings))
    }
}
impl Drop for Settings {
    fn drop(&mut self) {
        // SAFETY: filled by one successful call with the same version and freed once.
        unsafe { FreeInterfaceDnsSettings((&raw mut self.0).cast()) }
    }
}

/// Entries of a list that Windows documents as separated by commas or spaces.
fn list(text: &str) -> impl Iterator<Item = &str> {
    text.split([',', ' ']).filter(|part| !part.is_empty())
}

/// Servers in their stored order. An entry that is no address makes the whole list unreadable,
/// because leaving it out would change the order and the count.
fn servers(text: &str) -> Result<Vec<IpAddr>, String> {
    list(text)
        .map(|part| part.split('%').next().unwrap_or(part).parse())
        .collect::<Result<_, _>>()
        .map_err(|_| "3: Windows reports a DNS server list that cannot be read here".into())
}

/// Encryption of one server, from the documented flags of DNS_DOH_SERVER_SETTINGS.
fn encryption(server: Option<&IpAddr>, flags: u64, template: &str) -> Value {
    let has = |flag: u32| flags & u64::from(flag) != 0;
    json!({
        "server":server,
        "mode":if has(DNS_DOH_SERVER_SETTINGS_ENABLE) {
            "template"
        } else if has(DNS_DOH_SERVER_SETTINGS_ENABLE_AUTO) {
            "automatic"
        } else {
            "off"
        },
        "template":(!template.is_empty()).then_some(template),
        "fallback":has(DNS_DOH_SERVER_SETTINGS_FALLBACK_TO_UDP)
    })
}

/// Encryption of the listed servers. Null when Windows returns a kind this code does not know.
///
/// # Safety
/// The array must belong to a live successful reading and hold `count` elements.
unsafe fn encrypted(
    count: u32,
    first: *const DNS_SERVER_PROPERTY,
    servers: &[IpAddr],
) -> Option<Vec<Value>> {
    if count == 0 || first.is_null() {
        return Some(Vec::new());
    }
    // SAFETY: the caller guarantees the array. Every pointer in it stays valid with the reading.
    unsafe {
        std::slice::from_raw_parts(first, count as usize)
            .iter()
            .map(|p| {
                if p.Version != DNS_SERVER_PROPERTY_VERSION1 || p.Type != DnsServerDohProperty {
                    return None;
                }
                let doh = p.Property.DohSettings.as_ref()?;
                Some(encryption(
                    servers.get(p.ServerIndex as usize),
                    doh.Flags,
                    &network::wide(doh.Template),
                ))
            })
            .collect()
    }
}

/// Whether this family uses the servers of the network or servers somebody entered.
fn source(adapter: &[IpAddr], profile: &[IpAddr]) -> &'static str {
    match (adapter.is_empty(), profile.is_empty()) {
        (true, true) => "automatic",
        (false, true) => "manual",
        (true, false) => "profile",
        (false, false) => "both",
    }
}

fn family(adapter: GUID, v6: bool) -> Result<Value, String> {
    let read = Settings::read(adapter, v6)?;
    let s = &read.0;
    // SAFETY: every string is null or terminated and lives as long as the reading.
    let (own, profile, suffix, search, more) = unsafe {
        (
            network::wide(s.NameServer),
            network::wide(s.ProfileNameServer),
            network::wide(s.Domain),
            network::wide(s.SearchList),
            network::wide(s.SupplementalSearchList),
        )
    };
    let (own, profile) = (servers(&own)?, servers(&profile)?);
    // SAFETY: both arrays belong to the reading above, with the counts Windows returned.
    let encryption = unsafe {
        encrypted(s.cServerProperties, s.ServerProperties, &own)
            .zip(encrypted(
                s.cProfileServerProperties,
                s.ProfileServerProperties,
                &profile,
            ))
            .map(|(a, b)| [a, b].concat())
    };
    Ok(json!({
        "source":source(&own, &profile),"servers":own,"profile":profile,
        "encryption":encryption,"suffix":suffix,
        "search":list(&search).chain(list(&more)).collect::<Vec<_>>(),
        "register":s.RegistrationEnabled!=0,"register_name":s.RegisterAdapterName!=0,
        "multicast":s.EnableLLMNR!=0
    }))
}

/// DNS settings of the adapter with this GUID, for IPv4 and IPv6 separately. A family that
/// Windows does not report is null. Servers handed out by the network are not part of it.
pub fn read(id: &str) -> Result<Value, String> {
    let adapter = network::parse_id(id)?;
    match (family(adapter, false), family(adapter, true)) {
        (Err(e), Err(_)) => Err(e),
        (v4, v6) => Ok(json!({"id":id.to_ascii_lowercase(),"ipv4":v4.ok(),"ipv6":v6.ok()})),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn server_lists_keep_their_order_and_reject_foreign_text() {
        let text = |s| servers(s).map(|v| v.iter().map(IpAddr::to_string).collect::<Vec<_>>());
        assert_eq!(text("").unwrap(), Vec::<String>::new());
        assert_eq!(
            text("192.0.2.54,192.0.2.53").unwrap(),
            ["192.0.2.54", "192.0.2.53"]
        );
        assert_eq!(
            text("2001:db8::53, fe80::1%12").unwrap(),
            ["2001:db8::53", "fe80::1"]
        );
        assert!(text("192.0.2.53,resolver").unwrap_err().starts_with("3:"));
    }
    #[test]
    fn automatic_manual_and_profile_servers_are_told_apart() {
        let one = [IpAddr::from([192, 0, 2, 53])];
        assert_eq!(source(&[], &[]), "automatic");
        assert_eq!(source(&one, &[]), "manual");
        assert_eq!(source(&[], &one), "profile");
        assert_eq!(source(&one, &one), "both");
    }
    #[test]
    fn encryption_names_its_server_and_an_unencrypted_fallback() {
        let one = IpAddr::from([192, 0, 2, 53]);
        // 6 is what build 26100 returns for a template with the fallback allowed.
        let v = encryption(Some(&one), 6, "https://doh.example/dns-query");
        assert_eq!(
            (&v["mode"], &v["fallback"]),
            (&json!("template"), &json!(true))
        );
        assert_eq!(v["server"], "192.0.2.53");
        let v = encryption(None, 1, "");
        assert_eq!(
            (&v["mode"], &v["fallback"]),
            (&json!("automatic"), &json!(false))
        );
        assert!(v["template"].is_null() && v["server"].is_null());
        assert_eq!(encryption(Some(&one), 0, "")["mode"], "off");
    }
    #[test]
    fn a_reading_needs_a_valid_adapter() {
        assert!(read("192.0.2.1").unwrap_err().starts_with("2:"));
    }
}
