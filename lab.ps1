# Which source tells the truth about DHCP and IPv6. Disposable lab machine, prints flags only.
$global:ErrorActionPreference='Continue';$ErrorActionPreference='Continue'
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class Q {
 [DllImport("iphlpapi.dll")] static extern int GetAdaptersAddresses(int f,int flags,IntPtr r,IntPtr b,ref int n);
 [DllImport("iphlpapi.dll")] static extern int GetAdaptersInfo(IntPtr b,ref int n);
 public static string Flags(int index){
  int n=65536;IntPtr m=Marshal.AllocHGlobal(n);var o="no entry";
  if(GetAdaptersAddresses(0,0x86,IntPtr.Zero,m,ref n)==0)for(IntPtr p=m;p!=IntPtr.Zero;p=Marshal.ReadIntPtr(p,8))if(Marshal.ReadInt32(p,4)==index||Marshal.ReadInt32(p,108)==index){int f=Marshal.ReadInt32(p,92);o="flags 0x"+f.ToString("x")+" dhcp "+((f&4)!=0)+" v4 "+((f&0x80)!=0)+" v6 "+((f&0x100)!=0);}
  Marshal.FreeHGlobal(m);n=65536;m=Marshal.AllocHGlobal(n);
  if(GetAdaptersInfo(m,ref n)==0)for(IntPtr p=m;p!=IntPtr.Zero;p=Marshal.ReadIntPtr(p,0))if(Marshal.ReadInt32(p,416)==index)o+=", GetAdaptersInfo DhcpEnabled "+Marshal.ReadInt32(p,424);
  Marshal.FreeHGlobal(m);return o;
 }
}
public static class Loop {
 [StructLayout(LayoutKind.Sequential)] struct DD{public int cb;public Guid cls;public int inst;public IntPtr r;}
 [DllImport("setupapi.dll",SetLastError=true)] static extern IntPtr SetupDiCreateDeviceInfoList(ref Guid c,IntPtr h);
 [DllImport("setupapi.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern bool SetupDiCreateDeviceInfoW(IntPtr s,string n,ref Guid c,string d,IntPtr h,int f,ref DD x);
 [DllImport("setupapi.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern bool SetupDiSetDeviceRegistryPropertyW(IntPtr s,ref DD x,int p,byte[] b,int n);
 [DllImport("setupapi.dll",SetLastError=true)] static extern bool SetupDiCallClassInstaller(int f,IntPtr s,ref DD x);
 [DllImport("newdev.dll",SetLastError=true,CharSet=CharSet.Unicode)] static extern bool UpdateDriverForPlugAndPlayDevicesW(IntPtr h,string id,string inf,int f,out bool r);
 public static string Add(){
  var c=new Guid("4d36e972-e325-11ce-bfc1-08002be10318");IntPtr s=SetupDiCreateDeviceInfoList(ref c,IntPtr.Zero);var x=new DD();x.cb=Marshal.SizeOf(typeof(DD));
  if(!SetupDiCreateDeviceInfoW(s,"NET",ref c,null,IntPtr.Zero,1,ref x))return "create "+Marshal.GetLastWin32Error();
  var id=Encoding.Unicode.GetBytes("*MSLOOP\0\0");if(!SetupDiSetDeviceRegistryPropertyW(s,ref x,1,id,id.Length))return "property "+Marshal.GetLastWin32Error();
  if(!SetupDiCallClassInstaller(0x19,s,ref x))return "register "+Marshal.GetLastWin32Error();
  bool r;return UpdateDriverForPlugAndPlayDevicesW(IntPtr.Zero,"*MSLOOP",Environment.GetFolderPath(Environment.SpecialFolder.Windows)+"\\INF\\netloop.inf",1,out r)?"added":"driver "+Marshal.GetLastWin32Error();
 }
}
'@
function Show($what,$name){
 $a=Get-NetAdapter $name;$k="HKLM:\SYSTEM\CurrentControlSet\Services\Tcpip\Parameters\Interfaces\$($a.InterfaceGuid)"
 $ip=(Get-NetIPAddress -InterfaceIndex $a.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue|ForEach-Object{"$($_.PrefixOrigin)/$($_.SuffixOrigin)/$($_.AddressState)"}) -join ' '
 "$what : $([Q]::Flags($a.ifIndex)), cmdlet $((Get-NetIPInterface -InterfaceIndex $a.ifIndex -AddressFamily IPv4 -ErrorAction SilentlyContinue).Dhcp), registry $((Get-ItemProperty $k -ErrorAction SilentlyContinue).EnableDHCP), netsh $("$(netsh interface ipv4 show addresses $a.ifIndex|Select-String 'DHCP enabled')" -replace '.*:\s*',''), wmi $((Get-CimInstance Win32_NetworkAdapterConfiguration -Filter "InterfaceIndex=$($a.ifIndex)").DHCPEnabled), addresses [$ip]"
}
Get-NetAdapter|ForEach-Object{$i=0}{$i++;Show "delivered $i $($_.Virtual)" $_.Name}
$b=(Get-NetAdapter).InterfaceGuid;[void][Loop]::Add();for($n=0;$n -lt 20;$n++){Start-Sleep 1;$a=Get-NetAdapter|Where-Object{$b -notcontains $_.InterfaceGuid}|Select-Object -First 1;if($a){break}};Rename-NetAdapter -Name $a.Name -NewName lab-one
Show 'new, at once' lab-one
Start-Sleep 12;Show 'new, 12 s later' lab-one
New-NetIPAddress -InterfaceAlias lab-one -IPAddress 2001:db8:1::10 -PrefixLength 64|Out-Null;Start-Sleep 2;Show 'after static IPv6' lab-one
Set-NetIPInterface -InterfaceAlias lab-one -AddressFamily IPv4 -Dhcp Enabled;Start-Sleep 12;Show 'DHCP turned on again' lab-one
Set-NetIPInterface -InterfaceAlias lab-one -AddressFamily IPv4 -Dhcp Disabled;Start-Sleep 5;Show 'DHCP turned off' lab-one
New-NetIPAddress -InterfaceAlias lab-one -IPAddress 192.0.2.10 -PrefixLength 24|Out-Null;Start-Sleep 3;Show 'static IPv4' lab-one
Disable-NetAdapterBinding -Name lab-one -ComponentID ms_tcpip6;Start-Sleep 3;Show 'IPv6 unbound' lab-one
Disable-NetAdapterBinding -Name lab-one -ComponentID ms_tcpip;Start-Sleep 3;"both unbound : "+[Q]::Flags((Get-NetAdapter lab-one).ifIndex)
