$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
"== offline tests"
$old=$ErrorActionPreference; $ErrorActionPreference='Continue'
(Get-Content tests/network/run.ps1 -Raw) -replace '(?m)^    \$code = \$Matches\[1\]\.Split\(''\,''\) \| (.*)$','    $$code = @($$Matches[1].Split('','') | $1)' | Set-Content tests/network/run.ps1
(Select-String -Path tests/network/run.ps1 -Pattern 'code = ').Line
try { ./tests/network/run.ps1 } catch { "STOPPED: $_" }
$ErrorActionPreference=$old
$code=@'
using System;using System.Collections.Generic;using System.Diagnostics;using System.Linq;using System.Net;using System.Net.Sockets;using System.Reflection;using System.Text;using System.Threading;using System.Threading.Tasks;using RustDeck;
static class Lab{
 static void Dns(){
  var udp=new UdpClient(new IPEndPoint(IPAddress.Loopback,53));
  new Thread(delegate(){for(;;){var from=new IPEndPoint(IPAddress.Any,0);byte[] q;try{q=udp.Receive(ref from);}catch{return;}
   int at=12;var name="";while(q[at]!=0){name+=Encoding.ASCII.GetString(q,at+1,q[at])+".";at+=q[at]+1;}int type=q[at+2];
   Console.WriteLine("   dns fixture got "+name+" type "+type);
   if(name.StartsWith("silent"))continue;
   var a=new List<byte>(q.Take(at+5));a[2]=0x81;a[3]=0x80;a[8]=a[9]=a[10]=a[11]=0;
   if(name.StartsWith("missing"))a[3]=0x83;else if(name.StartsWith("fail"))a[3]=0x82;else if(name.StartsWith("refused"))a[3]=0x85;
   else if(name.StartsWith("good")&&(type==1||type==28)){a[7]=1;a.AddRange(new byte[]{0xc0,12,0,(byte)type,0,1,0,0,0,30,0,(byte)(type==1?4:16)});a.AddRange((type==1?IPAddress.Loopback:IPAddress.IPv6Loopback).GetAddressBytes());}
   udp.Send(a.ToArray(),a.Count,from);}}){IsBackground=true}.Start();
 }
 static void Show(string what,ProbeResult r,NetProbe p=null){
  Console.WriteLine(what+": "+(r.Error??"ok")+(r.Stage==null?"":" at "+r.Stage)+string.Format(" search {0:0.0} lookup {1:0.0} connect {2:0.0} tls {3:0.0} answer {4:0.0} transfer {5:0.0} total {6:0.0} ms {7:0.0} count {8} http {9} {10} {11} v4 {12} v6 {13} missed {14} redirect {15} proxied {16}",r.Search,r.Lookup,r.Connect,r.Handshake,r.Answer,r.Transfer,r.Total,r.Milliseconds,r.Count,r.Http,r.Tls,r.Family,r.IPv4,r.IPv6,r.Missed,r.Redirect,r.Proxied));
  if(p!=null)Console.WriteLine("   received "+typeof(NetProbe).GetField("received",BindingFlags.NonPublic|BindingFlags.Instance).GetValue(p));
  if(r.Samples.Count>0)Console.WriteLine("   samples "+string.Join(" ",r.Samples.Select(n=>n.ToString("0.00")))+" p95 "+ProbeStats.Rank(r.Samples,95).ToString("0.00")+" var "+ProbeStats.Variation(r.Samples).ToString("0.00"));
 }
 static void Speed(){
  using(var rsa=System.Security.Cryptography.RSA.Create(2048)){
   var ask=new System.Security.Cryptography.X509Certificates.CertificateRequest("CN=localhost",rsa,System.Security.Cryptography.HashAlgorithmName.SHA256,System.Security.Cryptography.RSASignaturePadding.Pkcs1);
   var names=new System.Security.Cryptography.X509Certificates.SubjectAlternativeNameBuilder();names.AddDnsName("localhost");ask.CertificateExtensions.Add(names.Build());
   var c=ask.CreateSelfSigned(DateTimeOffset.Now.AddDays(-1),DateTimeOffset.Now.AddDays(1));
   var cert=new System.Security.Cryptography.X509Certificates.X509Certificate2(c.Export(System.Security.Cryptography.X509Certificates.X509ContentType.Pfx,"x"),"x");
   var l=new TcpListener(IPAddress.Loopback,0);l.Start();
   new Thread(delegate(){for(;;){var s=l.AcceptSocket();try{var t=new System.Net.Security.SslStream(new NetworkStream(s,true));t.AuthenticateAsServer(cert,false,0,false);var b=new byte[65536];t.Read(b,0,b.Length);
     int n=5000000;var h=Encoding.ASCII.GetBytes("HTTP/1.1 200 OK\r\nContent-Length: 5000000\r\n\r\n");t.Write(h,0,h.Length);while(n>0){int k=Math.Min(n,b.Length);t.Write(b,0,k);n-=k;}s.Shutdown(SocketShutdown.Send);while(s.Receive(b)>0);s.Close();}catch(Exception e){Console.WriteLine("server "+e.Message);}}}){IsBackground=true}.Start();
   for(int i=0;i<4;i++){var p=new NetProbe("localhost",((IPEndPoint)l.LocalEndpoint).Port,new ProbeLimits(),CancellationToken.None){Proxy=new WebProxy(),Resolver=(n,f)=>new[]{IPAddress.Loopback},TestIssuer=x=>true};
    var r=p.Download("/",5000000);Console.WriteLine("local download "+(r.Error??"ok")+" "+r.Tls+" "+(r.Milliseconds>0?r.Count*8/(1000*r.Milliseconds):0).ToString("0")+" Mbps, tls "+r.Handshake.ToString("0.0")+" ms");}
  }
 }
 static void Main(string[] args){
  Console.WriteLine("CLR "+Environment.Version+" "+Environment.OSVersion);
  Dns();
  foreach(var name in new[]{"good.probe.test","missing.probe.test","fail.probe.test","refused.probe.test","empty.probe.test"})
   Show(name,new NetProbe(name,443,new ProbeLimits(),CancellationToken.None).Lookup());
  Show("silent.probe.test",new NetProbe("silent.probe.test",443,new ProbeLimits{Lookup=10000,Total=10000},CancellationToken.None).Lookup());
  using(var source=new CancellationTokenSource()){
   source.CancelAfter(300);
   Show("cancel a silent lookup",new NetProbe("silent2.probe.test",443,new ProbeLimits(),source.Token).Lookup());
  }
  Show("limit a silent lookup",new NetProbe("silent3.probe.test",443,new ProbeLimits{Lookup=900},CancellationToken.None).Lookup());
  Thread.Sleep(500);
  int handles=Process.GetCurrentProcess().HandleCount;
  for(int i=0;i<200;i++)Names.Find("localhost",done=>i%2==0&&done.WaitOne(1000));
  GC.Collect();GC.WaitForPendingFinalizers();GC.Collect();
  Console.WriteLine("handles "+handles+" -> "+Process.GetCurrentProcess().HandleCount+" after 200 lookups");
  Speed();
 }
}
'@
$tmp=(Get-Item $env:RUNNER_TEMP).FullName; $probe=(Get-Item crates\desktop\view\NetProbe.cs).FullName
Set-Content -Path "$tmp\Lab.cs" -Value $code -Encoding utf8
& "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 "/out:$tmp\Lab.exe" $probe "$tmp\Lab.cs"
"== resolver"
Add-DnsClientNrptRule -Namespace ".probe.test" -NameServers "127.0.0.1"
try { & "$tmp\Lab.exe" } finally { Get-DnsClientNrptRule | Where-Object { $_.Namespace -eq '.probe.test' } | Remove-DnsClientNrptRule -Force; Clear-DnsClientCache }
"== view compiler"
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr\WPF\$_.dll"}
$views=(Get-ChildItem crates/desktop/view/*.cs).FullName
& "$clr/csc.exe" /nologo /optimize+ /target:library /platform:x64 /codepage:65001 /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs "/out:$tmp\V.dll" @views
"view compiler exit $LASTEXITCODE"
"== page"
$harness=@'
// Lab only. Runs the real page inside the real window with a stub instead of the Rust engine.
using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.IO;
using System.Linq;
using System.Net;
using System.Net.Sockets;
using System.Runtime.InteropServices;
using System.Text;
using System.Threading;
using System.Threading.Tasks;
using System.Web.Script.Serialization;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
namespace RustDeck {
public partial class View {
 static string hPage="network",hTheme="dark",hTokens;static bool hFa;
 static int hRuns;static Func<int,CancellationToken,Action<string,int>,ProbeResult> hFake;static int hBad;
 static string Answer(string text){
  var q=new JavaScriptSerializer().Deserialize<Dictionary<string,object>>(text);string a=S(q,"a"),v=S(q,"v");
  if(a=="tokens")return "{\"tokens\":"+hTokens+",\"theme\":\"dark\",\"lang\":\"en\",\"path\":\"\",\"version\":\"0.4.0\",\"debug\":false}";
  if(a=="glass"||a=="stop"||a=="resources")return "{}";
  if(a=="nav:home")hPage="home";if(a=="nav:network"||a=="net:3")hPage="network";
  Func<string,string,string,string> nav=(id,label,icon)=>"{\"a\":\"nav:"+id+"\",\"id\":\""+id+"\",\"label\":\""+label+"\",\"icon\":\"\\u"+icon+"\"}";
  return "{\"page\":\""+hPage+"\",\"title\":\""+(hFa?"اینترنت":"Internet")+"\",\"fa\":"+(hFa?"true":"false")+",\"prefs\":{\"theme\":\""+hTheme+"\",\"material\":\"solid\"},\"nav\":["+
   nav("home",hFa?"خانه":"Home","E80F")+","+nav("network",hFa?"اینترنت":"Internet","E774")+"],\"actions\":[],\"count\":0,\"groups\":["+(hPage=="network"?"{\"special\":\"tests\"}":"")+"]}";
 }
 static ProbeResult CheckNetwork(int i,CancellationToken token,Action<string,int> progress){
  Interlocked.Increment(ref hRuns);return hFake==null?RealCheck(i,token,progress):hFake(i,token,progress);
 }
 static void Say(string s){Console.WriteLine(s);Console.Out.Flush();}
 static void Must(bool ok,string name){if(!ok)hBad++;Say((ok?"ok   ":"FAIL ")+name);}
 void Shot(string name,double y=-1){
  if(y>=0)mainScroll.ScrollToVerticalOffset(y);root.UpdateLayout();var area=(FrameworkElement)root;
  var t=new RenderTargetBitmap((int)area.ActualWidth,(int)area.ActualHeight,96,96,PixelFormats.Pbgra32);t.Render(area);
  var p=new PngBitmapEncoder();p.Frames.Add(BitmapFrame.Create(t));using(var f=File.Create(Path.Combine("lab-out",name+".png")))p.Save(f);
 }
 IEnumerable<T> Every<T>(DependencyObject o)where T:DependencyObject{
  for(int i=0;i<VisualTreeHelper.GetChildrenCount(o);i++){var c=VisualTreeHelper.GetChild(o,i);if(c is T)yield return (T)c;foreach(var x in Every<T>(c))yield return x;}
 }
 Button By(string id){return Every<Button>(root).FirstOrDefault(b=>AutomationProperties.GetAutomationId(b)==id);}
 static void Press(Button b){b.RaiseEvent(new RoutedEventArgs(ButtonBase.ClickEvent));}
 async Task Look(bool persian,string theme,int width,int height=1100){
  hFa=persian;hTheme=theme;hPage="network";Width=width;Height=height;Send("net:3");await Task.Delay(500);
 }
 async Task Until(Func<bool> done,int ms){var w=Stopwatch.StartNew();while(!done()&&w.ElapsedMilliseconds<ms)await Task.Delay(15);}
 static string FocusId(){var e=Keyboard.FocusedElement as DependencyObject;return e==null?"none":AutomationProperties.GetAutomationId(e);}
 async void Script(){
  try{
   await Task.Delay(900);Activate();
   Say("active "+IsActive);
   // Life cycle against a local server that never answers.
   var silent=new TcpListener(IPAddress.Loopback,0);silent.Start();int port=((IPEndPoint)silent.LocalEndpoint).Port;
   var clients=new List<Socket>();new Thread(delegate(){try{for(;;){var s=silent.AcceptSocket();lock(clients)clients.Add(s);}}catch{}}){IsBackground=true}.Start();
   Func<bool> released=()=>{lock(clients)return clients.All(s=>{try{return s.Poll(0,SelectMode.SelectRead)&&(s.Available==0||Drain(s));}catch{return true;}});};
   hFake=(i,token,progress)=>new NetProbe("localhost",port,CheckLimits(i),token){Progress=progress,Proxy=new WebProxy(),Resolver=(n,f)=>new[]{IPAddress.Loopback}}.Https("/");
   await Look(false,"dark",760);
   Must(By("network.check.0")!=null&&By("network.check.1")!=null&&By("network.check.2")!=null&&By("network.check.3")!=null,"four tests");
   Must(hRuns==0,"nothing runs by itself");
   Press(By("network.check.1"));await Task.Delay(30);
   Must(internetPrompt==1&&By("network.check.run.1")!=null&&hRuns==0,"review opens without a connection");
   Press(By("network.check.cancel"));Must(internetPrompt==1,"second half of a double click keeps the review");
   await Task.Delay(450);string first=FocusId();((UIElement)Keyboard.FocusedElement).MoveFocus(new TraversalRequest(FocusNavigationDirection.Next));Must(first=="network.check.cancel"&&FocusId()=="network.check.run.1","Tab goes from "+first+" to "+FocusId());By("network.check.cancel").Focus();
   var run=By("network.check.run.1");Press(run);Press(run);StartInternetCheck(1);await Task.Delay(400);
   Must(hRuns==1&&internetRunning==1,"rapid clicks start one test");
   Must(!By("network.check.0").IsEnabled&&!By("network.check.2").IsEnabled&&!By("network.check.3").IsEnabled&&By("network.check.stop").IsEnabled,"others are disabled while one runs");
   Must(FocusId()=="network.check.stop","focus on cancel: "+FocusId());Say("step "+internetStepText.Text);
   Shot("running-en");
   Send("refresh");await Task.Delay(400);
   Must(internetRunning==1&&By("network.check.stop")!=null&&FocusId()=="network.check.stop","drawing the page again keeps the test and the focus: "+FocusId());
   var w=Stopwatch.StartNew();Press(By("network.check.stop"));await Until(()=>internetRunning<0,3000);
   Must(w.ElapsedMilliseconds<400&&internetResults[1].Error=="cancel","cancel took "+w.ElapsedMilliseconds+" ms");
   Must(FocusId()=="network.check.1","focus returns to the test: "+FocusId());
   await Until(released,2000);Must(released(),"canceled test closed its socket");
   internetResults[1]=null;
   Press(By("network.check.1"));await Task.Delay(450);Press(By("network.check.run.1"));await Task.Delay(300);
   Send("nav:home");await Task.Delay(500);
   Must(internetRunning<0&&internetPanel==null&&internetResults[1]==null,"leaving stops the test and keeps no result");
   await Until(released,2000);Must(released(),"leaving closed the socket");
   Send("net:3");await Task.Delay(400);
   Must(By("network.check.1").IsEnabled,"coming back offers the test again");
   // A result that arrives while the keyboard is elsewhere.
   hFake=(i,token,progress)=>{token.WaitHandle.WaitOne(500);return Sample(i);};
   Press(By("network.check.3"));await Task.Delay(450);Press(By("network.check.run.3"));await Task.Delay(100);
   Keyboard.Focus(searchButton);await Until(()=>internetRunning<0,3000);await Task.Delay(100);
   Must(FocusId()=="search"&&internetResults[3]!=null&&internetResults[1]==null,"a result takes no focus and stays with its test: "+FocusId());
   // Pictures.
   hFake=(i,token,progress)=>new NetProbe("localhost",port,CheckLimits(i),token){Progress=progress,Proxy=new WebProxy(),Resolver=(n,f)=>new[]{IPAddress.Loopback}}.Latency(LatencyCount,LatencyGap);
   await Look(true,"dark",480);Press(By("network.check.3"));await Task.Delay(450);Press(By("network.check.run.3"));await Task.Delay(700);string step=internetStepText.Text;
   await Until(()=>internetRunning<0,9000);Must(step.Contains("از ۱۰")&&internetResults[3].Count==10,"progress of the connections: "+step+" total "+(int)internetResults[3].Total);Say(CheckReport(3));
   Microsoft.Win32.Registry.SetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Accessibility","TextScaleFactor",200);
   for(int i=0;i<4;i++)internetResults[i]=Sample(i);
   await Look(true,"light",360);Shot("scale-fa-360",560);await Look(false,"light",360);Shot("scale-en-360",560);
   internetPrompt=1;await Look(false,"light",360);internetPrompt=1;DrawInternetChecks(1,true);await Task.Delay(150);Shot("scale-review-en-360");internetPrompt=-1;
   Microsoft.Win32.Registry.SetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Accessibility","TextScaleFactor",100);
   for(int i=0;i<4;i++)internetResults[i]=Sample(i);
   await Look(false,"dark",760);Shot("results-en-dark-760",430);Must(Copied(1),"copy");
   await Look(true,"light",360);Shot("results-fa-light-360",400);await Task.Delay(50);Shot("results-fa-light-360b",880);
   await Look(true,"dark",760);Shot("results-fa-dark-760",430);
   internetResults[1].Http=403;internetResults[1].Redirect=false;internetPrompt=3;await Look(true,"light",480);internetPrompt=3;DrawInternetChecks(3,true);await Task.Delay(100);Shot("review-fa-light-480");
   internetPrompt=-1;
   // The proxy that Windows itself is set to. It is a local server, so nothing leaves this computer.
   hFake=null;string log="",mode="407";
   var gate=new TcpListener(IPAddress.Loopback,0);gate.Start();int at=((IPEndPoint)gate.LocalEndpoint).Port;
   new Thread(delegate(){try{for(;;){var s=gate.AcceptSocket();new Thread(delegate(){try{var b=new byte[4096];int n=s.Receive(b);var q=Encoding.ASCII.GetString(b,0,n);lock(this)log+=q.Split('\r')[0]+"; ";
     if(mode=="silent"){Thread.Sleep(20000);s.Close();return;}
     string body=q.StartsWith("GET /p.pac")?"function FindProxyForURL(u,h){return 'PROXY 127.0.0.1:"+at+"';}":"";
     var a=Encoding.ASCII.GetBytes(body!=""?"HTTP/1.1 200 OK\r\nContent-Type: application/x-ns-proxy-autoconfig\r\nContent-Length: "+body.Length+"\r\nConnection: close\r\n\r\n"+body:"HTTP/1.1 407 Sign in\r\nProxy-Authenticate: Basic realm=x\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
     s.Send(a);s.Shutdown(SocketShutdown.Send);while(s.Receive(b)>0);s.Close();}catch{}}){IsBackground=true}.Start();}}catch{}}){IsBackground=true}.Start();
   const string key=@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Internet Settings";
   Action<object,object,object> settings=(on,server,script)=>{
    Microsoft.Win32.Registry.SetValue(key,"ProxyEnable",on);Microsoft.Win32.Registry.SetValue(key,"ProxyServer",server);
    using(var k=Microsoft.Win32.Registry.CurrentUser.OpenSubKey(key.Substring(18),true)){if(script==null)k.DeleteValue("AutoConfigURL",false);else k.SetValue("AutoConfigURL",script);}
    InternetSetOption(IntPtr.Zero,39,IntPtr.Zero,0);InternetSetOption(IntPtr.Zero,37,IntPtr.Zero,0);};
   Func<int,Task> one=async i=>{internetPrompt=-1;internetResults[i]=null;await Look(false,"dark",760);var t=Stopwatch.StartNew();Press(By("network.check."+i));await Task.Delay(450);Press(By("network.check.run."+i));await Until(()=>internetRunning<0,40000);
     Say("   test "+i+": "+CheckMessage(i,internetResults[i])+" | proxied "+internetResults[i].Proxied+" stage "+internetResults[i].Stage+" search "+(int)internetResults[i].Search+" total "+(int)internetResults[i].Total+" after "+(t.ElapsedMilliseconds-950)+" ms");};
   settings(1,"127.0.0.1:"+at,null);Say("Windows proxy "+WebRequest.GetSystemWebProxy().GetProxy(new Uri("https://www.microsoft.com/")).Port+" expected "+at);
   await one(1);await one(3);await one(2);Must(internetResults[1].Error=="login"&&internetResults[3].Error=="proxied"&&internetResults[2].Error=="login","manual Windows proxy is found: "+log);log="";Shot("proxy-en",120);
   mode="silent";await one(1);Must(internetResults[1].Error=="timeout"&&internetResults[1].Stage=="tunnel"&&internetResults[1].Total<9000,"silent Windows proxy ends in time");mode="407";log="";
   settings(0,"","http://127.0.0.1:"+at+"/p.pac");await one(1);await one(3);Must(internetResults[1].Error=="login"&&internetResults[3].Error=="proxied"&&log.Contains("p.pac"),"proxy script is followed: "+log);log="";
   mode="silent";settings(0,"","http://127.0.0.1:"+at+"/slow.pac");await one(1);Must(internetResults[1].Error=="timeout"&&internetResults[1].Stage=="search","silent proxy script ends in time: "+log);
   settings(0,"","http://127.0.0.1:"+at+"/slow2.pac");internetResults[1]=null;await Look(false,"dark",760);Press(By("network.check.1"));await Task.Delay(450);Press(By("network.check.run.1"));await Task.Delay(700);
   Say("   step "+internetStepText.Text);var c=Stopwatch.StartNew();Press(By("network.check.stop"));await Until(()=>internetRunning<0,30000);Must(c.ElapsedMilliseconds<300&&internetResults[1].Error=="cancel","cancel during the proxy search took "+c.ElapsedMilliseconds+" ms");
   settings(0,"",null);
   Say("Windows proxy bypassed again "+WebRequest.GetSystemWebProxy().IsBypassed(new Uri("https://www.microsoft.com/")));
   foreach(string code in "name dns unreachable refused denied timeout closed mismatch expired untrusted tls answer http payload proxy login proxied cancel failed".Split(' '))
    foreach(bool persian in new[]{false,true}){fa=persian;var r=new ProbeResult{Error=code,Stage="answer",Http=429};if(!(CheckMessage(1,r).Length>3&&(code=="cancel"||CheckMeaning(1,r).Length>20)))Must(false,code+" "+persian);}
   fa=false;
   Say("buttons "+string.Join(" | ",Every<Button>(internetPanel).Select(b=>AutomationProperties.GetAutomationId(b)+"="+AutomationProperties.GetName(b))));
   // Closing the window while a test waits.
   hFake=(i,token,progress)=>new NetProbe("localhost",port,CheckLimits(i),token){Progress=progress,Proxy=new WebProxy(),Resolver=(n,f)=>new[]{IPAddress.Loopback}}.Https("/");
   internetPrompt=-1;await Look(false,"dark",760);
   Press(By("network.check.1"));await Task.Delay(450);Press(By("network.check.run.1"));await Task.Delay(300);
   Must(internetRunning==1,"running before the window closes");Say(hBad+" problems");Say("closing "+DateTime.Now.ToString("HH:mm:ss.fff"));
   forceExit=true;Close();
  }catch(Exception e){hBad++;Say("STOPPED "+e);forceExit=true;Close();}
 }
 [DllImport("wininet.dll")]static extern bool InternetSetOption(IntPtr h,int option,IntPtr data,int size);
 static bool Drain(Socket s){var b=new byte[4096];s.ReceiveTimeout=50;try{while(s.Receive(b)>0);return true;}catch(SocketException e){return e.SocketErrorCode!=SocketError.TimedOut;}}
 bool Copied(int i){var b=By("network.check.copy."+i);Press(b);var t=Clipboard.GetText();Say(t);return t.Contains("TLS 1.3")&&!System.Text.RegularExpressions.Regex.IsMatch(t,@"\d+\.\d+\.\d+\.\d+");}
 static ProbeResult Sample(int i){
  if(i==0)return new ProbeResult{Count=3,IPv4=1,IPv6=2,Milliseconds=12.4,Lookup=12.4,Total=12.4};
  if(i==1)return new ProbeResult{Lookup=1.2,Connect=14.8,Handshake=22.3,Answer=16.1,Total=54.9,Milliseconds=54.9,Http=302,Redirect=true,Tls="TLS 1.3",Family="IPv6"};
  if(i==2)return new ProbeResult{Lookup=9.5,Connect=11.2,Handshake=19.7,Answer=48.3,Transfer=412.6,Milliseconds=412.6,Count=4983808,Http=200,Tls="TLS 1.3",Family="IPv4",Total=501.3};
  var r=new ProbeResult{Count=9,Milliseconds=14.4,Family="IPv4",Missed=1,MissedFamily="IPv6"};r.Samples.AddRange(new double[]{-1,14.1,14.4,15.2,13.9,14.3,29.7,14.4,14.8,14.5});r.Milliseconds=ProbeStats.Median(r.Samples);return r;
 }
 [STAThread] static int Main(string[] args){
  Directory.CreateDirectory("lab-out");hTokens=File.ReadAllText("assets/tokens.json");
  Core stub=(text,count)=>Marshal.StringToCoTaskMemUni(Answer(text));core=stub;
  var app=new Application();var view=new View{WindowStartupLocation=WindowStartupLocation.Manual,Left=0,Top=0};
  app.DispatcherUnhandledException+=(o,e)=>{hBad++;Say("UNHANDLED "+e.Exception);e.Handled=true;};
  view.Dispatcher.BeginInvoke(DispatcherPriority.ApplicationIdle,new Action(view.Script));
  app.Run(view);Say("closed "+DateTime.Now.ToString("HH:mm:ss.fff"));GC.KeepAlive(stub);return hBad;
 }
}
}
'@
Set-Content -Path "$tmp\Harness.cs" -Value $harness -Encoding utf8
$text=(Get-Content crates/desktop/view/InternetChecks.cs -Raw -Encoding utf8).Replace('static ProbeResult CheckNetwork(int i','static ProbeResult RealCheck(int i')
Set-Content -Path "$tmp\InternetChecks.cs" -Value $text -Encoding utf8
$views=@($views | Where-Object { $_ -notlike '*InternetChecks.cs' })+"$tmp\InternetChecks.cs","$tmp\Harness.cs"
& "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 /main:RustDeck.View /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs "/out:$tmp\Page.exe" @views
"harness compiler exit $LASTEXITCODE"
Copy-Item assets/fonts "$tmp\fonts" -Recurse -Force
[Console]::OutputEncoding=[Text.Encoding]::UTF8
$w=[Diagnostics.Stopwatch]::StartNew(); & "$tmp\Page.exe" $env:PAGE_MODE; "page exit $LASTEXITCODE after $($w.ElapsedMilliseconds) ms"
