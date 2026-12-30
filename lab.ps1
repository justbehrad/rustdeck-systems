# The runner's account never opened these pages. Store one valid choice each, as Windows Settings would.
$e='HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced'
foreach($n in 'TaskbarAl','ShowTaskViewButton','TaskbarBadges','TaskbarFlashing','TaskbarSn','TaskbarSd','MMTaskbarEnabled','Start_TrackDocs'){Set-ItemProperty $e $n 1 -Type DWord}
foreach($n in 'TaskbarGlomLevel','MMTaskbarGlomLevel','MMTaskbarMode'){Set-ItemProperty $e $n 0 -Type DWord}
foreach($x in @('Software\Microsoft\Windows\CurrentVersion\Start','ShowRecentList'),@('Software\Microsoft\Windows\CurrentVersion\Feeds\DSB','OpenOnHover'),@('Software\Microsoft\Shell\USB','NotifyOnUsbErrors'),@('Software\Microsoft\Shell\USB','NotifyOnWeakCharger')){if(!(Test-Path "HKCU:\$($x[0])")){New-Item "HKCU:\$($x[0])" -Force|Out-Null};Set-ItemProperty "HKCU:\$($x[0])" $x[1] 1 -Type DWord}
Add-Type -TypeDefinition @'
using System; using System.Runtime.InteropServices;
[ComImport,Guid("B92B56A9-8B55-4E14-9A89-0199BBB6F93B"),InterfaceType(ComInterfaceType.InterfaceIsIUnknown)] public interface IDW { void a();void b();void c();void d();void e();void f();void g();void h();void i(); void SetSlideshow(IntPtr items); void k(); void SetOptions(int o,uint t); void m(); void n(); [PreserveSig]int GetStatus(out int s); }
public static class X { [DllImport("shell32.dll",CharSet=CharSet.Unicode,PreserveSig=false)] static extern void SHCreateItemFromParsingName(string p,IntPtr b,[In] ref Guid i,out IntPtr o); [DllImport("shell32.dll",PreserveSig=false)] static extern void SHCreateShellItemArrayFromShellItem(IntPtr s,[In] ref Guid i,out IntPtr o);
 public static int Go(string folder){ Guid si=new Guid("43826d1e-e718-42ee-bc55-a1e261c37bfe"),sa=new Guid("b63ea76d-1f85-456f-a19c-48159efa858b"); IntPtr i,a; SHCreateItemFromParsingName(folder,IntPtr.Zero,ref si,out i); SHCreateShellItemArrayFromShellItem(i,ref sa,out a);
  IDW w=(IDW)Activator.CreateInstance(Type.GetTypeFromCLSID(new Guid("C2CF3110-460E-4fc1-B9D0-8A1C0C9CC4BD"))); w.SetSlideshow(a); w.SetOptions(0,1800000); int s; w.GetStatus(out s); return s; } }
'@
"slide show status $([X]::Go('C:\Windows\Web\Wallpaper\Windows'))"
# A fresh server account has no screen saver wait time and an unusual foreground lock. Give both a normal value first.
Add-Type -MemberDefinition '[DllImport("user32.dll",SetLastError=true)]public static extern bool SystemParametersInfoW(uint a,uint u,IntPtr p,uint f);' -Name U -Namespace N
"saver wait $([N.U]::SystemParametersInfoW(15,600,0,3)) lock $([N.U]::SystemParametersInfoW(0x2001,0,200000,3))"
$env:RUSTDECK_DISPOSABLE_ACCOUNT='yes'; $w=[Diagnostics.Stopwatch]::StartNew()
try{./tests/direct/console.ps1}catch{"STOPPED: $_ at $($_.InvocationInfo.ScriptLineNumber)"}
"took $($w.Elapsed.TotalSeconds.ToString('0')) s"
