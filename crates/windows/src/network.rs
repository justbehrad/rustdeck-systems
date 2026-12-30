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
        NetworkManagement::{IpHelper::*, Ndis::*},
        Networking::WinSock::*,
    },
    core::GUID,
};

pub(crate) fn err(op: &str, code: u32) -> String {
    format!("3: {op} (0x{code:08X})")
}

fn format_id(id: GUID) -> String {
    let win = windows_core::GUID::from_values(id.data1, id.data2, id.data3, id.data4);
    format!("{win:?}").to_ascii_lowercase()
}

pub(crate) fn parse_id(id: &str) -> Result<GUID, String> {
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

/// What the interface is, from documented fields only. PPP covers the VPN profiles of Windows as
/// well as dial-up and PPPoE. "physical" is the driver's own statement, also inside a virtual machine.
fn class(ty: u32, tunnel: TUNNEL_TYPE, flags: Option<u8>) -> Option<&'static str> {
    // The first bit is HardwareInterface, the third one ConnectorPresent.
    const HARDWARE: u8 = 0b101;
    match ty {
        IF_TYPE_PPP => Some("ppp"),
        IF_TYPE_TUNNEL => Some("tunnel"),
        _ if tunnel != TUNNEL_TYPE_NONE => Some("tunnel"),
        IF_TYPE_PROP_VIRTUAL => Some("virtual"),
        _ => flags.map(|f| {
            if f & HARDWARE != 0 {
                "physical"
            } else {
                "virtual"
            }
        }),
    }
}

/// What carries the signal, where the driver says so. Bluetooth networks call themselves Ethernet.
fn medium(ty: NDIS_PHYSICAL_MEDIUM) -> Option<&'static str> {
    const WIRELESS: NDIS_PHYSICAL_MEDIUM = 1;
    const MOBILE: NDIS_PHYSICAL_MEDIUM = 8;
    const NATIVE_WIFI: NDIS_PHYSICAL_MEDIUM = 9;
    const BLUETOOTH: NDIS_PHYSICAL_MEDIUM = 10;
    match ty {
        WIRELESS | NATIVE_WIFI => Some("wireless"),
        MOBILE => Some("mobile"),
        BLUETOOTH => Some("bluetooth"),
        _ => None,
    }
}

fn admin_state(state: NET_IF_ADMIN_STATUS) -> Option<&'static str> {
    Some(match state {
        NET_IF_ADMIN_STATUS_UP => "up",
        NET_IF_ADMIN_STATUS_DOWN => "down",
        NET_IF_ADMIN_STATUS_TESTING => "testing",
        _ => return None,
    })
}

#[allow(non_upper_case_globals)] // Names from the Windows headers.
fn media_state(state: NET_IF_MEDIA_CONNECT_STATE) -> Option<&'static str> {
    Some(match state {
        MediaConnectStateConnected => "connected",
        MediaConnectStateDisconnected => "disconnected",
        _ => return None,
    })
}

#[allow(non_upper_case_globals)] // Names from the Windows headers.
fn oper_state(state: IF_OPER_STATUS) -> Option<&'static str> {
    Some(match state {
        IfOperStatusUp => "up",
        IfOperStatusDown => "down",
        IfOperStatusTesting => "testing",
        IfOperStatusDormant => "dormant",
        IfOperStatusNotPresent => "not_present",
        IfOperStatusLowerLayerDown => "lower_down",
        _ => return None,
    })
}

/// Where an address comes from. A router prefix with a random ending is a temporary address.
#[allow(non_upper_case_globals)] // Names from the Windows headers.
fn origin(ip: &IpAddr, prefix: NL_PREFIX_ORIGIN, suffix: NL_SUFFIX_ORIGIN) -> &'static str {
    let link_local = match ip {
        IpAddr::V4(v) => v.is_link_local(),
        IpAddr::V6(v) => v.is_unicast_link_local(),
    };
    match (prefix, suffix) {
        (IpPrefixOriginManual, _) => "manual",
        _ if link_local => "link_local",
        (IpPrefixOriginDhcp, _) | (_, IpSuffixOriginDhcp) => "dhcp",
        (IpPrefixOriginRouterAdvertisement, IpSuffixOriginRandom) => "temporary",
        (IpPrefixOriginRouterAdvertisement, _) => "router",
        (IpPrefixOriginWellKnown, _) => "well_known",
        _ => "other",
    }
}

#[allow(non_upper_case_globals)] // Names from the Windows headers.
fn dad_state(state: NL_DAD_STATE) -> Option<&'static str> {
    Some(match state {
        IpDadStateInvalid => "invalid",
        IpDadStateTentative => "tentative",
        IpDadStateDuplicate => "duplicate",
        IpDadStateDeprecated => "deprecated",
        IpDadStatePreferred => "preferred",
        _ => return None,
    })
}

/// Seconds, or "forever" for the documented value without an end.
fn lifetime(seconds: u32) -> Value {
    match seconds {
        u32::MAX => json!("forever"),
        n => json!(n),
    }
}

/// Networks and hosts this interface reaches directly. The list also names groups, the
/// broadcast address and the default route, which say nothing about neighbours.
fn on_link(ip: IpAddr, length: u32) -> Option<String> {
    let width = if ip.is_ipv4() { 32 } else { 128 };
    let useful = (1..=width).contains(&length)
        && !ip.is_multicast()
        && !ip.is_unspecified()
        && ip != IpAddr::V4(Ipv4Addr::BROADCAST);
    useful.then(|| format!("{ip}/{length}"))
}

/// Windows can report no configured interface metric, represented by zero in
/// the adapter structure and a missing value in the network cmdlets.
fn reported_metric(value: u32) -> Option<u32> {
    (value != 0).then_some(value)
}

/// The IP layer keeps one row for each family with its own metric and packet size.
fn ip_interface(luid: NET_LUID_LH, family: ADDRESS_FAMILY) -> Option<MIB_IPINTERFACE_ROW> {
    let mut row = MIB_IPINTERFACE_ROW::default();
    // SAFETY: one complete writable row. Windows fills it and keeps no pointer. Its BOOLEAN
    // members are documented as TRUE or FALSE, which matches bool.
    let rc = unsafe {
        InitializeIpInterfaceEntry(&mut row);
        row.Family = family;
        row.InterfaceLuid = luid;
        GetIpInterfaceEntry(&mut row)
    };
    (rc == NO_ERROR).then_some(row)
}

struct DefaultRoute {
    luid: u64,
    gateway: IpAddr,
    metric: u32,
}

/// A table Windows allocated. Released exactly once, also when reading it panics.
struct Table<T>(*mut T);
impl<T> Drop for Table<T> {
    fn drop(&mut self) {
        // SAFETY: the pointer came from a successful table call and is not used afterwards.
        unsafe { FreeMibTable(self.0.cast()) }
    }
}

/// Default routes of every interface. The metric is the route part only, the interface adds its own.
fn default_routes() -> Option<Vec<DefaultRoute>> {
    let mut table = std::ptr::null_mut();
    // SAFETY: Windows writes one pointer to a table it allocates, which Table frees.
    if unsafe { GetIpForwardTable2(AF_UNSPEC, &mut table) } != NO_ERROR || table.is_null() {
        return None;
    }
    let table = Table(table);
    // SAFETY: a successful call returns NumEntries initialized rows after the header. The
    // borrowed slice ends before the table is freed.
    let rows = unsafe {
        std::slice::from_raw_parts(
            (&raw const (*table.0).Table).cast::<MIB_IPFORWARD_ROW2>(),
            (*table.0).NumEntries as usize,
        )
    };
    let routes = rows
        .iter()
        .filter(|r| r.DestinationPrefix.PrefixLength == 0 && !r.Loopback)
        .filter_map(|r| {
            // SAFETY: the family names the initialized member. LUIDs are plain 64-bit numbers.
            let (gateway, luid) = unsafe {
                let gateway = match r.NextHop.si_family {
                    AF_INET => {
                        Ipv4Addr::from(r.NextHop.Ipv4.sin_addr.S_un.S_addr.to_ne_bytes()).into()
                    }
                    AF_INET6 => Ipv6Addr::from(r.NextHop.Ipv6.sin6_addr.u.Byte).into(),
                    _ => return None,
                };
                (gateway, r.InterfaceLuid.Value)
            };
            Some(DefaultRoute {
                luid,
                gateway,
                metric: r.Metric,
            })
        })
        .collect();
    Some(routes)
}

/// Hardware adapters that are turned off in Windows. They have no IP interface, so the address
/// list leaves them out. Removed devices and internal ones report no connector or no presence.
fn disabled() -> Vec<Value> {
    let mut table = std::ptr::null_mut();
    // SAFETY: Windows writes one pointer to a table it allocates, which Table frees.
    if unsafe { GetIfTable2(&mut table) } != NO_ERROR || table.is_null() {
        return Vec::new();
    }
    let table = Table(table);
    // SAFETY: a successful call returns NumEntries initialized rows after the header. The
    // borrowed slice ends before the table is freed.
    let rows = unsafe {
        std::slice::from_raw_parts(
            (&raw const (*table.0).Table).cast::<MIB_IF_ROW2>(),
            (*table.0).NumEntries as usize,
        )
    };
    let text = |s: &[u16]| {
        let end = s.iter().position(|c| *c == 0).unwrap_or(s.len());
        String::from_utf16_lossy(&s[..end])
    };
    rows.iter()
        .filter(|r| {
            r.AdminStatus == NET_IF_ADMIN_STATUS_DOWN
                && r.OperStatus != IfOperStatusNotPresent
                && class(
                    r.Type,
                    r.TunnelType,
                    Some(r.InterfaceAndOperStatusFlags._bitfield),
                ) == Some("physical")
        })
        .map(|r| {
            json!({
                "id":format_id(r.InterfaceGuid),"index":r.InterfaceIndex,"name":text(&r.Alias),
                "description":text(&r.Description),"kind":kind(r.Type),"class":"physical",
                "up":false,"admin":"down","oper":oper_state(r.OperStatus),
                "media":media_state(r.MediaConnectState),"medium":medium(r.PhysicalMediumType),
                "mac":mac(&r.PhysicalAddress, r.PhysicalAddressLength),
                "ipv4":[],"ipv6":[],"dns":[],"gateway":[],"addresses":[],"prefixes":[],
                "routes":[],"suffixes":[]
            })
        })
        .collect()
}

fn mac(bytes: &[u8], length: u32) -> String {
    bytes
        .get(..length as usize)
        .unwrap_or_default()
        .iter()
        .map(|b| format!("{b:02X}"))
        .collect::<Vec<_>>()
        .join(":")
}

/// # Safety
/// Pointer must be null or a valid NUL-terminated UTF-16 string that stays
/// alive during the call. Only copies, never takes ownership.
pub(crate) unsafe fn wide(ptr: *const u16) -> String {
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
unsafe fn adapter(
    a: &IP_ADAPTER_ADDRESSES_LH,
    routes: Option<&[DefaultRoute]>,
) -> Result<Value, String> {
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
    let mut addresses = Vec::new();
    let mut prefixes = Vec::new();
    let mut suffixes = Vec::new();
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
                addresses.push(json!({
                    "address":label,"family":if ip.is_ipv4() {4} else {6},
                    "origin":origin(&ip, node.PrefixOrigin, node.SuffixOrigin),
                    "state":dad_state(node.DadState),
                    "valid":lifetime(node.ValidLifetime),"preferred":lifetime(node.PreferredLifetime)
                }));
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
        let mut p = a.FirstPrefix;
        while let Some(node) = p.as_ref() {
            if let Some(ip) = address(&node.Address)
                && let Some(prefix) = on_link(ip, node.PrefixLength)
                && !prefixes.contains(&prefix)
            {
                prefixes.push(prefix)
            }
            p = node.Next;
        }
        let mut p = a.FirstDnsSuffix;
        while let Some(node) = p.as_ref() {
            let suffix = wide(node.String.as_ptr());
            if !suffix.is_empty() && !suffixes.contains(&suffix) {
                suffixes.push(suffix)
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
    if !dns_suffix.is_empty() && !suffixes.contains(&dns_suffix) {
        suffixes.insert(0, dns_suffix.clone())
    }
    // SAFETY: a LUID is a plain 64-bit number in every representation.
    let luid = unsafe { a.Luid.Value };
    let routes = routes.map(|list| {
        list.iter()
            .filter(|route| route.luid == luid)
            .map(|route| {
                let v4 = route.gateway.is_ipv4();
                let own = if v4 { a.Ipv4Metric } else { a.Ipv6Metric };
                json!({
                    "family":if v4 {4} else {6},"gateway":route.gateway,
                    "metric":u64::from(route.metric) + u64::from(own)
                })
            })
            .collect::<Vec<_>>()
    });
    let r = row.as_ref();
    let (v4, v6) = (
        ip_interface(a.Luid, AF_INET),
        ip_interface(a.Luid, AF_INET6),
    );
    let mut value = json!({
        "id":format_id(guid),"index":index,"name":name,"description":description,
        "up":a.OperStatus==IfOperStatusUp,"kind":kind(a.IfType),"mtu":a.Mtu,
        "mac":mac(&a.PhysicalAddress, a.PhysicalAddressLength),"ipv4":ipv4,"ipv6":ipv6,"dns":dns,"gateway":gateway,
        "ipv4_enabled":flags&IP_ADAPTER_IPV4_ENABLED!=0,
        "ipv6_enabled":flags&IP_ADAPTER_IPV6_ENABLED!=0,
        "dhcp":flags&IP_ADAPTER_DHCP_ENABLED!=0,"dhcp_server":dhcp_server,
        "dns_suffix":dns_suffix,"metric":reported_metric(a.Ipv4Metric),"metric6":reported_metric(a.Ipv6Metric),
        "rx_speed":speed(a.ReceiveLinkSpeed),"tx_speed":speed(a.TransmitLinkSpeed),
        "rx_bytes":r.map(|e|e.InOctets),"tx_bytes":r.map(|e|e.OutOctets)
    });
    value["class"] = json!(class(
        a.IfType,
        a.TunnelType,
        r.map(|e| e.InterfaceAndOperStatusFlags._bitfield)
    ));
    value["medium"] = json!(r.and_then(|e| medium(e.PhysicalMediumType)));
    value["admin"] = json!(r.and_then(|e| admin_state(e.AdminStatus)));
    value["media"] = json!(r.and_then(|e| media_state(e.MediaConnectState)));
    value["oper"] = json!(oper_state(a.OperStatus));
    value["addresses"] = json!(addresses);
    value["prefixes"] = json!(prefixes);
    value["suffixes"] = json!(suffixes);
    value["routes"] = json!(routes);
    value["auto_metric"] = json!(v4.as_ref().map(|i| i.UseAutomaticMetric));
    value["auto_metric6"] = json!(v6.as_ref().map(|i| i.UseAutomaticMetric));
    value["mtu4"] = json!(v4.as_ref().map(|i| i.NlMtu));
    value["mtu6"] = json!(v6.as_ref().map(|i| i.NlMtu));
    value["rx_packets"] = json!(r.and_then(|e| e.InUcastPkts.checked_add(e.InNUcastPkts)));
    value["tx_packets"] = json!(r.and_then(|e| e.OutUcastPkts.checked_add(e.OutNUcastPkts)));
    value["rx_errors"] = json!(r.map(|e| e.InErrors));
    value["tx_errors"] = json!(r.map(|e| e.OutErrors));
    value["rx_drops"] = json!(r.map(|e| e.InDiscards));
    value["tx_drops"] = json!(r.map(|e| e.OutDiscards));
    Ok(value)
}

/// IP-enabled interfaces in this compartment, excluding software loopback, then hardware adapters
/// that are turned off. Windows can change the required snapshot length between API calls.
pub fn adapters() -> Result<Vec<Value>, String> {
    let flags = GAA_FLAG_INCLUDE_GATEWAYS
        | GAA_FLAG_INCLUDE_PREFIX
        | GAA_FLAG_SKIP_ANYCAST
        | GAA_FLAG_SKIP_MULTICAST;
    let routes = default_routes();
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
            ERROR_NO_DATA => return Ok(disabled()),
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
                    match adapter(a, routes.as_deref()) {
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
        let known: Vec<_> = items.iter().map(|row| row["id"].clone()).collect();
        items.extend(
            disabled()
                .into_iter()
                .filter(|row| !known.contains(&row["id"])),
        );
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
/// connectivity test. Missing optional properties are emitted as JSON null. The
/// whole value is null when Windows answers that no connection is preferred.
pub fn profile() -> Result<Value, String> {
    let _apartment = super::Apartment::new()?;
    let profile = match NetworkInformation::GetInternetConnectionProfile() {
        // A missing profile is a successful call that returns no object.
        Err(e) if e.code().is_ok() => return Ok(Value::Null),
        other => other.map_err(|e| super::error("GetInternetConnectionProfile", e))?,
    };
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
    fn absent_interface_metric_is_not_a_zero_cost_route() {
        assert_eq!(json!(reported_metric(0)), Value::Null);
        assert_eq!(reported_metric(1), Some(1));
        assert_eq!(reported_metric(65535), Some(65535));
    }
    #[test]
    fn connection_kinds_come_from_documented_fields() {
        // Flags of a network card, of a Hyper-V host adapter and of one that is not reported.
        assert_eq!(class(6, 0, Some(5)), Some("physical"));
        assert_eq!(class(6, 0, Some(0)), Some("virtual"));
        assert_eq!(class(6, 0, None), None);
        assert_eq!(class(IF_TYPE_PPP, 0, Some(5)), Some("ppp"));
        assert_eq!(class(IF_TYPE_TUNNEL, 0, None), Some("tunnel"));
        assert_eq!(class(6, TUNNEL_TYPE_TEREDO, Some(5)), Some("tunnel"));
        assert_eq!(class(IF_TYPE_PROP_VIRTUAL, 0, Some(5)), Some("virtual"));
        assert_eq!(medium(10), Some("bluetooth"));
        assert_eq!(medium(0), None);
        assert_eq!(admin_state(NET_IF_ADMIN_STATUS_DOWN), Some("down"));
        assert_eq!(media_state(MediaConnectStateUnknown), None);
        assert_eq!(oper_state(IfOperStatusUnknown), None);
    }
    #[test]
    fn address_origin_and_lifetime_keep_their_meaning() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        let global = ip("2001:db8::7");
        for (address, prefix, suffix, expected) in [
            (&global, 4, 5, "temporary"),
            (&global, 4, 4, "router"),
            (&global, 4, 3, "dhcp"),
            (&global, 0, 0, "other"),
            (&ip("192.0.2.7"), 3, 3, "dhcp"),
            (&ip("192.0.2.7"), 1, 1, "manual"),
            (&ip("169.254.7.7"), 2, 5, "link_local"),
            (&ip("fe80::7"), 2, 4, "link_local"),
            (&ip("fe80::7"), 1, 1, "manual"),
        ] {
            assert_eq!(origin(address, prefix, suffix), expected);
        }
        assert_eq!(dad_state(2), Some("duplicate"));
        assert_eq!(dad_state(9), None);
        assert_eq!(lifetime(u32::MAX), "forever");
        assert_eq!(lifetime(0), 0);
    }
    #[test]
    fn prefixes_leave_out_groups_broadcast_and_the_default_route() {
        let ip = |s: &str| s.parse::<IpAddr>().unwrap();
        assert_eq!(on_link(ip("192.0.2.0"), 24).unwrap(), "192.0.2.0/24");
        assert_eq!(on_link(ip("2001:db8::"), 64).unwrap(), "2001:db8::/64");
        for (address, length) in [
            ("0.0.0.0", 0),
            ("224.0.0.0", 4),
            ("ff00::", 8),
            ("255.255.255.255", 32),
            ("192.0.2.0", 33),
        ] {
            assert_eq!(on_link(ip(address), length), None);
        }
    }
    /// Prints only how many values agree with the cmdlets of Windows, never a value itself.
    /// Run it with --ignored --nocapture on any Windows 11 computer. It changes nothing.
    #[test]
    #[ignore = "starts PowerShell and compares with its network cmdlets"]
    fn agrees_with_the_windows_cmdlets() {
        const SCRIPT: &str = r#"$i=@(Get-NetIPAddress|select ifIndex,IPAddress,PrefixLength,@{n='p';e={[int]$_.PrefixOrigin}},@{n='s';e={[int]$_.SuffixOrigin}},@{n='d';e={[int]$_.AddressState}})
$r=@(Get-NetRoute|?{$_.DestinationPrefix -in '0.0.0.0/0','::/0'}|select ifIndex,NextHop,RouteMetric,InterfaceMetric)
$f=@(Get-NetIPInterface|select ifIndex,@{n='f';e={[int]$_.AddressFamily}},InterfaceMetric,@{n='a';e={"$($_.AutomaticMetric)" -eq 'Enabled'}},NlMtu)
$d=@(Get-DnsClientServerAddress|select InterfaceIndex,@{n='f';e={[int]$_.AddressFamily}},@{n='l';e={"$($_.ServerAddresses)"}})
@{i=$i;r=$r;f=$f;d=$d}|ConvertTo-Json -Depth 4 -Compress"#;
        let output = std::process::Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", SCRIPT])
            .output()
            .unwrap();
        let theirs: Value = serde_json::from_slice(&output.stdout).unwrap();
        let of = |key: &str, field: &str, index: &Value| {
            theirs[key]
                .as_array()
                .into_iter()
                .flatten()
                .filter(|row| row[field] == *index)
                .cloned()
                .collect::<Vec<_>>()
        };
        let ip = |v: &Value| {
            let text = v.as_str().unwrap_or_default().split('%').next();
            text.and_then(|t| t.parse::<IpAddr>().ok())
        };
        let mut counts = std::collections::BTreeMap::<&str, (u32, u32)>::new();
        let mut note = |what, same: bool| {
            let entry = counts.entry(what).or_default();
            if same { entry.0 += 1 } else { entry.1 += 1 }
        };
        for a in adapters().unwrap() {
            let index = &a["index"];
            if a["admin"] == "down" {
                note(
                    "disabled without IP interface",
                    of("f", "ifIndex", index).is_empty(),
                );
                continue;
            }
            let mut mine: Vec<_> = a["addresses"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| format!("{} {} {}", x["address"], x["origin"], x["state"]))
                .collect();
            let mut other: Vec<_> = of("i", "ifIndex", index)
                .iter()
                .map(|x| {
                    let (address, n) = (ip(&x["IPAddress"]).unwrap(), |k: &str| {
                        x[k].as_i64().unwrap() as i32
                    });
                    format!(
                        "{} {} {}",
                        json!(format!("{address}/{}", n("PrefixLength"))),
                        json!(origin(&address, n("p"), n("s"))),
                        json!(dad_state(n("d")))
                    )
                })
                .collect();
            mine.sort();
            other.sort();
            note("addresses, origin and state", mine == other);
            let mut mine: Vec<_> = a["routes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|r| (ip(&r["gateway"]), r["metric"].as_u64()))
                .collect();
            let mut other: Vec<_> = of("r", "ifIndex", index)
                .iter()
                .map(|r| {
                    (
                        ip(&r["NextHop"]),
                        r["RouteMetric"]
                            .as_u64()
                            .zip(r["InterfaceMetric"].as_u64())
                            .map(|(a, b)| a + b),
                    )
                })
                .collect();
            mine.sort();
            other.sort();
            note("default routes and metric", mine == other);
            let dns = crate::dns::read(a["id"].as_str().unwrap());
            for (family, metric, auto, mtu, half) in [
                (2, "metric", "auto_metric", "mtu4", "ipv4"),
                (23, "metric6", "auto_metric6", "mtu6", "ipv6"),
            ] {
                for row in of("f", "ifIndex", index)
                    .iter()
                    .filter(|r| r["f"] == family)
                {
                    note("interface metric", a[metric] == row["InterfaceMetric"]);
                    note("automatic metric", a[auto] == row["a"]);
                    note("MTU", a[mtu] == row["NlMtu"]);
                }
                for row in of("d", "InterfaceIndex", index)
                    .iter()
                    .filter(|r| r["f"] == family)
                {
                    let theirs: Vec<_> = row["l"]
                        .as_str()
                        .unwrap()
                        .split_whitespace()
                        .filter_map(|s| ip(&json!(s)))
                        .collect();
                    let mine: Vec<_> = a["dns"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(ip)
                        .filter(|ip| ip.is_ipv4() == (family == 2))
                        .collect();
                    note("DNS servers in order", mine == theirs);
                    let settings = dns.as_ref().map_or(&Value::Null, |d| &d[half]);
                    if settings["source"] == "manual" {
                        let own: Vec<_> = settings["servers"]
                            .as_array()
                            .unwrap()
                            .iter()
                            .filter_map(ip)
                            .collect();
                        note("DNS servers set by hand", own == theirs);
                    }
                    note("DNS source readable", settings["source"].is_string());
                }
            }
        }
        let mut times: Vec<_> = (0..5)
            .map(|_| {
                let start = std::time::Instant::now();
                for a in adapters().unwrap() {
                    let _ = crate::dns::read(a["id"].as_str().unwrap());
                }
                start.elapsed()
            })
            .collect();
        times.sort();
        println!("agreement: snapshot with DNS settings takes {:?}", times[2]);
        for (what, (same, different)) in &counts {
            println!("agreement: {what}: {same} agree, {different} differ");
        }
        assert!(counts.values().all(|(_, different)| *different == 0));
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
        if let Ok(p) = profile()
            && !p.is_null()
        {
            assert!(parse_id(p["id"].as_str().unwrap()).is_ok());
            assert!(p["level"].is_string());
            assert!(p["signal"].as_u64().is_none_or(|n| n <= 5));
        }
    }
}
