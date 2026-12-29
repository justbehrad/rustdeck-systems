$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$tmp=(Get-Item $env:RUNNER_TEMP).FullName
$code=@'
using System;using System.Collections.Generic;using System.Diagnostics;using System.Linq;using System.Net;using System.Net.Sockets;using System.Runtime.InteropServices;using System.Text;using System.Threading;using System.Threading.Tasks;
static class Lab{
 [DllImport("ws2_32.dll",CharSet=CharSet.Unicode)]static extern int GetAddrInfoExW(string name,IntPtr service,int space,IntPtr provider,IntPtr hints,out IntPtr result,IntPtr timeout,IntPtr overlapped,IntPtr routine,IntPtr handle);
 [DllImport("dnsapi.dll",CharSet=CharSet.Unicode)]static extern int DnsQuery_W(string name,ushort type,uint options,IntPtr extra,out IntPtr records,IntPtr reserved);
 [DllImport("dnsapi.dll")]static extern void DnsFree(IntPtr p,int type);
 static void Main(){
  bool any=Socket.OSSupportsIPv4;
  var udp=new UdpClient(new IPEndPoint(IPAddress.Loopback,53));
  new Thread(delegate(){for(;;){var from=new IPEndPoint(IPAddress.Any,0);byte[] q;try{q=udp.Receive(ref from);}catch{return;}
   int at=12;var name="";while(q[at]!=0){name+=Encoding.ASCII.GetString(q,at+1,q[at])+".";at+=q[at]+1;}int type=q[at+2];
   if(name.StartsWith("silent"))continue;
   var a=new List<byte>(q.Take(at+5));a[2]=0x81;a[3]=0x80;a[8]=a[9]=a[10]=a[11]=0;
   if(name.StartsWith("missing"))a[3]=0x83;else if(name.StartsWith("fail"))a[3]=0x82;else if(name.StartsWith("refused"))a[3]=0x85;
   udp.Send(a.ToArray(),a.Count,from);}}){IsBackground=true}.Start();
  var tasks=new List<Task>();
  foreach(var kind in new[]{"missing","fail","refused","empty","silent"}){
   foreach(int space in new[]{0,12}){string k=kind;int s=space;tasks.Add(Task.Factory.StartNew(delegate{var w=Stopwatch.StartNew();IntPtr r;int c=GetAddrInfoExW(k+"-ex"+s+".probe.test",IntPtr.Zero,s,IntPtr.Zero,IntPtr.Zero,out r,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero,IntPtr.Zero);
    long ms=w.ElapsedMilliseconds;IntPtr rec;int cached=DnsQuery_W(k+"-ex"+s+".probe.test",1,0x10,IntPtr.Zero,out rec,IntPtr.Zero);if(rec!=IntPtr.Zero)DnsFree(rec,1);
    Console.WriteLine(k+" GetAddrInfoExW space "+s+" -> "+c+" after "+ms+" ms, then cache only -> "+cached);},TaskCreationOptions.LongRunning));}
   string kk=kind;
   tasks.Add(Task.Factory.StartNew(delegate{var w=Stopwatch.StartNew();try{Dns.GetHostAddresses(kk+"-net.probe.test");}catch(SocketException e){Console.WriteLine(kk+" GetHostAddresses -> "+e.ErrorCode+" after "+w.ElapsedMilliseconds);}},TaskCreationOptions.LongRunning));
   tasks.Add(Task.Factory.StartNew(delegate{var w=Stopwatch.StartNew();IntPtr rec;int c=DnsQuery_W(kk+"-dq.probe.test",1,0,IntPtr.Zero,out rec,IntPtr.Zero);if(rec!=IntPtr.Zero)DnsFree(rec,1);Console.WriteLine(kk+" DnsQuery_W -> "+c+" after "+w.ElapsedMilliseconds);},TaskCreationOptions.LongRunning));
  }
  Task.WaitAll(tasks.ToArray());
 }
}
'@
Set-Content -Path "$tmp\Dns.cs" -Value $code -Encoding utf8
& "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 "/out:$tmp\Dns.exe" "$tmp\Dns.cs"
Add-DnsClientNrptRule -Namespace ".probe.test" -NameServers "127.0.0.1"
try { & "$tmp\Dns.exe" | Sort-Object } finally { Get-DnsClientNrptRule | Where-Object { $_.Namespace -eq '.probe.test' } | Remove-DnsClientNrptRule -Force; Clear-DnsClientCache }
