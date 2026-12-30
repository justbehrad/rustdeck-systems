// Compiled only by pages.ps1. Opens every network tab in both languages and at two widths.
// It starts no connection test and changes nothing in Windows.
using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Net.NetworkInformation;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Controls.Primitives;
using System.Windows.Media;
using System.Windows.Media.Imaging;
using System.Windows.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 static void Must(bool ok,string what){if(!ok)throw new Exception(what);}
 FrameworkElement Page{get{return (FrameworkElement)mainScroll.Content;}}
 IEnumerable<D> Rows(){return A(data,"groups").Cast<D>().SelectMany(g=>A(g,"rows")).Cast<D>();}

 // The whole page, also below the fold.
 void Picture(string name){
  int w=(int)Math.Ceiling(Page.ActualWidth),h=(int)Math.Ceiling(Page.ActualHeight);
  var visual=new DrawingVisual();
  using(var dc=visual.RenderOpen()){
   dc.DrawRectangle(new SolidColorBrush(S(prefs,"theme")=="light"?Colors.White:Color.FromRgb(32,30,29)),null,new Rect(0,0,w,h));
   if(fa)dc.PushTransform(new ScaleTransform(-1,1,w/2.0,0));
   dc.DrawRectangle(new VisualBrush(Page){Stretch=Stretch.None,AlignmentX=AlignmentX.Left,AlignmentY=AlignmentY.Top},null,new Rect(0,0,w,h));
   if(fa)dc.Pop();
  }
  var target=new RenderTargetBitmap(w,h,96,96,PixelFormats.Pbgra32);target.Render(visual);
  var png=new PngBitmapEncoder();png.Frames.Add(BitmapFrame.Create(target));
  using(var output=File.Create(name+".png"))png.Save(output);
 }
 // Nothing may be cut off at the side. Text boxes scroll and the chart clips what is inside them.
 // The focus ring of a button is drawn 2 pixels around it, also at the edge of the page.
 const double Ring=3;
 void Fits(string name){
  root.UpdateLayout();
  var open=new Stack<DependencyObject>();open.Push(Page);
  while(open.Count>0){
   var o=open.Pop();var e=o as FrameworkElement;
   if(e!=null&&!e.IsVisible)continue;
   if(e!=null&&e!=Page&&e.ActualWidth>0){
    var box=e.TransformToAncestor(Page).TransformBounds(new Rect(e.RenderSize));
    Must(box.Left>=-Ring&&box.Right<=Page.ActualWidth+Ring,name+": "+e.GetType().Name+" ends outside the page, "+Math.Round(box.Left)+" to "+Math.Round(box.Right)+" of "+Math.Round(Page.ActualWidth));
   }
   if(o is TextBoxBase||o is Canvas)continue;
   for(int i=0;i<VisualTreeHelper.GetChildrenCount(o);i++)open.Push(VisualTreeHelper.GetChild(o,i));
  }
  Picture(name);
 }
 // Names, addresses and identifiers of this computer. None of them may be in a text made for sharing.
 static List<string> Private(){
  var list=new List<string>{Environment.MachineName,Environment.UserName};
  foreach(var a in NetworkInterface.GetAllNetworkInterfaces()){
   var ip=a.GetIPProperties();
   list.AddRange(new[]{a.Name,a.Description,a.Id.Trim('{','}'),ip.DnsSuffix,string.Join(":",a.GetPhysicalAddress().GetAddressBytes().Select(b=>b.ToString("X2")))});
   list.AddRange(ip.UnicastAddresses.Select(x=>x.Address.ToString()).Concat(ip.GatewayAddresses.Select(x=>x.Address.ToString())).Concat(ip.DnsAddresses.Select(x=>x.ToString())).Select(x=>x.Split('%')[0]));
  }
  return list.Where(x=>x!=null&&x.Length>3).Distinct().ToList();
 }
 void Smoke(){
  var steps=new Queue<Action>();int shared=0;
  ShowActivated=false;ShowInTaskbar=false;Height=800;Left=-30000;Top=10;WindowStartupLocation=WindowStartupLocation.Manual;
  Action<Action> then=a=>steps.Enqueue(a);
  then(()=>Send("pref:material","0"));
  foreach(string l in new[]{"en","fa"}){
   string language=l;
   then(()=>Send("pref:lang",language=="en"?"1":"2"));then(()=>Send("pref:theme",language=="en"?"2":"1"));
   then(()=>Send("nav:network"));then(()=>Must(fa==(language=="fa"),"Language did not change"));
   foreach(int w in new[]{1280,360}){
    int width=w;then(()=>Width=width);
    string[] tabs={"overview","adapters","traffic","tests","settings","health","calculator","subnet"};
    for(int n=0;n<tabs.Length;n++){
     int tab=n;string name=tabs[n]+"-"+language+"-"+width;
     then(()=>Send("net:"+tab));
     if(tab==3)then(()=>{internetPrompt=2;DrawInternetChecks(2,true);Must(internetRunning<0&&internetCancel==null,"A test started by itself");});
     if(tab==7)then(()=>Send("net:ip:split","{\"network\":\"2001:db8::/32\",\"prefix\":\"48\"}"));
     then(()=>Fits(name));
    }
    then(()=>Send("net:report"));
    then(()=>{
     string report=S(Rows().First(r=>S(r,"id")=="net-preview"),"sub");
     var found=Private().Where(x=>report.IndexOf(x,StringComparison.OrdinalIgnoreCase)>=0).ToList();
     Must(report.Length>200&&found.Count==0,"The report holds "+found.Count+" private texts");
     shared=Private().Count;Fits("report-"+language+"-"+width);
    });
   }
  }
  // Leaving and returning quickly must not leave a meter or a test behind.
  for(int n=0;n<3;n++)foreach(string a in new[]{"net:2","net:3","net:0"}){string action=a;then(()=>Send(action));}
  then(()=>Send("net:2"));
  then(()=>{
   D chart=A(data,"groups").Cast<D>().First(g=>S(g,"special")=="chart");
   if(B(chart,"online"))StartMeter(S(chart,"id"));
  });
  then(()=>Send("nav:home"));
  then(()=>Must(meterTimer==null&&!live&&internetCancel==null,"Something still runs after leaving the page"));
  foreach(string q in new[]{"jitter","split subnet","169.254","زیرشبکه","گزارش شبکه"}){string query=q;then(()=>{OpenSearch(query);});then(()=>{Must(results.Count>0,"Search found nothing for "+query);Dismiss();});}
  then(()=>{File.WriteAllText("passed.txt","Every network tab fits in both languages at 1280 and 360 px. The report was compared with "+shared+" private texts.");forceExit=true;Close();});
  var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(350)};
  timer.Tick+=delegate{
   if(waiting)return;
   Must(started&&error=="","Could not load the view. "+error);
   if(steps.Count==0){timer.Stop();return;}
   steps.Dequeue()();
  };timer.Start();
 }
}
}
