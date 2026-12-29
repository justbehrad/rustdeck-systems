# Exploration on the disposable lab machine. Uses a test adapter with documentation addresses only.
$ErrorActionPreference='Continue'
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Collections.Generic;using System.Diagnostics;using System.Runtime.InteropServices;
public static class P {
 [DllImport("iphlpapi.dll")] static extern int GetInterfaceDnsSettings(Guid g,IntPtr s);
 [DllImport("iphlpapi.dll")] static extern int SetInterfaceDnsSettings(Guid g,IntPtr s);
 [DllImport("iphlpapi.dll")] static extern void FreeInterfaceDnsSettings(IntPtr s);
 [DllImport("iphlpapi.dll")] static extern int GetIfTable2(out IntPtr t);
 [DllImport("iphlpapi.dll")] static extern int GetIpForwardTable2(short f,out IntPtr t);
 [DllImport("iphlpapi.dll")] static extern void FreeMibTable(IntPtr t);
 [DllImport("iphlpapi.dll")] static extern int GetAdaptersAddresses(int f,int flags,IntPtr r,IntPtr b,ref int n);
 static string W(IntPtr p){return p==IntPtr.Zero?"null":"'"+Marshal.PtrToStringUni(p)+"'";}
 public static string Dns(string guid,int version,ulong flags){
  IntPtr s=Marshal.AllocHGlobal(256);for(int i=0;i<256;i++)Marshal.WriteByte(s,i,0);
  Marshal.WriteInt32(s,0,version);Marshal.WriteInt64(s,8,(long)flags);
  int rc=GetInterfaceDnsSettings(new Guid(guid),s);var o=new StringBuilder("v"+version+" in "+flags+" rc "+rc);
  if(rc==0){
   o.Append(" out flags 0x"+Marshal.ReadInt64(s,8).ToString("x")+" ns "+W(Marshal.ReadIntPtr(s,24))+" profile "+W(Marshal.ReadIntPtr(s,56))+" domain "+W(Marshal.ReadIntPtr(s,16))+" search "+W(Marshal.ReadIntPtr(s,32))
    +" reg "+Marshal.ReadInt32(s,40)+" regName "+Marshal.ReadInt32(s,44)+" llmnr "+Marshal.ReadInt32(s,48)+" query "+Marshal.ReadInt32(s,52));
   if(version==3){o.Append(" supp "+W(Marshal.ReadIntPtr(s,72)));foreach(int at in new[]{80,96}){int n=Marshal.ReadInt32(s,at);IntPtr a=Marshal.ReadIntPtr(s,at+8);o.Append((at==80?" servers ":" profileServers ")+n);
    for(int i=0;i<n&&i<8;i++){IntPtr e=IntPtr.Add(a,i*24);IntPtr d=Marshal.ReadIntPtr(e,16);o.Append(" [v"+Marshal.ReadInt32(e,0)+" i"+Marshal.ReadInt32(e,4)+" t"+Marshal.ReadInt32(e,8)+(d==IntPtr.Zero?" null":" f"+Marshal.ReadInt64(d,8)+" "+W(Marshal.ReadIntPtr(d,0)))+"]");}}}
   FreeInterfaceDnsSettings(s);
  }
  Marshal.FreeHGlobal(s);return o.ToString();
 }
 public static int Set(string guid,ulong flags,string ns,string profile,string template,ulong doh){
  IntPtr s=Marshal.AllocHGlobal(256);for(int i=0;i<256;i++)Marshal.WriteByte(s,i,0);
  Marshal.WriteInt32(s,0,3);Marshal.WriteInt64(s,8,(long)flags);
  if(ns!=null)Marshal.WriteIntPtr(s,24,Marshal.StringToHGlobalUni(ns));
  if(profile!=null)Marshal.WriteIntPtr(s,56,Marshal.StringToHGlobalUni(profile));
  if(doh!=0){IntPtr d=Marshal.AllocHGlobal(16);Marshal.WriteIntPtr(d,0,template==null?IntPtr.Zero:Marshal.StringToHGlobalUni(template));Marshal.WriteInt64(d,8,(long)doh);
   IntPtr e=Marshal.AllocHGlobal(24);for(int i=0;i<24;i++)Marshal.WriteByte(e,i,0);Marshal.WriteInt32(e,0,1);Marshal.WriteInt32(e,8,1);Marshal.WriteIntPtr(e,16,d);
   Marshal.WriteInt32(s,80,1);Marshal.WriteIntPtr(s,88,e);}
  return SetInterfaceDnsSettings(new Guid(guid),s);
 }
 public static string Row(string guid){
  IntPtr t;int rc=GetIfTable2(out t);if(rc!=0)return "GetIfTable2 "+rc;int n=Marshal.ReadInt32(t,0);var o="no row";
  for(int i=0;i<n;i++){IntPtr r=IntPtr.Add(t,8+i*1352);var b=new byte[16];Marshal.Copy(IntPtr.Add(r,12),b,0,16);if(new Guid(b)!=new Guid(guid))continue;
   o="type "+Marshal.ReadInt32(r,1128)+" tunnel "+Marshal.ReadInt32(r,1132)+" media "+Marshal.ReadInt32(r,1136)+" phys "+Marshal.ReadInt32(r,1140)+" flags 0x"+Marshal.ReadByte(r,1152).ToString("x2")+" oper "+Marshal.ReadInt32(r,1156)+" admin "+Marshal.ReadInt32(r,1160)+" mcs "+Marshal.ReadInt32(r,1164)+" conn "+Marshal.ReadInt32(r,1184)+" mtu "+Marshal.ReadInt32(r,1124)+" tx "+(ulong)Marshal.ReadInt64(r,1192);}
  FreeMibTable(t);return o;
 }
 public static string Time(string guid){
  var w=Stopwatch.StartNew();IntPtr t;int rows=0;GetIfTable2(out t);rows=Marshal.ReadInt32(t,0);FreeMibTable(t);double a=w.Elapsed.TotalMilliseconds;
  w.Restart();GetIpForwardTable2(0,out t);int routes=Marshal.ReadInt32(t,0);FreeMibTable(t);double b=w.Elapsed.TotalMilliseconds;
  w.Restart();Dns(guid,3,0);double c=w.Elapsed.TotalMilliseconds;w.Restart();Dns(guid,3,1);double d=w.Elapsed.TotalMilliseconds;
  int n=0;w.Restart();GetAdaptersAddresses(0,0x96,IntPtr.Zero,IntPtr.Zero,ref n);IntPtr m=Marshal.AllocHGlobal(n+4096);n+=4096;int rc=GetAdaptersAddresses(0,0x96,IntPtr.Zero,m,ref n);Marshal.FreeHGlobal(m);double e=w.Elapsed.TotalMilliseconds;
  return String.Format("GetIfTable2 {0:F2} ms ({1} rows), GetIpForwardTable2 {2:F2} ms ({3} routes), DNS v4 {4:F2} ms v6 {5:F2} ms, GetAdaptersAddresses {6:F2} ms rc {7}",a,rows,b,routes,c,d,e,rc);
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
"== adapters present"
Get-NetAdapter -IncludeHidden | Where-Object {$_.InterfaceType -ne 24} | Select-Object InterfaceDescription,Status,InterfaceType,HardwareInterface,ConnectorPresent,Virtual,AdminStatus,@{n='oper';e={$_.InterfaceOperationalStatus}},@{n='media';e={$_.MediaConnectState}} | Format-Table -AutoSize | Out-String -Width 210
$before=(Get-NetAdapter).InterfaceGuid
"loopback adapter: "+[Loop]::Add(); Start-Sleep 6
$a=Get-NetAdapter | Where-Object {$_.InterfaceDescription -like '*Loopback*' -and $before -notcontains $_.InterfaceGuid} | Select-Object -First 1
if(!$a){"no test adapter";exit}
$i=$a.ifIndex;$g=$a.InterfaceGuid
"enabled : "+[P]::Row($g)
foreach($n in (Get-NetAdapter | Where-Object {$_.ifIndex -ne $i})){ "other   : "+[P]::Row($n.InterfaceGuid)+"  status "+$n.Status+" virtual "+$n.Virtual }
function Show($w){"-- $w";"   "+[P]::Dns($g,1,0);"   "+[P]::Dns($g,1,1);"   "+[P]::Dns($g,3,0);"   "+[P]::Dns($g,3,1)}
New-NetIPAddress -InterfaceIndex $i -IPAddress 192.0.2.10 -PrefixLength 24 | Out-Null
New-NetIPAddress -InterfaceIndex $i -IPAddress 2001:db8:1::10 -PrefixLength 64 | Out-Null
Set-NetIPInterface -InterfaceIndex $i -InterfaceMetric 4000
Show 'automatic'
Set-DnsClientServerAddress -InterfaceIndex $i -ServerAddresses 192.0.2.53,192.0.2.54; Show 'IPv4 by hand'
Set-DnsClientServerAddress -InterfaceIndex $i -ServerAddresses 192.0.2.53,192.0.2.54,2001:db8:1::53,2001:db8:1::54; Show 'both by hand'
"set DoH template rc "+[P]::Set($g,0x1002,'192.0.2.53,192.0.2.54',$null,'https://doh.example/dns-query',6); Show 'DoH template with fallback for server 0'
Add-DnsClientDohServerAddress -ServerAddress 192.0.2.53 -DohTemplate https://doh.example/dns-query -AllowFallbackToUdp $false -AutoUpgrade $false | Out-Null
"set DoH auto rc "+[P]::Set($g,0x1002,'192.0.2.53,192.0.2.54',$null,$null,1); Show 'DoH automatic template for server 0'
"set profile rc "+[P]::Set($g,0x200,$null,'192.0.2.55',$null,0); Show 'profile server as well'
Set-DnsClient -InterfaceIndex $i -ConnectionSpecificSuffix lab.example -RegisterThisConnectionsAddress $false; Show 'suffix, no registration'
Set-DnsClientServerAddress -InterfaceIndex $i -ResetServerAddresses; Show 'after reset'
"clear profile rc "+[P]::Set($g,0x200,$null,'',$null,0); Show 'profile cleared'
"timing  : "+[P]::Time($g); "timing  : "+[P]::Time($g)
"-- not elevated"
$probe='Add-Type -TypeDefinition (Get-Content -Raw "'+$env:RUNNER_TEMP+'\p.cs"); "get "+[P]::Dns("'+$g+'",3,0).Substring(0,12)+" set rc "+[P]::Set("'+$g+'",2,"192.0.2.53",$null,$null,0) | Out-File "'+$env:RUNNER_TEMP+'\basic.txt"'
$src=(Get-Content -Raw $PSCommandPath); $src.Substring($src.IndexOf("using System;"),$src.IndexOf("`n'@")-$src.IndexOf("using System;")) | Out-File "$env:RUNNER_TEMP\p.cs"
$probe | Out-File "$env:RUNNER_TEMP\basic.ps1"
runas /trustlevel:0x20000 "powershell.exe -NoProfile -ExecutionPolicy Bypass -File $env:RUNNER_TEMP\basic.ps1" 2>&1 | Out-Null
for($n=0;$n -lt 30 -and !(Test-Path "$env:RUNNER_TEMP\basic.txt");$n++){Start-Sleep 1}; Start-Sleep 1
if(Test-Path "$env:RUNNER_TEMP\basic.txt"){Get-Content "$env:RUNNER_TEMP\basic.txt"}else{'no result'}
Disable-NetAdapter -InterfaceDescription $a.InterfaceDescription -Confirm:$false; Start-Sleep 3
"disabled: "+[P]::Row($g)+"  cmdlet "+(Get-NetAdapter -IncludeHidden | Where-Object InterfaceGuid -eq $g).Status
"dns when disabled "+[P]::Dns($g,3,0)
"listed as IP interface: "+[bool](Get-NetIPInterface -InterfaceIndex $i -ErrorAction SilentlyContinue)
pnputil /remove-device $a.PnPDeviceID | Select-Object -Last 2; Start-Sleep 3
"removed : "+[P]::Row($g)+"  cmdlet "+(Get-NetAdapter -IncludeHidden | Where-Object InterfaceGuid -eq $g).Status
"dns when removed "+[P]::Dns($g,3,0)
