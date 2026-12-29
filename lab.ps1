$ErrorActionPreference='Continue'
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices; using System.Text; using System.Collections.Generic;
public static class S {
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr SendMessageTimeoutW(IntPtr h,uint m,IntPtr w,string l,uint f,uint t,out IntPtr r);
 [DllImport("user32.dll")] public static extern IntPtr SendMessageTimeoutW(IntPtr h,uint m,IntPtr w,IntPtr l,uint f,uint t,out IntPtr r);
 [DllImport("user32.dll",CharSet=CharSet.Unicode)] public static extern IntPtr FindWindowExW(IntPtr p,IntPtr a,string c,string t);
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool Get(uint a,uint u,out uint p,uint f);
 [DllImport("user32.dll",SetLastError=true,EntryPoint="SystemParametersInfoW")] public static extern bool Set(uint a,uint u,IntPtr p,uint f);
 [DllImport("shell32.dll")] public static extern void SHGetSetSettings(uint[] s,uint mask,bool set);
 [DllImport("shell32.dll",SetLastError=true)] public static extern bool ReadCabinetState(byte[] c,int n);
 [DllImport("shell32.dll",SetLastError=true)] public static extern bool WriteCabinetState(byte[] c);
 public static void Tell(string area){IntPtr r;SendMessageTimeoutW(new IntPtr(0xffff),0x1a,IntPtr.Zero,area,2,500,out r);}
 public static IntPtr List(){IntPtr p=FindWindowExW(IntPtr.Zero,IntPtr.Zero,"Progman",null),d=FindWindowExW(p,IntPtr.Zero,"SHELLDLL_DefView",null);
  IntPtr w=IntPtr.Zero;while(d==IntPtr.Zero&&(w=FindWindowExW(IntPtr.Zero,w,"WorkerW",null))!=IntPtr.Zero)d=FindWindowExW(w,IntPtr.Zero,"SHELLDLL_DefView",null);return FindWindowExW(d,IntPtr.Zero,"SysListView32",null);}
 public static string Spacing(){IntPtr r;SendMessageTimeoutW(List(),0x1033,IntPtr.Zero,IntPtr.Zero,2,1000,out r);long v=r.ToInt64();return (v&0xffff)+"x"+((v>>16)&0xffff);}
 public static string V(uint a){uint v=0;return Get(a,0,out v,0)?v.ToString():"E"+Marshal.GetLastWin32Error();}
}
[ComImport,Guid("B92B56A9-8B55-4E14-9A89-0199BBB6F93B"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] public interface IDesktopWallpaper {
 void SetWallpaper([MarshalAs(UnmanagedType.LPWStr)]string m,[MarshalAs(UnmanagedType.LPWStr)]string w); void GetWallpaper([MarshalAs(UnmanagedType.LPWStr)]string m,[MarshalAs(UnmanagedType.LPWStr)]out string w);
 void GetMonitorDevicePathAt(uint i,[MarshalAs(UnmanagedType.LPWStr)]out string m); void GetMonitorDevicePathCount(out uint c); void GetMonitorRECT([MarshalAs(UnmanagedType.LPWStr)]string m,IntPtr r);
 void SetBackgroundColor(uint c); void GetBackgroundColor(out uint c); void SetPosition(int p); void GetPosition(out int p); void SetSlideshow(IntPtr i); void GetSlideshow(out IntPtr i); void SetSlideshowOptions(int o,uint t); [PreserveSig]int GetSlideshowOptions(out int o,out uint t); void AdvanceSlideshow(string m,int d); [PreserveSig]int GetStatus(out int s); void Enable(bool e);}
public static class W { public static IDesktopWallpaper New(){return (IDesktopWallpaper)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("C2CF3110-460E-4fc1-B9D0-8A1C0C9CC4BD")));}
 public static int Pos(){int p;New().GetPosition(out p);return p;} public static void Pos(int p){New().SetPosition(p);} public static string Slides(){int o,s;uint t;int h=New().GetSlideshowOptions(out o,out t);int g=New().GetStatus(out s);return "hr="+h.ToString("x")+" options="+o+" tick="+t+" status hr="+g.ToString("x")+" "+s;} }
'@
Add-Type -AssemblyName UIAutomationClient,UIAutomationTypes
$cond=[System.Windows.Automation.Condition]::TrueCondition
function Bar { $r=[System.Windows.Automation.AutomationElement]::RootElement.FindFirst('Children',(New-Object System.Windows.Automation.PropertyCondition([System.Windows.Automation.AutomationElement]::ClassNameProperty,'Shell_TrayWnd')))
 if(!$r){'no taskbar';return}; ($r.FindAll('Descendants',$cond)|?{$_.Current.AutomationId}|%{"$($_.Current.AutomationId)@$([int]$_.Current.BoundingRectangle.Left)+$([int]$_.Current.BoundingRectangle.Width)"}) -join ' ' }
$adv='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
"start: $(Bar)"
foreach($x in @('TaskbarAl',0),@('TaskbarAl',1),@('ShowTaskViewButton',1),@('ShowTaskViewButton',0),@('TaskbarSd',0),@('TaskbarSd',1),@('TaskbarGlomLevel',2),@('TaskbarGlomLevel',0),@('TaskbarDa',0)){
 try{ Set-ItemProperty $adv $x[0] $x[1] -Type DWord -ErrorAction Stop; [S]::Tell('TraySettings'); Start-Sleep -Milliseconds 1500; "$($x[0])=$($x[1]): $(Bar)" }catch{ "$($x[0]) refused: $($_.Exception.Message)" } }
'--- screen saver'; "none: $([S]::V(0x10))"; Set-ItemProperty 'HKCU:\Control Panel\Desktop' 'SCRNSAVE.EXE' 'C:\Windows\system32\scrnsave.scr'; "chosen: $([S]::V(0x10))"; "on $([S]::Set(0x11,1,0,3)) $([S]::V(0x10)) reg $((Get-ItemProperty 'HKCU:\Control Panel\Desktop').ScreenSaveActive)"; "off $([S]::Set(0x11,0,0,3)) $([S]::V(0x10)) reg $((Get-ItemProperty 'HKCU:\Control Panel\Desktop').ScreenSaveActive)"; "on $([S]::Set(0x11,1,0,3)) $([S]::V(0x10))"; Remove-ItemProperty 'HKCU:\Control Panel\Desktop' 'SCRNSAVE.EXE'; "removed: $([S]::V(0x10))"
'--- icon spacing'; "list $([S]::Spacing())"; [void][S]::Set(13,110,0,3); [void][S]::Set(24,120,0,3); Start-Sleep 2; "after 110x120: $([S]::Spacing()) spi $([S]::V(13))x$([S]::V(24)) reg $((Get-ItemProperty 'HKCU:\Control Panel\Desktop\WindowMetrics').IconSpacing) $((Get-ItemProperty 'HKCU:\Control Panel\Desktop\WindowMetrics').IconVerticalSpacing)"; [void][S]::Set(13,75,0,3); [void][S]::Set(24,75,0,3); Start-Sleep 1; "back $([S]::Spacing())"
foreach($n in 33,76,77,99,101,133){ [void][S]::Set(13,$n,0,3); if([S]::V(13) -ne "$n"){"x $n read $([S]::V(13))"} }; [void][S]::Set(13,75,0,3)
'--- border'; [void][S]::Set(6,4,0,3); Start-Sleep 1; "4: $([S]::V(5)) reg $((Get-ItemProperty 'HKCU:\Control Panel\Desktop\WindowMetrics').BorderWidth)"; [void][S]::Set(6,1,0,3)
'--- explorer flags'; function SS($mask,$i,$bit,$on){$s=New-Object 'uint32[]' 9; if($on){$s[$i]=$bit}; [S]::SHGetSetSettings($s,$mask,$true); $g=New-Object 'uint32[]' 9; [S]::SHGetSetSettings($g,$mask,$false); "0x$($mask.ToString('x')) want $on got $((($g[$i] -band $bit) -ne 0)) words $($g[0].ToString('x')) $($g[7].ToString('x')) $($g[8].ToString('x'))"}
SS 0x80 0 0x20 $false; SS 0x80 0 0x20 $true; SS 0x40000 0 0x8000 $true; "ShowSuperHidden=$((Get-ItemProperty $adv).ShowSuperHidden)"; SS 0x40000 0 0x8000 $false; "ShowSuperHidden=$((Get-ItemProperty $adv).ShowSuperHidden)"
'--- cabinet'; $c=New-Object byte[] 12; [BitConverter]::GetBytes([uint16]12).CopyTo($c,0); try{"read $([S]::ReadCabinetState($c,12)) $($c -join ',')"; $c[4]=$c[4] -bxor 1; "write $([S]::WriteCabinetState($c))"; $k=New-Object byte[] 12; $k[0]=12; "read $([S]::ReadCabinetState($k,12)) $($k -join ',')"; $c[4]=$c[4] -bxor 1; [void][S]::WriteCabinetState($c); "FullPath=$((Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\CabinetState').FullPath)"}catch{"$($_.Exception.Message)"}
'--- wallpaper'; $p=[W]::Pos(); "position $p"; foreach($n in 0..5){ $w=[Diagnostics.Stopwatch]::StartNew(); [W]::Pos($n); $a=$w.ElapsedMilliseconds; $w.Restart(); $r=[W]::Pos(); "$n -> $r set $a ms get $($w.ElapsedMilliseconds) ms" }; [W]::Pos($p); "slides $([W]::Slides())"; Get-ItemProperty 'HKCU:\Control Panel\Desktop'|select WallpaperStyle,TileWallpaper,Wallpaper|Out-String
