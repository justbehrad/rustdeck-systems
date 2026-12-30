// Compiled only by capture.ps1. Exercise real application views without using Apply.
using System;
using System.IO;
using System.Windows;
using System.Windows.Threading;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Collections.Generic;
namespace RustDeck {
public partial class View {
 void Capture(string name){
  root.UpdateLayout();
  var target=new RenderTargetBitmap((int)root.ActualWidth,(int)root.ActualHeight,96,96,PixelFormats.Pbgra32);
  target.Render(root);var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(target));
  using(var output=File.Create(name+".png"))png.Save(output);
 }
 void Smoke(){
  var tests=new Queue<Action>();ShowActivated=false;ShowInTaskbar=false;
  Width=1280;Height=800;Left=-30000;Top=10;WindowStartupLocation=WindowStartupLocation.Manual;
  tests.Enqueue(()=>Send("pref:material","0"));
  tests.Enqueue(()=>Send("pref:lang","1"));
  tests.Enqueue(()=>Send("pref:theme","2"));
  tests.Enqueue(()=>Capture("home"));
  tests.Enqueue(()=>Width=600);
  tests.Enqueue(()=>ToggleSidebar());
  tests.Enqueue(()=>{
   if(!drawer||sideText.Count==0||sideText[0].Visibility!=Visibility.Visible||pane.IsEnabled)throw new Exception("Narrow navigation did not expand");
   ToggleSidebar();
  });
  tests.Enqueue(()=>{
   if(drawer||sideText[0].Visibility!=Visibility.Collapsed||!pane.IsEnabled)throw new Exception("Narrow navigation did not collapse");
   Width=1280;
  });
  tests.Enqueue(()=>Send("nav:audio"));
  tests.Enqueue(()=>{
   if(!anchors.ContainsKey("microphone.volume")||!anchors.ContainsKey("microphone.mute")||!anchors.ContainsKey("inputs"))throw new Exception("Capture controls missing");
   Send("inputs");
  });
  tests.Enqueue(()=>{
   if(!anchors.ContainsKey("input-0")&&!anchors.ContainsKey("inputs-empty")&&!anchors.ContainsKey("inputs-error"))throw new Exception("Input inspection missing");
   Send("inputs");
  });
  tests.Enqueue(()=>{if(anchors.ContainsKey("input-0")||anchors.ContainsKey("inputs-empty")||anchors.ContainsKey("inputs-error"))throw new Exception("Input details still visible");});
  tests.Enqueue(()=>Send("nav:diagnostics"));
  tests.Enqueue(()=>Send("hist:issues"));
  tests.Enqueue(()=>{
   if(!new System.Web.Script.Serialization.JavaScriptSerializer().Serialize(data).Contains("Show all"))throw new Exception("Diagnostics filter did not change");
   Send("hist:issues");
  });
  tests.Enqueue(()=>Send("nav:home"));
  tests.Enqueue(()=>Send("pref:opening","3"));
  tests.Enqueue(()=>{if(S(prefs,"opening")!="network")throw new Exception("Startup choice missing");});
  tests.Enqueue(()=>Send("pref:opening","0"));
  tests.Enqueue(()=>Send("nav:about"));
  tests.Enqueue(()=>{
   var json=new System.Web.Script.Serialization.JavaScriptSerializer().Serialize(data);
   if(!anchors.ContainsKey("credits")||!json.Contains("Behrad Ghasemi")||!json.Contains("ParsaESC")||!json.Contains("Danyal"))throw new Exception("About credits missing");
   Capture("about");
  });
  tests.Enqueue(()=>Send("nav:resources"));
  for(int j=0;j<10;j++)tests.Enqueue(()=>{});
  tests.Enqueue(()=>{
   if(cpuTrail.Count<1||ramTrail.Count<2||resourceTimer==null)throw new Exception("Missing resource samples");
   Capture("performance");PauseResources();
   if(resourceTimer.IsEnabled)throw new Exception("Pause failed");
   var samples=new List<double>();
   for(int j=0;j<90;j++)AppendResource(samples,j);
   if(samples.Count!=60||samples[0]!=30)throw new Exception("Resource history limit");
   PauseResources();
  });
  tests.Enqueue(()=>Send("nav:controls"));
  tests.Enqueue(()=>{
   if(resourceTimer!=null||cpuTrail.Count!=0||ramTrail.Count!=0)throw new Exception("Resource timer leaked");
   if(S(data,"page")!="controls" || !anchors.ContainsKey("mouse.speed") || !anchors.ContainsKey("system.beep") || !anchors.ContainsKey("accessibility.caretWidth"))throw new Exception("Direct control missing");
   Capture("all-controls");
  });
  tests.Enqueue(()=>Send("controlFilter","1"));
  tests.Enqueue(()=>{if(anchors.ContainsKey("audio.volume") || !anchors.ContainsKey("mouse.speed"))throw new Exception("Control filter failed");});
  tests.Enqueue(()=>Send("controlFilter","0"));
  tests.Enqueue(()=>{
   var input=FindFirst<System.Windows.Controls.TextBox>(tags["set:effects.menuDelay"]);
   if(input==null)throw new Exception("Menu delay input missing");
   Send("set:effects.menuDelay",ReadFieldDigits(input.Text)=="175"?"176":"175");
  });
  tests.Enqueue(()=>Send("review"));
  tests.Enqueue(()=>{if(!B(data,"review"))throw new Exception("Expanded setting not reviewable");});
  tests.Enqueue(()=>Send("discard"));
  tests.Enqueue(()=>Send("nav:network"));
  tests.Enqueue(()=>Capture("network"));
  tests.Enqueue(()=>Send("net:1"));
  tests.Enqueue(()=>Send("net:2"));
  tests.Enqueue(()=>{if(plot==null)throw new Exception("Traffic panel missing");foreach(Dictionary<string,object> g in A(data,"groups"))if(S(g,"special")=="chart")StartMeter(S(g,"id"));});
  for(int j=0;j<6;j++)tests.Enqueue(()=>{});tests.Enqueue(()=>Send("net:3"));
  tests.Enqueue(()=>Capture("connection-tests"));
  tests.Enqueue(()=>Send("net:5"));
  tests.Enqueue(()=>Capture("health"));
  tests.Enqueue(()=>Send("net:6"));
  tests.Enqueue(()=>Capture("calculator"));
  tests.Enqueue(()=>Send("net:7"));
  tests.Enqueue(()=>Send("net:subnet","192.0.2.42/24"));
  tests.Enqueue(()=>{if(!anchors.ContainsKey("subnet-result"))throw new Exception("Subnet results missing");Capture("subnet");});
  tests.Enqueue(()=>Send("net:4"));
  tests.Enqueue(()=>{if(!anchors.ContainsKey("proxy.autoDetect")||!anchors.ContainsKey("proxy.server")||!anchors.ContainsKey("proxy.script"))throw new Exception("Network control missing");});
  tests.Enqueue(()=>Send("nav:home"));
  tests.Enqueue(()=>Send("template:0"));
  tests.Enqueue(()=>Send("nav:devices"));
  tests.Enqueue(()=>Capture("mouse-review"));
  foreach(int w in new[]{1180,1179,656,655,480,360,1280}){
   int width=w;tests.Enqueue(()=>Width=width);tests.Enqueue(()=>Capture("width-"+width));
  }
  tests.Enqueue(()=>Send("discard"));
  tests.Enqueue(()=>Send("nav:profiles"));
  tests.Enqueue(()=>Capture("profiles"));
  tests.Enqueue(()=>Send("hist:run:qa-conflict"));
  tests.Enqueue(()=>Capture("history-conflict"));
  tests.Enqueue(()=>Send("ed:new"));
  tests.Enqueue(()=>Send("ed:name","QA"));
  tests.Enqueue(()=>Send("ed:add:mouse.speed"));
  tests.Enqueue(()=>Send("ed:save"));
  tests.Enqueue(()=>{if(!anchors.ContainsKey("profile0"))throw new Exception("Profile save failed");});
  tests.Enqueue(()=>Send("defaults:select","1"));
  tests.Enqueue(()=>Send("nav:home"));
  tests.Enqueue(()=>{if(!anchors.ContainsKey("my-defaults")||S(prefs,"defaults")!="QA")throw new Exception("Default not on Home");});
  tests.Enqueue(()=>Send("defaults:review"));
  tests.Enqueue(()=>Send("discard"));
  tests.Enqueue(()=>Send("nav:profiles"));
  tests.Enqueue(()=>Send("ed:edit:0"));
  tests.Enqueue(()=>Send("ed:name","QA 1"));
  tests.Enqueue(()=>Send("ed:save"));
  tests.Enqueue(()=>{if(S(prefs,"defaults")!="QA 1")throw new Exception("Rename lost default");});
  tests.Enqueue(()=>Send("ed:new"));
  tests.Enqueue(()=>Send("ed:name","QA 2"));
  tests.Enqueue(()=>Send("ed:add:keyboard.rate"));
  tests.Enqueue(()=>Send("ed:save"));
  tests.Enqueue(()=>Send("ed:compare"));
  tests.Enqueue(()=>{
   if(S(data,"page")!="compare"||!anchors.ContainsKey("compare-item-0"))throw new Exception("Comparison missing");
   Capture("compare");
  });
  tests.Enqueue(()=>Send("ed:compare:swap"));
  tests.Enqueue(()=>Send("ed:compare:differences","true"));
  tests.Enqueue(()=>Send("nav:profiles"));
  tests.Enqueue(()=>Send("delete:1"));
  foreach(string id in new[]{"history","automations","system","display","audio","network","personalization","apps","accounts","language","gaming","accessibility","privacy","updates","diagnostics","preferences","home"}){
   string route=id;tests.Enqueue(()=>Send("nav:"+route));tests.Enqueue(()=>{if(S(data,"page")!=route)throw new Exception("Navigation failed "+route);});
  }
  tests.Enqueue(()=>Send("delete:0"));
  tests.Enqueue(()=>{if(S(prefs,"defaults")!="")throw new Exception("Deleted profile still default");});
  tests.Enqueue(()=>Send("pref:theme","1"));
  tests.Enqueue(()=>Capture("light"));
  tests.Enqueue(()=>Send("pref:lang","2"));
  tests.Enqueue(()=>Capture("home-fa-light"));
  tests.Enqueue(()=>Send("pref:theme","2"));
  tests.Enqueue(()=>Capture("home-fa-dark"));
  tests.Enqueue(()=>Send("nav:network"));
  for(int j=0;j<6;j++)tests.Enqueue(()=>{});tests.Enqueue(()=>Send("net:3"));
  tests.Enqueue(()=>Capture("internet-fa"));
  tests.Enqueue(()=>Send("net:7"));
  tests.Enqueue(()=>Send("net:subnet","2001:db8::1/64"));
  tests.Enqueue(()=>{if(!anchors.ContainsKey("subnet-result"))throw new Exception("IPv6 results missing");Capture("subnet-fa");});
  tests.Enqueue(()=>Send("nav:about"));
  tests.Enqueue(()=>Capture("about-fa"));
  tests.Enqueue(()=>Send("nav:home"));
  tests.Enqueue(()=>OpenSearch("ماوس"));
  tests.Enqueue(()=>{if(results.Count==0||searchStatus==null||searchStatus.Text.Length==0)throw new Exception("No Persian search hits");Capture("search-fa");});
  tests.Enqueue(()=>Dismiss());
  tests.Enqueue(()=>{File.WriteAllText("passed.txt","Completed");forceExit=true;Close();});
  var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(270)};
  timer.Tick+=delegate{
   if(waiting)return;
   if(!started||error!="")throw new Exception("Could not load view. "+error);
   if(tests.Count==0){timer.Stop();return;}
   File.AppendAllText("steps.log",tests.Count+" "+S(data,"page")+Environment.NewLine);
   tests.Dequeue()();
  };timer.Start();
 }
}
}

