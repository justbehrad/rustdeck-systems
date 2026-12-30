# Network & internet in v0.4.0

What Team B changed on the network pages, where every number comes from, and what a person still has to confirm. The eight tabs keep their order and their actions. Everything below is read-only unless a row says otherwise, runs as the signed-in user and stays in memory.

## What people can do now

| Task | Tab | Source | Limits |
|---|---|---|---|
| See which adapter Windows prefers, and why it is shown | Overview | [GetInternetConnectionProfile](https://learn.microsoft.com/uwp/api/windows.networking.connectivity.networkinformation.getinternetconnectionprofile) | "None" and "not reported" are different answers. |
| Tell the physical link speed from a measured one, see gateway, DNS, DHCP, packet size, metric, cost and roaming | Overview | [GetAdaptersAddresses](https://learn.microsoft.com/windows/win32/api/iphlpapi/nf-iphlpapi-getadaptersaddresses), [ConnectionCost](https://learn.microsoft.com/uwp/api/windows.networking.connectivity.connectioncost) | |
| Learn where an address comes from, whether it is a duplicate and how long it is valid | Adapters | [IP_ADAPTER_UNICAST_ADDRESS](https://learn.microsoft.com/windows/win32/api/iptypes/ns-iptypes-ip_adapter_unicast_address_lh) | 12 addresses are shown, the rest is counted. |
| See whether DNS is automatic, set by hand or encrypted, per adapter and IP version | Adapters | [GetInterfaceDnsSettings](https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-getinterfacednssettings) | The first 32 adapters. |
| Tell hardware, virtual, tunnel and VPN adapters apart, also when one is turned off | Adapters, Health | [MIB_IF_ROW2](https://learn.microsoft.com/windows/win32/api/netioapi/ns-netioapi-mib_if_row2) | "Hardware" is the statement of the driver. |
| Find out what is wrong and what to do next | Health | the readings above, [GetIpForwardTable2](https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-getipforwardtable2) | 25 local findings. Each one says what was seen, how sure that is and one safe step. It never claims that the internet works. |
| Give support a report without private details | Health | the same reading | Built from fixed words, counts and numbers. No text from Windows, a driver or a network is ever copied into it. |
| Compare now with an earlier state | Health | one reading kept in memory | Until it is forgotten or the app closes. |
| Watch traffic with averages, peaks and totals per direction, over 1 to 60 minutes, in bits or bytes | Traffic | the adapter's own counters, once a second | 3,600 samples. Only while the tab is visible. |
| Set a usage budget and see the time left | Traffic | the same | Warns at 50, 80 and 100 percent. It never blocks. |
| Copy a summary or a CSV after a preview | Traffic | the same | Holds no name, address or clock time. Cells that a spreadsheet could run are made plain text. |
| See which step of a connection is slow | Tests | see below | A person starts each test. |
| Plan a transfer: time, size or speed, both directions, overhead, monthly allowance | Calculator | decimal arithmetic | A 30-day month. |
| Split, summarize and compare networks, turn a range into prefixes, convert masks, find the reverse DNS zone | Subnet | arithmetic on 128-bit numbers | 64 lines, 64 listed subnets. IPv6 /0 is handled without listing addresses. |

## Connection tests

Nothing runs until a person has seen the destination, the protocol, the data and the time limit, and pressed the button. There is no automatic retry, no background test and no public IP lookup. The two destinations are those of v0.3.0.

| Test | Destination | Data | Time limit | Result |
|---|---|---|---|---|
| DNS lookup | name of `www.microsoft.com`, asked by Windows | under 1 kB | 10 s | time, number of IPv4 and IPv6 addresses |
| Secure connection | `HEAD https://www.microsoft.com/` | about 10 kB, never over 100 kB | 15 s | time for lookup, connection, proxy, TLS and first byte, TLS version, status |
| Connection latency | ten TCP connections to `www.microsoft.com:443` | about 6 kB | 15 s | answered, fastest, median, slowest, variation between neighbours |
| Download speed | 5,000,000 bytes from `speed.cloudflare.com` | 5 MB plus about 5% | 30 s | speed of the transfer alone, a note when it took under a second |

- With ten samples the 95th percentile is the slowest one, and the page says so.
- A timeout is never called proof of censorship, and one download is called a sample, not the speed of the line.
- Tests follow the proxy that Windows uses. Latency stops there without connecting, because a direct connection would go around the proxy.
- No credentials are sent. A proxy that asks for them ends the test with that message.
- Certificates are checked by Windows. The app never accepts one that Windows rejects.

## Checked

On a disposable Windows machine (Server 2025, build 26100) and, where noted, under Wine or Mono:

| Check | Command | Result |
|---|---|---|
| View with the compiler of the app | `tests/acceptance/capture.ps1` | passes |
| Meter, planner and connection tests | `tests/network/run.ps1` | passes, 128 checks in the connection tests |
| Every tab in English and Persian at 1280 and 360 px | `tests/network/pages.ps1` | nothing cut off, no timer or test left behind, no private text in the report |
| Adapter, route, metric and DNS readings against the network cmdlets of Windows | `cargo test -p deck-windows --locked -- --ignored --nocapture agrees_with_the_windows_cmdlets` | all agree, also without administrator rights and with test adapters in odd states |
| Rules for findings, report, comparison and address arithmetic | `cargo test --workspace --locked` | passes |

The servers in the connection tests listen on the loopback interface only: closed port, silence, slow answers, early close at each step, wrong, expired and unknown certificates, oversized headers, redirects, wrong lengths, silent and refusing proxies, and cancel at every step.

## A person should confirm

- Narrator reading a result that arrives while the focus is elsewhere, and the traffic announcements.
- A home connection, a real VPN, a company proxy and a hotel sign-in page.
- Sleep and resume while traffic is measured.
- The Persian wording.

## Not done, with the reason

| Wish | Reason |
|---|---|
| Change the DNS servers | [SetInterfaceDnsSettings](https://learn.microsoft.com/windows/win32/api/netioapi/nf-netioapi-setinterfacednssettings) needs administrator rights, which RustDeck never asks for. The page shows the settings and opens Windows. |
| Edit the proxy address and the bypass list | They are texts. Settings, profiles and history only hold switches, numbers and choices. The switches for a saved server and script are in `docs/controls-v04.md`. |
| Latency through a proxy | Many local proxies accept a connection before they have one themselves and would show a false 1 ms. |
| A chart of every packet or a scan of the network | Outside the purpose and the privacy rules of the app. |
