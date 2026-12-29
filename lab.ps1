$env:PAGE_MODE='real'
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
   if(name.StartsWith("missing"))a[3]=0x83;else if(name.StartsWith("fail"))a[3]=0x82;
   else if(name.StartsWith("good")&&(type==1||type==28)){a[7]=1;a.AddRange(new byte[]{0xc0,12,0,(byte)type,0,1,0,0,0,30,0,(byte)(type==1?4:16)});a.AddRange((type==1?IPAddress.Loopback:IPAddress.IPv6Loopback).GetAddressBytes());}
   udp.Send(a.ToArray(),a.Count,from);}}){IsBackground=true}.Start();
 }
 static void Show(string what,ProbeResult r,NetProbe p=null){
  Console.WriteLine(what+": "+(r.Error??"ok")+(r.Stage==null?"":" at "+r.Stage)+string.Format(" search {0:0.0} lookup {1:0.0} connect {2:0.0} tls {3:0.0} answer {4:0.0} transfer {5:0.0} total {6:0.0} ms {7:0.0} count {8} http {9} {10} {11} v4 {12} v6 {13} missed {14} redirect {15} proxied {16}",r.Search,r.Lookup,r.Connect,r.Handshake,r.Answer,r.Transfer,r.Total,r.Milliseconds,r.Count,r.Http,r.Tls,r.Family,r.IPv4,r.IPv6,r.Missed,r.Redirect,r.Proxied));
  if(p!=null)Console.WriteLine("   received "+typeof(NetProbe).GetField("received",BindingFlags.NonPublic|BindingFlags.Instance).GetValue(p));
  if(r.Samples.Count>0)Console.WriteLine("   samples "+string.Join(" ",r.Samples.Select(n=>n.ToString("0.00")))+" p95 "+ProbeStats.Rank(r.Samples,95).ToString("0.00")+" var "+ProbeStats.Variation(r.Samples).ToString("0.00"));
 }
 static void Main(string[] args){
  Console.WriteLine("CLR "+Environment.Version+" "+Environment.OSVersion);
  Dns();
  foreach(var name in new[]{"good.probe.test","missing.probe.test","fail.probe.test","empty.probe.test","silent.probe.test"}){
   var w=Stopwatch.StartNew();string got;
   try{var f=Names.Find(name,done=>done.WaitOne(30000));got=f==null?"abandoned":string.Join(",",f.Select(x=>x.ToString()));}catch(SocketException e){got="error "+e.ErrorCode+" "+e.SocketErrorCode;}
   Console.WriteLine(name+" -> "+got+" after "+w.ElapsedMilliseconds+" ms");
  }
  using(var source=new CancellationTokenSource()){
   source.CancelAfter(300);
   Show("cancel a silent lookup",new NetProbe("silent2.probe.test",443,new ProbeLimits(),source.Token).Lookup());
  }
  Show("limit a silent lookup",new NetProbe("silent3.probe.test",443,new ProbeLimits{Lookup=900},CancellationToken.None).Lookup());
  Thread.Sleep(500);
  int handles=Process.GetCurrentProcess().HandleCount;
  for(int i=0;i<200;i++)Names.Find("localhost",done=>i%2==0);
  GC.Collect();GC.WaitForPendingFinalizers();GC.Collect();
  Console.WriteLine("handles "+handles+" -> "+Process.GetCurrentProcess().HandleCount+" after 200 lookups");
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
 void Shot(string name){
  root.UpdateLayout();var area=(FrameworkElement)root;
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
   await Task.Delay(450);Say("focus "+FocusId());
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
   for(int i=0;i<4;i++)internetResults[i]=Sample(i);
   DrawInternetChecks(-1,false);await Task.Delay(100);Shot("results-en-dark-760");
   Must(Clip(1),"copy");
   await Look(true,"light",360,1900);Shot("results-fa-light-360");
   await Look(true,"dark",760);Shot("results-fa-dark-760");
   await Look(false,"light",360,1900);Shot("results-en-light-360");
   internetResults[0]=new ProbeResult{Error="timeout",Stage="lookup",Total=10000};
   internetResults[1]=new ProbeResult{Error="timeout",Stage="tls",Lookup=3.4,Connect=48.2,Family="IPv4",Missed=1,MissedFamily="IPv6",Total=6050};
   internetResults[2]=new ProbeResult{Error="payload",Stage="transfer",Count=3100000,Lookup=2.1,Connect=31,Handshake=40,Answer=55,Http=200,Tls="TLS 1.3",Family="IPv6"};
   internetResults[3]=new ProbeResult{Error="proxied",Stage="search",Search=1530};
   await Look(false,"light",760);Shot("errors-en-light-760");
   await Look(true,"light",480,1500);Shot("errors-fa-light-480");
   internetPrompt=2;await Look(true,"dark",360,1900);internetPrompt=2;DrawInternetChecks(2,true);await Task.Delay(100);Shot("review-fa-dark-360");
   internetPrompt=3;await Look(false,"dark",760);internetPrompt=3;DrawInternetChecks(3,true);await Task.Delay(100);Shot("review-en-dark-760");
   foreach(string code in "name dns unreachable refused denied timeout closed mismatch expired untrusted tls answer http payload proxy login proxied cancel failed".Split(' '))
    foreach(bool persian in new[]{false,true}){fa=persian;var r=new ProbeResult{Error=code,Stage="answer",Http=429};if(persian||code=="timeout")Say(code+" | "+CheckMessage(1,r)+" | "+CheckMeaning(1,r));Must(CheckMessage(1,r).Length>3&&(code=="cancel"||CheckMeaning(1,r).Length>20),code+" "+persian);}
   fa=false;
   Say("buttons "+string.Join(" | ",Every<Button>(internetPanel).Select(b=>AutomationProperties.GetAutomationId(b)+"="+AutomationProperties.GetName(b))));
   // The real tests, once each, started like a person would.
   if(Environment.GetCommandLineArgs().Contains("real")){
    hFake=null;internetPrompt=-1;for(int i=0;i<4;i++)internetResults[i]=null;await Look(false,"dark",760);
    foreach(int i in new[]{0,1,3,2}){
     Press(By("network.check."+i));await Task.Delay(450);Press(By("network.check.run."+i));await Until(()=>internetRunning<0,40000);
     Say("----\n"+CheckReport(i));var r=internetResults[i];Say("raw "+new JavaScriptSerializer().Serialize(r));
    }
    await Task.Delay(100);Shot("real-en-dark-760");fa=true;Say("----\n"+CheckReport(1)+"\n"+CheckReport(3));fa=false;
   }
   // Closing the window while a test waits.
   hFake=(i,token,progress)=>new NetProbe("localhost",port,CheckLimits(i),token){Progress=progress,Proxy=new WebProxy(),Resolver=(n,f)=>new[]{IPAddress.Loopback}}.Https("/");
   internetPrompt=-1;await Look(false,"dark",760);
   Press(By("network.check.1"));await Task.Delay(450);Press(By("network.check.run.1"));await Task.Delay(300);
   Must(internetRunning==1,"running before the window closes");Say(hBad+" problems");Say("closing "+DateTime.Now.ToString("HH:mm:ss.fff"));
   forceExit=true;Close();
  }catch(Exception e){hBad++;Say("STOPPED "+e);forceExit=true;Close();}
 }
 static bool Drain(Socket s){var b=new byte[4096];s.ReceiveTimeout=50;try{while(s.Receive(b)>0);return true;}catch(SocketException e){return e.SocketErrorCode!=SocketError.TimedOut;}}
 bool Clip(int i){var b=By("network.check.copy."+i);Press(b);var t=Clipboard.GetText();Say(t);return t.Contains("TLS 1.3")&&!System.Text.RegularExpressions.Regex.IsMatch(t,@"\d+\.\d+\.\d+\.\d+");}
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
