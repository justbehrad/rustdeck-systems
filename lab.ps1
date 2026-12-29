$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
"== offline tests"
$old=$ErrorActionPreference; $ErrorActionPreference='Continue'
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
  Console.WriteLine("== approved hosts, once");
  var limits=new ProbeLimits();
  Func<string,NetProbe> to=h=>new NetProbe(h,443,limits,CancellationToken.None);
  var p=to("www.microsoft.com");Show("dns",p.Lookup());
  p=to("www.microsoft.com");Show("https",p.Https("/"),p);
  limits=new ProbeLimits{Total=30000};p=to("speed.cloudflare.com");Show("download",p.Download("/__down?bytes=5000000",5000000),p);
  limits=new ProbeLimits{Lookup=4000,Connect=1000};p=to("www.microsoft.com");Show("latency",p.Latency(10,200),p);
 }
}
'@
Set-Content -Path "$env:RUNNER_TEMP/Lab.cs" -Value $code -Encoding utf8
& "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 "/out:$env:RUNNER_TEMP/Lab.exe" crates/desktop/view/NetProbe.cs "$env:RUNNER_TEMP/Lab.cs"
"== resolver"
Add-DnsClientNrptRule -Namespace ".probe.test" -NameServers "127.0.0.1"
try { & "$env:RUNNER_TEMP/Lab.exe" } finally { Get-DnsClientNrptRule | Where-Object { $_.Namespace -eq '.probe.test' } | Remove-DnsClientNrptRule -Force; Clear-DnsClientCache }
"== view compiler"
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
& "$clr/csc.exe" /nologo /optimize+ /target:library /platform:x64 /codepage:65001 /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs "/out:$env:RUNNER_TEMP\V.dll" (Get-ChildItem crates/desktop/view/*.cs).FullName
"view compiler exit $LASTEXITCODE"
