$ErrorActionPreference='Stop'
$test=Join-Path $env:RUNNER_TEMP ('nt-'+[guid]::NewGuid().ToString('N'));[void](New-Item $test -ItemType Directory)
$cs=@'
using System;using System.IO;using System.Text;using System.Collections.Generic;using System.Windows;using System.Windows.Controls;using System.Windows.Media;using System.Windows.Threading;using System.Windows.Automation;
namespace RustDeck {
public partial class View {
 readonly StringBuilder log=new StringBuilder();
 static IEnumerable<DependencyObject> Tree(DependencyObject o){yield return o;for(int i=0;i<VisualTreeHelper.GetChildrenCount(o);i++)foreach(var c in Tree(VisualTreeHelper.GetChild(o,i)))yield return c;}
 string ById(string id){foreach(var o in Tree(root)){var t=o as TextBlock;if(t!=null&&AutomationProperties.GetAutomationId(t)==id)return t.IsVisible?t.Text:"(hidden)";}return "(none)";}
 void Put(string tag,string text){((TextBox)tags[tag]).Text=text;}
 void Overflow(string name){
  root.UpdateLayout();int n=0;
  foreach(var o in Tree(root)){var e=o as FrameworkElement;if(e==null||!e.IsVisible||!(e is Button||e is TextBox||e is TextBlock))continue;
   var tag=e.Tag as string;var scroll=(DependencyObject)e;while(scroll!=null&&!(scroll is ScrollViewer&&((ScrollViewer)scroll).PanningMode==PanningMode.VerticalOnly))scroll=VisualTreeHelper.GetParent(scroll);
   if(scroll==null)continue;var s=(ScrollViewer)scroll;var r=e.TransformToAncestor(s).TransformBounds(new Rect(0,0,e.ActualWidth,e.ActualHeight));
   if(r.Right>s.ActualWidth+1||r.Left<-1){n++;if(n<4)log.AppendLine("  outside: "+e.GetType().Name+" "+tag+" "+(e is TextBlock?((TextBlock)e).Text:"")+" "+(int)r.Left+".."+(int)r.Right+" of "+(int)s.ActualWidth);}}
  log.AppendLine(name+" width "+(int)ActualWidth+" outside="+n);
 }
 void Card(string name){
  var g=anchors.ContainsKey("subnet-result")?anchors["subnet-result"]:null;var text=new List<string>();
  if(g!=null)foreach(var o in Tree(g)){var t=o as TextBlock;if(t!=null&&t.IsVisible&&t.FontFamily!=glyphFont&&t.Text!="")text.Add(t.Text);var b=o as TextBox;if(b!=null)text.Add("["+b.Text.Replace("\r\n",",")+"]");}
  var s=String.Join(" | ",text);log.AppendLine(name+": "+(g==null?"NO RESULT":s.Length>330?s.Substring(0,330):s));
 }
 void Smoke(){
  var tests=new Queue<Action>();ShowActivated=false;ShowInTaskbar=false;Width=1100;Height=900;Left=-30000;Top=10;WindowStartupLocation=WindowStartupLocation.Manual;
  tests.Enqueue(()=>Send("pref:lang","0"));
  tests.Enqueue(()=>Send("net:7"));
  tests.Enqueue(()=>Send("net:subnet","192.0.2.42 255.255.255.224"));
  tests.Enqueue(()=>{Card("calc");Put("subnet-input","192.0.2.1/24");Card("edited");Put("subnet-input","192.0.2.42 255.255.255.224");});
  tests.Enqueue(()=>Send("net:ip:mode","split"));
  tests.Enqueue(()=>{Put("ip-split-network","2001:db8::/32");Put("ip-split-prefix","48");((Button)tags["ip-go"]).RaiseEvent(new RoutedEventArgs(System.Windows.Controls.Primitives.ButtonBase.ClickEvent));});
  tests.Enqueue(()=>Card("split"));
  tests.Enqueue(()=>Send("net:ip:summarize","192.0.2.0/25\n192.0.2.128/25"));
  tests.Enqueue(()=>Card("summarize"));
  tests.Enqueue(()=>Send("net:ip:contains","{\"a\":\"192.0.2.0/24\",\"b\":\"192.0.2.9\"}"));
  tests.Enqueue(()=>Card("contains"));
  tests.Enqueue(()=>Send("net:ip:range","{\"first\":\"192.0.2.9\",\"last\":\"192.0.2.1\"}"));
  tests.Enqueue(()=>log.AppendLine("range error shown, result anchor="+anchors.ContainsKey("subnet-result")));
  tests.Enqueue(()=>Send("net:ip:mask","/27"));
  tests.Enqueue(()=>Card("mask"));
  tests.Enqueue(()=>Send("net:6"));
  tests.Enqueue(()=>{Put("network.plan.size0","1");Put("network.plan.rate0","100");Put("network.plan.cap","300");log.AppendLine("down: "+ById("network.plan.result0"));log.AppendLine("up: "+ById("network.plan.result1"));log.AppendLine("cap: "+ById("network.plan.allowance"));});
  tests.Enqueue(()=>Send("pref:lang","1"));
  tests.Enqueue(()=>{Width=360;});
  tests.Enqueue(()=>{});
  tests.Enqueue(()=>{log.AppendLine("fa down: "+ById("network.plan.result0"));Overflow("planner fa");});
  tests.Enqueue(()=>Send("net:7"));
  tests.Enqueue(()=>Send("net:subnet","2001:db8::1/64"));
  tests.Enqueue(()=>{Card("fa calc");Overflow("subnet fa");});
  tests.Enqueue(()=>{File.WriteAllText("passed.txt",log.ToString());forceExit=true;Close();});
  var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(350)};
  timer.Tick+=delegate{
   if(waiting)return;
   if(tests.Count==0){timer.Stop();return;}
   try{if(error!="")log.AppendLine("view error: "+error);tests.Dequeue()();}
   catch(Exception e){log.AppendLine("EXCEPTION "+e.Message);File.WriteAllText("passed.txt",log.ToString());forceExit=true;Close();}
  };timer.Start();
 }
}
}
'@
[IO.File]::WriteAllText("$test\Smoke.cs",$cs,[Text.UTF8Encoding]::new($true))
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
$code=(Get-ChildItem crates/desktop/view/*.cs).FullName
$res=(Get-ChildItem crates/desktop/view/*.xaml -ErrorAction SilentlyContinue)|ForEach-Object{"/resource:$($_.FullName),$($_.Name)"}
& "$clr/csc.exe" /nologo /target:library /platform:x64 /codepage:65001 /define:ACCEPTANCE /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs @res "/out:$test\RustDeck.View.dll" @code "$test\Smoke.cs"
if($LASTEXITCODE){throw 'smoke build failed'}
Copy-Item target/release/rustdeck.exe $test; Copy-Item assets/fonts $test -Recurse
$env:LOCALAPPDATA=$test
$p=Start-Process -FilePath "$test/rustdeck.exe" -WorkingDirectory $test -PassThru
if(!$p.WaitForExit(100000)){"timeout";Stop-Process -Id $p.Id}
foreach($f in 'failure.txt','passed.txt'){if(Test-Path "$test/$f"){Get-Content "$test/$f" -Encoding UTF8}}
