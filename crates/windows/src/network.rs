//! Local network telemetry only. No sockets, name resolution, WLAN scans or writes.
//! IDs bind traffic history to the selected adapter across display-name changes.
use serde_json::{Value, json};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use windows::Networking::Connectivity::{
    NetworkAuthenticationType as Auth, NetworkConnectivityLevel as Level, NetworkCostType as Cost,
    NetworkEncryptionType as Encryption, NetworkInformation,
};
use windows_sys::{
    Win32::{
        Foundation::{ERROR_BUFFER_OVERFLOW, ERROR_NO_DATA, NO_ERROR},
        NetworkManagement::{
            IpHelper::*,
            Ndis::{IfOperStatusUp, NET_LUID_LH},
        },
        Networking::WinSock::{
            AF_INET, AF_INET6, AF_UNSPEC, SOCKADDR_IN, SOCKADDR_IN6, SOCKET_ADDRESS,
        },
    },
    core::GUID,
};

fn err(op: &str, code: u32) -> String {
    format!("3: {op} (0x{code:08X})")
}

fn format_id(id: GUID) -> String {
    let win = windows_core::GUID::from_values(id.data1, id.data2, id.data3, id.data4);
    format!("{win:?}").to_ascii_lowercase()
}

fn parse_id(id: &str) -> Result<GUID, String> {
    let mut value = 0u128;
    let invalid = || "2: Invalid adapter identifier".to_owned();
    if id.len() != 36 {
        return Err(invalid());
    }
    for (index, byte) in id.bytes().enumerate() {
        if matches!(index, 8 | 13 | 18 | 23) {
            if byte != b'-' {
                return Err(invalid());
            }
        } else {
            value = (value << 4) | u128::from(char::from(byte).to_digit(16).ok_or_else(invalid)?);
        }
    }
    Ok(GUID::from_u128(value))
}

fn entry(luid: NET_LUID_LH) -> Result<MIB_IF_ROW2, String> {
    let mut row = MIB_IF_ROW2 {
        InterfaceLuid: luid,
        ..Default::default()
    };
    // SAFETY: this is a full writable row with its LUID selected and index zero.
    let rc = unsafe { GetIfEntry2(&mut row) };
    if rc != NO_ERROR {
        Err(err("GetIfEntry2", rc))
    } else {
        Ok(row)
    }
}

/// Total received and sent octets, in that order. Treat a decreasing sample as
/// a driver restart or counter reset. Never move a chart to a replacement NIC.
pub fn counters(id: &str) -> Result<(u64, u64), String> {
    let guid = parse_id(id)?;
    let mut luid = NET_LUID_LH::default();
    // SAFETY: both owned structures remain live for the duration of this call.
    let rc = unsafe { ConvertInterfaceGuidToLuid(&guid, &mut luid) };
    if rc != NO_ERROR {
        return Err(err("ConvertInterfaceGuidToLuid", rc));
    }
    let row = entry(luid)?;
    if !format_id(row.InterfaceGuid).eq_ignore_ascii_case(id) {
        return Err("3: Adapter identity changed".into());
    }
    Ok((row.InOctets, row.OutOctets))
}

fn speed(bits: u64) -> Option<u64> {
    (!matches!(bits, 0 | u64::MAX)).then_some(bits)
}

fn kind(ty: u32) -> String {
    match ty {
        IF_TYPE_ETHERNET_CSMACD => "Ethernet".into(),
        IF_TYPE_IEEE80211 => "Wi-Fi".into(),
        IF_TYPE_PPP => "PPP".into(),
        IF_TYPE_TUNNEL => "Tunnel".into(),
        IF_TYPE_WWANPP | IF_TYPE_WWANPP2 => "Cellular".into(),
        other => format!("IANA {other}"),
    }
}

/// # Safety
/// Pointer must be null or a valid NUL-terminated UTF-16 string in the live
/// GetAdaptersAddresses buffer. Only copies, never takes ownership.
unsafe fn wide(ptr: *const u16) -> String {
    if ptr.is_null() {
        return String::new();
    }
    // SAFETY: the OS returned this string with the snapshot.
    unsafe { windows_core::PCWSTR::from_raw(ptr).to_string() }.unwrap_or_default()
}

/// # Safety
/// The address must come from a live IP Helper snapshot.
unsafe fn address(addr: &SOCKET_ADDRESS) -> Option<IpAddr> {
    let ptr = addr.lpSockaddr;
    let len = usize::try_from(addr.iSockaddrLength).ok()?;
    if ptr.is_null() || len < size_of::<u16>() {
        return None;
    }
    // SAFETY: the family tag is the first two bytes of a SOCKADDR. Read only
    // enough bytes for the declared family, accepting unaligned OS storage.
    unsafe {
        match ptr.cast::<u16>().read_unaligned() {
            AF_INET if len >= size_of::<SOCKADDR_IN>() => {
                let row = ptr.cast::<SOCKADDR_IN>().read_unaligned();
                Some(Ipv4Addr::from(row.sin_addr.S_un.S_addr.to_ne_bytes()).into())
            }
            AF_INET6 if len >= size_of::<SOCKADDR_IN6>() => {
                let row = ptr.cast::<SOCKADDR_IN6>().read_unaligned();
                Some(Ipv6Addr::from(row.sin6_addr.u.Byte).into())
            }
            _ => None,
        }
    }
}

/// # Safety
/// The supplied adapter and its nested pointers must belong to a live Windows
/// 11 IP Helper snapshot. No borrowed data escapes the function.
unsafe fn adapter(a: &IP_ADAPTER_ADDRESSES_LH) -> Result<Value, String> {
    let row = entry(a.Luid).ok();
    let mut guid = GUID::default();
    if let Some(r) = &row {
        guid = r.InterfaceGuid;
    } else {
        // SAFETY: fully initialized LUID, caller owns the output GUID.
        let rc = unsafe { ConvertInterfaceLuidToGuid(&a.Luid, &mut guid) };
        if rc != NO_ERROR {
            return Err(err("ConvertInterfaceLuidToGuid", rc));
        }
    }
    let mut ipv4 = Vec::new();
    let mut ipv6 = Vec::new();
    let mut dns = Vec::new();
    let mut gateway = Vec::new();
    // SAFETY: Windows fills and terminates these lists and wide strings in
    // the same allocation. The backing buffer is kept unchanged by adapters().
    let (name, description, dns_suffix, flags, index, dhcp_server) = unsafe {
        let mut p = a.FirstUnicastAddress;
        while let Some(node) = p.as_ref() {
            if let Some(ip) = address(&node.Address) {
                let prefix = node.OnLinkPrefixLength;
                let label = if prefix <= if ip.is_ipv4() { 32 } else { 128 } {
                    format!("{ip}/{prefix}")
                } else {
                    ip.to_string()
                };
                if ip.is_ipv4() {
                    ipv4.push(label)
                } else {
                    ipv6.push(label)
                }
            }
            p = node.Next;
        }
        let mut p = a.FirstDnsServerAddress;
        while let Some(node) = p.as_ref() {
            if let Some(ip) = address(&node.Address) {
                dns.push(ip.to_string())
            }
            p = node.Next;
        }
        let mut p = a.FirstGatewayAddress;
        while let Some(node) = p.as_ref() {
            if let Some(ip) = address(&node.Address) {
                gateway.push(ip.to_string())
            }
            p = node.Next;
        }
        (
            wide(a.FriendlyName),
            wide(a.Description),
            wide(a.DnsSuffix),
            a.Anonymous2.Flags,
            a.Anonymous1.Anonymous.IfIndex,
            address(&a.Dhcpv4Server).filter(|ip| !ip.is_unspecified()),
        )
    };
    let mac = a
        .PhysicalAddress
        .get(..a.PhysicalAddressLength as usize)
        .unwrap_or_default()
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":");
    let r = row.as_ref();
    let mut value = json!({
        "id":format_id(guid),"index":index,"name":name,"description":description,
        "up":a.OperStatus==IfOperStatusUp,"kind":kind(a.IfType),"mtu":a.Mtu,
        "mac":mac,"ipv4":ipv4,"ipv6":ipv6,"dns":dns,"gateway":gateway,
        "ipv4_enabled":flags&IP_ADAPTER_IPV4_ENABLED!=0,
        "ipv6_enabled":flags&IP_ADAPTER_IPV6_ENABLED!=0,
        "dhcp":flags&IP_ADAPTER_DHCP_ENABLED!=0,"dhcp_server":dhcp_server,
        "dns_suffix":dns_suffix,"metric":a.Ipv4Metric,"metric6":a.Ipv6Metric,
        "rx_speed":speed(a.ReceiveLinkSpeed),"tx_speed":speed(a.TransmitLinkSpeed),
        "rx_bytes":r.map(|e|e.InOctets),"tx_bytes":r.map(|e|e.OutOctets)
    });
    value["rx_packets"] = json!(r.and_then(|e| e.InUcastPkts.checked_add(e.InNUcastPkts)));
    value["tx_packets"] = json!(r.and_then(|e| e.OutUcastPkts.checked_add(e.OutNUcastPkts)));
    value["rx_errors"] = json!(r.map(|e| e.InErrors));
    value["tx_errors"] = json!(r.map(|e| e.OutErrors));
    value["rx_drops"] = json!(r.map(|e| e.InDiscards));
    value["tx_drops"] = json!(r.map(|e| e.OutDiscards));
    Ok(value)
}

/// IP-enabled interfaces in this compartment, excluding software loopback.
/// Windows can change the required snapshot length between API calls.
pub fn adapters() -> Result<Vec<Value>, String> {
    let flags = GAA_FLAG_INCLUDE_GATEWAYS | GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST;
    let mut size = 15 * 1024u32;
    for _ in 0..4 {
        if size == 0 || size > 64 * 1024 * 1024 {
            return Err("3: Adapter snapshot size unavailable".into());
        }
        // IP_ADAPTER_ADDRESSES_LH is 8-byte aligned on Windows x64.
        let mut buffer = vec![0u64; (size as usize).div_ceil(8)];
        let mut ptr = buffer.as_mut_ptr().cast::<IP_ADAPTER_ADDRESSES_LH>();
        // SAFETY: the entire aligned allocation remains live during the call
        // and traversal. Windows receives at most the allocated byte count.
        let rc = unsafe {
            GetAdaptersAddresses(
                u32::from(AF_UNSPEC),
                flags,
                std::ptr::null(),
                ptr,
                &mut size,
            )
        };
        match rc {
            ERROR_BUFFER_OVERFLOW => continue,
            ERROR_NO_DATA => return Ok(Vec::new()),
            NO_ERROR => {}
            _ => return Err(err("GetAdaptersAddresses", rc)),
        }
        let mut items = Vec::new();
        let mut failed = None;
        // SAFETY: on success the API supplies a null-terminated linked list
        // of adapter records. Follow pointers only while buffer is retained.
        unsafe {
            while let Some(a) = ptr.as_ref() {
                if a.IfType != IF_TYPE_SOFTWARE_LOOPBACK {
                    match adapter(a) {
                        Ok(item) => items.push(item),
                        Err(e) => failed = Some(e),
                    }
                }
                ptr = a.Next;
            }
        }
        if items.is_empty()
            && let Some(e) = failed
        {
            return Err(e);
        }
        items.sort_by_key(|row| {
            (
                row["up"] != true,
                row["gateway"].as_array().is_none_or(Vec::is_empty),
            )
        });
        return Ok(items);
    }
    Err(err("GetAdaptersAddresses", ERROR_BUFFER_OVERFLOW))
}

fn authentication(auth: Auth) -> Option<&'static str> {
    Some(match auth {
        Auth::None => "None",
        Auth::Open80211 => "Open",
        Auth::SharedKey80211 => "Shared key",
        Auth::Wpa => "WPA",
        Auth::WpaPsk => "WPA-PSK",
        Auth::WpaNone => "WPA-None",
        Auth::Rsna => "WPA2",
        Auth::RsnaPsk => "WPA2-PSK",
        Auth::Wpa3 => "WPA3 Enterprise 192",
        Auth::Wpa3Sae => "WPA3-SAE",
        Auth::Owe => "OWE",
        Auth::Wpa3Enterprise => "WPA3 Enterprise",
        _ => return None,
    })
}

fn encryption(cipher: Encryption) -> Option<&'static str> {
    Some(match cipher {
        Encryption::None => "None",
        Encryption::Wep => "WEP",
        Encryption::Wep40 => "WEP-40",
        Encryption::Wep104 => "WEP-104",
        Encryption::Tkip => "TKIP",
        Encryption::Ccmp => "CCMP",
        Encryption::WpaUseGroup => "WPA group",
        Encryption::RsnUseGroup => "RSN group",
        Encryption::Gcmp => "GCMP",
        Encryption::Gcmp256 => "GCMP-256",
        _ => return None,
    })
}

/// Current preferred Internet profile from Windows. This doesn't initiate a
/// connectivity test. Missing optional properties are emitted as JSON null.
pub fn profile() -> Result<Value, String> {
    let _apartment = super::Apartment::new()?;
    let profile = NetworkInformation::GetInternetConnectionProfile()
        .map_err(|e| super::error("GetInternetConnectionProfile", e))?;
    let guid = profile
        .NetworkAdapter()
        .and_then(|a| a.NetworkAdapterId())
        .map_err(|e| super::error("NetworkAdapterId", e))?;
    let level = match profile.GetNetworkConnectivityLevel() {
        Ok(Level::InternetAccess) => "internet",
        Ok(Level::ConstrainedInternetAccess) => "constrained",
        Ok(Level::LocalAccess) => "local",
        Ok(Level::None) => "none",
        _ => "unknown",
    };
    let cost = profile.GetConnectionCost().ok();
    let c = cost.as_ref();
    let kind = match c.and_then(|c| c.NetworkCostType().ok()) {
        Some(Cost::Fixed) => "fixed",
        Some(Cost::Variable) => "variable",
        Some(Cost::Unrestricted) => "unrestricted",
        _ => "unknown",
    };
    let signal = profile.GetSignalBars().and_then(|bars| bars.Value()).ok();
    let security = profile.NetworkSecuritySettings().ok();
    let s = security.as_ref();
    Ok(json!({
        "id":format!("{guid:?}").to_ascii_lowercase(),"level":level,"cost":kind,
        "signal":signal,"roaming":c.and_then(|c|c.Roaming().ok()),
        "over_limit":c.and_then(|c|c.OverDataLimit().ok()),
        "near_limit":c.and_then(|c|c.ApproachingDataLimit().ok()),
        "background_restricted":c.and_then(|c|c.BackgroundDataUsageRestricted().ok()),
        "authentication":s.and_then(|s|s.NetworkAuthenticationType().ok()).and_then(authentication),
        "encryption":s.and_then(|s|s.NetworkEncryptionType().ok()).and_then(encryption)
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stable_identifiers_reject_malformed_input() {
        let id = "c688c2e9-a187-4dab-a91d-94bc2e59cd2b";
        assert_eq!(format_id(parse_id(id).unwrap()), id);
        assert!(parse_id("c688c2e9-zzzz-4dab-a91d-94bc2e59cd2b").is_err());
        assert!(parse_id("c688c2e9-a187-4dab-a91d-94bc2e59cd2").is_err());
        assert!(parse_id("c688c2e9xa187-4dab-a91d-94bc2e59cd2b").is_err());
        assert_eq!(speed(u64::MAX), None);
        assert_eq!(speed(0), None);
    }
    #[test]
    fn reads_local_interfaces_without_logging_details() {
        let rows = adapters().unwrap();
        for row in &rows {
            let id = row["id"].as_str().unwrap();
            assert!(parse_id(id).is_ok());
            assert!(row["up"].is_boolean() && row["ipv4"].is_array() && row["ipv6"].is_array());
            if row["up"] == true && row["rx_bytes"].is_u64() {
                assert!(counters(id).is_ok());
            }
        }
        if let Ok(p) = profile() {
            assert!(parse_id(p["id"].as_str().unwrap()).is_ok());
            assert!(p["level"].is_string());
            assert!(p["signal"].as_u64().is_none_or(|n| n <= 5));
        }
    }
}
