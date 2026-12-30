# Runs on the disposable lab machine only. Test adapters carry documentation addresses.
$ErrorActionPreference='Continue'
Add-Type -TypeDefinition @'
using System;using System.Text;using System.Runtime.InteropServices;
public static class P {
 [DllImport("iphlpapi.dll")] static extern int SetInterfaceDnsSettings(Guid g,IntPtr s);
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
$hook=@'
using System;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using System.Collections.Generic;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 void Shot(string name){
  root.UpdateLayout();
  var el=(FrameworkElement)mainScroll.Content;int w=(int)Math.Ceiling(el.ActualWidth),h=(int)Math.Ceiling(el.ActualHeight);
  var visual=new DrawingVisual();
  using(var dc=visual.RenderOpen()){
   dc.DrawRectangle(new SolidColorBrush(S(prefs,"theme")=="light"?Colors.White:Color.FromRgb(32,30,29)),null,new Rect(0,0,w,h));
   if(fa)dc.PushTransform(new ScaleTransform(-1,1,w/2.0,0));
   dc.DrawRectangle(new VisualBrush(el){Stretch=Stretch.None,AlignmentX=AlignmentX.Left,AlignmentY=AlignmentY.Top},null,new Rect(0,0,w,h));
   if(fa)dc.Pop();
  }
  var target=new RenderTargetBitmap(w,h,96,96,PixelFormats.Pbgra32);target.Render(visual);
  var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(target));
  using(var output=File.Create(name+".png"))png.Save(output);
 }
 void Pick(string prefix){
  foreach(D g in A(data,"groups"))foreach(D r in A(g,"rows"))foreach(object o in A(r,"buttons")){
   var b=o as D;if(b==null||S(b,"a")!="net:adapter")continue;
   var options=A(b,"options");for(int i=0;i<options.Length;i++)if(options[i].ToString().StartsWith(prefix)){Send("net:adapter",i.ToString());return;}
  }
  throw new Exception("No adapter "+prefix+" in the list");
 }
 D RowOf(string id){return A(data,"groups").Cast<D>().SelectMany(g=>A(g,"rows")).Cast<D>().FirstOrDefault(r=>S(r,"id")==id);}
 void Need(string id){if(RowOf(id)==null||!anchors.ContainsKey(id))throw new Exception("Missing row "+id);}
 static void Shell(string command){
  var p=System.Diagnostics.Process.Start(new System.Diagnostics.ProcessStartInfo("powershell","-NoProfile -Command "+command){UseShellExecute=false,CreateNoWindow=true});p.WaitForExit(30000);
 }
 void Smoke(){
  var tests=new Queue<Action>();ShowActivated=false;ShowInTaskbar=false;Width=1280;Height=800;Left=-30000;Top=10;WindowStartupLocation=WindowStartupLocation.Manual;
  tests.Enqueue(()=>Send("pref:material","0"));tests.Enqueue(()=>Send("pref:lang","1"));tests.Enqueue(()=>Send("pref:theme","2"));
  tests.Enqueue(()=>Send("nav:network"));tests.Enqueue(()=>{Need("chosen");Need("health");Shot("overview-en");});
  tests.Enqueue(()=>Send("net:health"));tests.Enqueue(()=>Shot("health-main-en"));
  tests.Enqueue(()=>Pick("lab-one"));tests.Enqueue(()=>{Need("health-self-assigned");Need("health-dns-manual");Need("health-mtu");Shot("health-lab-en");});
  tests.Enqueue(()=>Send("net:1"));tests.Enqueue(()=>{Need("doh");Shot("details-lab-en");});
  tests.Enqueue(()=>Send("net:2"));tests.Enqueue(()=>Shot("traffic-lab-en"));
  tests.Enqueue(()=>Send("net:remember"));
  tests.Enqueue(()=>{if(!tags.ContainsKey("net:compare")||!anchors.ContainsKey("net-remember"))throw new Exception("Remember lost its place");
   Shell("Set-NetIPInterface -InterfaceAlias lab-one -AddressFamily IPv4 -NlMtuBytes 1400;Set-DnsClientServerAddress -InterfaceAlias lab-one -ServerAddresses 192.0.2.54;Remove-NetIPAddress -InterfaceAlias lab-one -IPAddress 2001:db8:1::10 -Confirm:$false");});
  tests.Enqueue(()=>Send("net:compare"));tests.Enqueue(()=>{if(!anchors.ContainsKey("net-changes"))throw new Exception("No comparison");Shot("compare-en");});
  tests.Enqueue(()=>Send("net:forget"));tests.Enqueue(()=>{if(anchors.ContainsKey("net-changes"))throw new Exception("Forget kept the comparison");});
  tests.Enqueue(()=>Send("net:report"));tests.Enqueue(()=>{var r=RowOf("net-preview");File.WriteAllText("report.txt",S(r,"sub"));if(S((D)A(r,"buttons")[0],"copy")!=S(r,"sub"))throw new Exception("Copy differs from the preview");Shot("report-en");});
  tests.Enqueue(()=>Pick("lab-two"));tests.Enqueue(()=>{Need("health-disabled");Shot("health-off-en");});
  tests.Enqueue(()=>Send("pref:lang","2"));tests.Enqueue(()=>Send("nav:network"));tests.Enqueue(()=>Shot("overview-fa"));
  tests.Enqueue(()=>Send("net:5"));tests.Enqueue(()=>Pick("lab-one"));tests.Enqueue(()=>Shot("health-lab-fa"));
  tests.Enqueue(()=>Send("net:1"));tests.Enqueue(()=>Shot("details-lab-fa"));
  tests.Enqueue(()=>Send("net:report"));tests.Enqueue(()=>{File.AppendAllText("report.txt","\n"+S(RowOf("net-preview"),"sub"));Shot("report-fa");});
  tests.Enqueue(()=>Width=360);tests.Enqueue(()=>Shot("report-fa-360"));
  tests.Enqueue(()=>Send("pref:lang","1"));tests.Enqueue(()=>Send("nav:network"));tests.Enqueue(()=>Send("net:5"));tests.Enqueue(()=>Shot("health-lab-en-360"));
  tests.Enqueue(()=>Send("net:0"));tests.Enqueue(()=>Shot("overview-en-360"));
  tests.Enqueue(()=>OpenSearch("169.254"));tests.Enqueue(()=>{if(results.Count==0)throw new Exception("Search found nothing");Dismiss();});
  tests.Enqueue(()=>Width=1280);tests.Enqueue(()=>Send("net:5"));tests.Enqueue(()=>Pick("lab-two"));tests.Enqueue(()=>Send("net:remember"));
  tests.Enqueue(()=>Shell("pnputil /remove-device (Get-NetAdapter lab-two).PnPDeviceID"));
  tests.Enqueue(()=>Send("net:compare"));tests.Enqueue(()=>{if(!anchors.ContainsKey("failure")||!anchors.ContainsKey("net-changes"))throw new Exception("A removed adapter hides the comparison");Shot("removed-en");});
  tests.Enqueue(()=>Send("pref:theme","1"));tests.Enqueue(()=>Send("pref:lang","2"));tests.Enqueue(()=>Pick("lab-one"));tests.Enqueue(()=>Shot("compare-fa-light"));
  tests.Enqueue(()=>{File.WriteAllText("passed.txt","View steps completed");forceExit=true;Close();});
  var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(400)};
  timer.Tick+=delegate{
   if(waiting)return;
   if(!started||error!="")throw new Exception("Could not load view. "+error);
   if(tests.Count==0){timer.Stop();return;}
   File.AppendAllText("steps.log",tests.Count+" "+S(data,"page")+Environment.NewLine);tests.Dequeue()();
  };timer.Start();
 }
}
}

'@
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
$code=(Get-ChildItem crates/desktop/view/*.cs).FullName
$common='/nologo','/optimize+','/target:library','/platform:x64','/codepage:65001','/r:System.Xaml.dll','/r:System.Web.Extensions.dll','/r:Accessibility.dll','/r:System.Drawing.dll'
& "$clr/csc.exe" @common @refs "/out:$env:RUNNER_TEMP\RustDeck.View.dll" @code
"view compiler exit $LASTEXITCODE"
$exe=cargo test -p deck-windows --locked --no-run --message-format=json 2>$null|ForEach-Object{try{$_|ConvertFrom-Json}catch{}}|Where-Object{$_.executable -and $_.target.name -eq 'deck_windows'}|Select-Object -Last 1 -ExpandProperty executable
"test program built: "+[bool]$exe
function Agree($state){"-- $state"; & $exe --ignored --nocapture --test-threads=1 agrees_with_the_windows_cmdlets 2>&1|Select-String 'agreement|panicked|test result'|ForEach-Object{"   $_"}}
Agree 'machine as delivered'
"all native tests: "+(& $exe --test-threads=1 2>&1|Select-String 'test result|panicked|FAILED')
$out="$env:RUNNER_TEMP\basic.txt"
"& '$exe' --ignored --nocapture agrees_with_the_windows_cmdlets *> '$out'; 'elevated: '+([Security.Principal.WindowsPrincipal][Security.Principal.WindowsIdentity]::GetCurrent()).IsInRole('Administrators') | Add-Content '$out.role'"|Out-File "$env:RUNNER_TEMP\basic.ps1"
runas /trustlevel:0x20000 "powershell.exe -NoProfile -ExecutionPolicy Bypass -File $env:RUNNER_TEMP\basic.ps1" 2>&1|Out-Null
for($n=0;$n -lt 60 -and !(Test-Path "$out.role");$n++){Start-Sleep 1};"-- without administrator rights";if(Test-Path "$out.role"){Get-Content "$out.role";Get-Content $out|Select-String 'agreement|panicked|test result'|ForEach-Object{"   $_"}}else{'no result'}
function NewAdapter($name){$b=(Get-NetAdapter).InterfaceGuid;$r=[Loop]::Add();for($n=0;$n -lt 20;$n++){Start-Sleep 1;$a=Get-NetAdapter|Where-Object{$b -notcontains $_.InterfaceGuid}|Select-Object -First 1;if($a){break}};if($a){Rename-NetAdapter -Name $a.Name -NewName $name};"$name $r"}
NewAdapter 'lab-one'; NewAdapter 'lab-two'; Start-Sleep 3
Set-NetIPInterface -InterfaceAlias lab-one,lab-two -InterfaceMetric 4000
New-NetIPAddress -InterfaceAlias lab-one -IPAddress 2001:db8:1::10 -PrefixLength 64|Out-Null
New-NetIPAddress -InterfaceAlias lab-two -IPAddress 198.51.100.10 -PrefixLength 24 -DefaultGateway 198.51.100.1|Out-Null
for($n=0;$n -lt 100;$n++){if(Get-NetIPAddress -InterfaceAlias lab-one -AddressFamily IPv4 -ErrorAction SilentlyContinue|Where-Object{$_.IPAddress -like '169.254.*' -and "$($_.AddressState)" -eq 'Preferred'}){break};Start-Sleep 1}
"DHCP of lab-one: $((Get-NetIPInterface -InterfaceAlias lab-one -AddressFamily IPv4).Dhcp)"
"private address after $n s: "+((Get-NetIPAddress -InterfaceAlias lab-one -AddressFamily IPv4|ForEach-Object{"origin $($_.PrefixOrigin)/$($_.SuffixOrigin) state $($_.AddressState)"}) -join '; ')
$g=(Get-NetAdapter lab-one).InterfaceGuid
Set-DnsClientServerAddress -InterfaceAlias lab-one -ServerAddresses 192.0.2.53,192.0.2.54,2001:db8:1::53
"set DoH rc "+[P]::Set($g,0x1002,'192.0.2.53,192.0.2.54',$null,'https://doh.example/dns-query',6)
Set-NetIPInterface -InterfaceAlias lab-one -AddressFamily IPv4 -NlMtuBytes 1000
Agree 'private IPv4 with static IPv6, DNS by hand, MTU 1000, gateway outside use'
$e=New-NetIPAddress -InterfaceAlias lab-one -IPAddress 198.51.100.10 -PrefixLength 24 -ErrorAction SilentlyContinue -ErrorVariable failed
"same address on both: "+$(if($failed){'refused, '+$failed[0].Exception.Message.Trim()}else{(Get-NetIPAddress -IPAddress 198.51.100.10|ForEach-Object{"$($_.InterfaceAlias) $($_.AddressState)"}) -join '; '})
Remove-NetIPAddress -InterfaceAlias lab-one -IPAddress 198.51.100.10 -Confirm:$false -ErrorAction SilentlyContinue
foreach($i in 'lab-one','lab-two'){New-NetRoute -DestinationPrefix '::/0' -NextHop fe80::1 -InterfaceAlias $i -RouteMetric 10 -PolicyStore ActiveStore -ErrorAction SilentlyContinue|Out-Null}
Agree 'two IPv6 default routes with one metric'
foreach($i in 'lab-one','lab-two'){Remove-NetRoute -DestinationPrefix '::/0' -InterfaceAlias $i -Confirm:$false -ErrorAction SilentlyContinue}
[void][P]::Set($g,0x200,$null,'192.0.2.55',$null,0)
"profile and own server: in use "+((Get-DnsClientServerAddress -InterfaceAlias lab-one -AddressFamily IPv4).ServerAddresses -join ',')
Set-DnsClientServerAddress -InterfaceAlias lab-one -ResetServerAddresses
"profile server alone: in use "+((Get-DnsClientServerAddress -InterfaceAlias lab-one -AddressFamily IPv4).ServerAddresses -join ',')
[void][P]::Set($g,0x200,$null,'',$null,0)
Set-DnsClientServerAddress -InterfaceAlias lab-one -ServerAddresses 192.0.2.53,192.0.2.54,2001:db8:1::53
[void][P]::Set($g,0x1002,'192.0.2.53,192.0.2.54',$null,'https://doh.example/dns-query',6)
Disable-NetAdapter -Name lab-two -Confirm:$false; Start-Sleep 3
Agree 'second adapter turned off'
$test=Join-Path (Get-Location).Path '.cache/qa-net';[void](New-Item $test -ItemType Directory -Force)
$hook|Out-File "$env:RUNNER_TEMP\hook.cs" -Encoding utf8
& "$clr/csc.exe" @common /define:ACCEPTANCE @refs "/out:$test\RustDeck.View.dll" @code "$env:RUNNER_TEMP\hook.cs"
"capture view exit $LASTEXITCODE"
Copy-Item target/release/rustdeck.exe $test;Copy-Item assets/fonts $test -Recurse
$env:LOCALAPPDATA=$test
$p=Start-Process -FilePath "$test/rustdeck.exe" -WorkingDirectory $test -WindowStyle Hidden -PassThru
if(!$p.WaitForExit(120000)){"timeout";Get-Content "$test/steps.log" -Tail 1;$p.Kill()}
foreach($f in 'failure.txt','passed.txt'){if(Test-Path "$test/$f"){Get-Content "$test/$f"}}
if(Test-Path "$test/report.txt"){
 $text=Get-Content "$test/report.txt" -Raw;$private=@($env:COMPUTERNAME,$env:USERNAME)+(Get-NetAdapter -IncludeHidden|ForEach-Object{$_.Name;$_.InterfaceDescription;$_.MacAddress;$_.InterfaceGuid.Trim('{}')})+(Get-NetIPAddress|ForEach-Object{$_.IPAddress.Split('%')[0]})+(Get-DnsClientServerAddress|ForEach-Object{$_.ServerAddresses})+(Get-DnsClient|ForEach-Object{$_.ConnectionSpecificSuffix})+(Get-NetRoute|ForEach-Object{$_.NextHop})|Where-Object{$_ -and $_.Length -gt 3}|Sort-Object -Unique
 "report checked against "+@($private).Count+" private texts, found "+@($private|Where-Object{$text.IndexOf($_,[StringComparison]::OrdinalIgnoreCase) -ge 0}).Count
 Get-Content "$test/report.txt" -TotalCount 24 -Encoding utf8
}
[void](New-Item lab-out -ItemType Directory -Force);Copy-Item "$test/*.png" lab-out
