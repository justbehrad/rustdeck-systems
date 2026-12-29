# Facts only. Reads, changes nothing.
$ErrorActionPreference='Continue'
$k='C:\Program Files (x86)\Windows Kits\10\Include'
$h=Get-ChildItem $k -Recurse -Filter 'windows.graphics.display.interop.h' -ErrorAction SilentlyContinue | Select-Object -Last 1
"header: $($h.FullName)"
if($h){ Select-String -Path $h.FullName -Pattern 'MIDL_INTERFACE|DECLSPEC_UUID|STDMETHODCALLTYPE GetFor|IInspectable|_In_|_COM_Outptr_|HWND|HMONITOR' | Select-Object -First 24 | ForEach-Object { $_.Line.Trim() } }
'--- locator'
$c=(Get-ItemProperty 'Registry::HKEY_CLASSES_ROOT\WbemScripting.SWbemLocator\CLSID').'(default)'; "clsid $c threading $((Get-ItemProperty "Registry::HKEY_CLASSES_ROOT\CLSID\$c\InprocServer32").ThreadingModel)"
$t=[Diagnostics.Stopwatch]::StartNew()
$l=New-Object -ComObject WbemScripting.SWbemLocator; $s=$l.ConnectServer('.','root\wmi'); "connect root\wmi $($t.ElapsedMilliseconds) ms"
foreach($q in 'SELECT * FROM WmiMonitorBrightness WHERE Active = TRUE','SELECT * FROM WmiMonitorBrightnessMethods WHERE Active = TRUE','SELECT * FROM WmiMonitorID','SELECT * FROM WmiMonitorBasicDisplayParams','SELECT * FROM WmiMonitorConnectionParams'){ $t.Restart(); try{ $r=$s.ExecQuery($q); "$q -> count $($r.Count) in $($t.ElapsedMilliseconds) ms"; foreach($o in $r){ "   $($o.InstanceName) $($o.VideoOutputTechnology)" } }catch{ "$q -> $($_.Exception.GetBaseException().Message.Trim()) 0x$('{0:X8}' -f $_.Exception.GetBaseException().HResult) in $($t.ElapsedMilliseconds) ms" } }
'--- class definition as Windows has it'
foreach($n in 'WmiMonitorBrightness','WmiMonitorBrightnessMethods'){ try{ $s.Get($n).GetObjectText_() }catch{ "$n $($_.Exception.GetBaseException().Message)" } }
'--- LCD device'
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text;
public static class N {
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] public static extern IntPtr CreateFileW(string n,uint a,uint s,IntPtr p,uint c,uint f,IntPtr t);
 [DllImport("kernel32",CharSet=CharSet.Unicode,SetLastError=true)] public static extern uint QueryDosDeviceW(string n,StringBuilder b,int c);
 [DllImport("kernel32")] public static extern bool CloseHandle(IntPtr h);
}
'@
$b=New-Object Text.StringBuilder 512; $n=[N]::QueryDosDeviceW('LCD',$b,512); "LCD -> $n '$b' error $([Runtime.InteropServices.Marshal]::GetLastWin32Error())"
Get-CimInstance Win32_VideoController | ForEach-Object { "adapter: $($_.Name) $($_.CurrentHorizontalResolution)x$($_.CurrentVerticalResolution)@$($_.CurrentRefreshRate)" }
Get-PnpDevice -Class Monitor -ErrorAction SilentlyContinue | ForEach-Object { "monitor: $($_.InstanceId) $($_.FriendlyName) $($_.Status)" }
