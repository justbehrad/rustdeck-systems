using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 const int ResourceLimit=60;
 readonly List<double> cpuTrail=new List<double>(),ramTrail=new List<double>();
 DispatcherTimer resourceTimer;
 bool pausedResources,resourcePending,resourceBaseline;
 int resourceEpoch;
 TextBlock cpuNow,ramNow,cpuInfo,ramInfo,resourceStatus;
 Button resourcePause;
 Canvas cpuPlot,ramPlot;
 D resourceLast;

 void StopResources(){
  if(resourceTimer==null)return;
  resourceTimer.Stop();resourceTimer=null;resourceEpoch++;
  resourcePending=pausedResources=false;
  cpuTrail.Clear();ramTrail.Clear();resourceLast=null;
  cpuPlot=ramPlot=null;resourcePause=null;cpuNow=ramNow=cpuInfo=ramInfo=resourceStatus=null;
 }
 void SyncResources(){
  if(resourceTimer==null||quitting)return;
  bool run=IsVisible&&WindowState!=WindowState.Minimized&&!pausedResources;
  if(run==resourceTimer.IsEnabled)return;
  resourceEpoch++;resourcePending=false;resourceBaseline=true;
  if(run){resourceTimer.Start();ReadResources();}
  else resourceTimer.Stop();
 }
 void ReadResources(){
  if(resourcePending||quitting||resourceTimer==null||!resourceTimer.IsEnabled)return;
  int ticket=resourceEpoch;
  bool reset=resourceBaseline;
  resourcePending=true;
  work.Add(delegate{
   D result;
   try{result=Call(new{a="resources",reset=reset});}
   catch(Exception){result=null;}
   Dispatcher.BeginInvoke(new Action(delegate{
    if(quitting||ticket!=resourceEpoch)return;
    resourcePending=false;
    long total,available;
    if(!long.TryParse(S(result,"memoryTotalBytes"),out total)||total<=0||
       !long.TryParse(S(result,"memoryAvailableBytes"),out available)||available<0||available>total){
     resourceBaseline=true;pausedResources=true;SyncResources();RefreshResources();
     resourceStatus.Text=T("System counters unavailable. Resume to retry.","شمارنده‌های سیستم در دسترس نیستند. برای تلاش دوباره، ادامه را بزنید.");
     return;
    }
    resourceBaseline=false;resourceLast=result;
    double busy;
    if(double.TryParse(S(result,"cpuPercent"),out busy))AppendResource(cpuTrail,busy);
    AppendResource(ramTrail,100.0*(total-available)/total);
    RefreshResources();
   }));
  });
 }
 static void AppendResource(List<double> values,double point){
  if(values.Count==ResourceLimit)values.RemoveAt(0);
  values.Add(point);
 }
 void DrawResource(Canvas chart,List<double> points,string role){
  chart.Children.Clear();
  double w=chart.ActualWidth,h=chart.Height-4;
  if(w<2)return;
  for(int k=0;k<=4;k++){
   double y=2+k*h/4;
   chart.Children.Add(new Line{X1=0,Y1=y,X2=w,Y2=y,Stroke=C("line"),SnapsToDevicePixels=true});
  }
  if(points.Count==0)return;
  var path=new PointCollection();
  for(int i=0;i<points.Count;i++)
   path.Add(new Point(4+(w-8)*i/(ResourceLimit-1),2+h*(1-points[i]/100)));
  Point last=path[path.Count-1];
  if(path.Count>1){
   var area=path.Clone();area.Add(new Point(last.X,h+2));area.Add(new Point(4,h+2));
   var tone=((SolidColorBrush)C(role)).Color;
   var fill=new LinearGradientBrush(Color.FromArgb(86,tone.R,tone.G,tone.B),Color.FromArgb(6,tone.R,tone.G,tone.B),90);
   if(!SystemParameters.HighContrast)chart.Children.Add(new Polygon{Points=area,Fill=fill});
   chart.Children.Add(new Polyline{Points=path,Stroke=C(role),StrokeThickness=2,StrokeLineJoin=PenLineJoin.Round});
  }
  var mark=new Ellipse{Width=7,Height=7,Fill=C(role)};
  Canvas.SetLeft(mark,last.X-3.5);Canvas.SetTop(mark,last.Y-3.5);chart.Children.Add(mark);
 }
 Border ResourceChart(string title,string role,List<double> values,out Canvas plotArea,out TextBlock value,out TextBlock detail){
  var box=new StackPanel();
  var bar=new DockPanel();
  value=Txt("—",24,role,true);Docked(bar,value,Dock.Right);
  bar.Children.Add(Txt(title,16,"ink",true));box.Children.Add(bar);
  var chart=new Canvas{Height=90,Margin=new Thickness(0,12,0,10),ClipToBounds=true,FlowDirection=FlowDirection.LeftToRight};
  chart.SizeChanged+=delegate{DrawResource(chart,values,role);};
  plotArea=chart;box.Children.Add(chart);
  detail=Txt("",13,"muted");box.Children.Add(detail);
  return NetworkFrame(box);
 }
 string PercentResource(double v){return DisplayCount(v,"0.0")+"%";}
 string RamSize(double bytes){return DisplayCount(bytes/1073741824,"0.00")+" GiB";}
 void RefreshResources(){
  string label=pausedResources?T("Resume","ادامه"):T("Pause","مکث");
  resourcePause.Content=Txt(label,14,"ink",true);AutomationProperties.SetName(resourcePause,label);
  cpuNow.Text=cpuTrail.Count==0?"—":PercentResource(cpuTrail.Last());
  cpuInfo.Text=cpuTrail.Count==0?T("Waiting for two CPU readings","در انتظار دو نمونهٔ پردازنده"):
    T("Average  ","میانگین  ")+PercentResource(cpuTrail.Average())+T("    ·    Peak  ","    ·    اوج  ")+PercentResource(cpuTrail.Max());
  string status=pausedResources?T("Paused","متوقف"):T("Live","زنده");
  if(resourceLast!=null){
   double total=Convert.ToDouble(resourceLast["memoryTotalBytes"]),free=Convert.ToDouble(resourceLast["memoryAvailableBytes"]);
   ramNow.Text=PercentResource(ramTrail.Last());
   ramInfo.Text=RamSize(total-free)+T(" used of "," مصرف از ")+RamSize(total)+T("    ·    Available  ","    ·    در دسترس  ")+RamSize(free);
   var up=TimeSpan.FromSeconds(Convert.ToDouble(resourceLast["uptimeSeconds"]));
   status+=T("    ·    Uptime  ","    ·    زمان روشن بودن  ")+FieldDigits(up.ToString(@"d\.hh\:mm\:ss"));
  }
  resourceStatus.Text=status;
  DrawResource(cpuPlot,cpuTrail,"accent");DrawResource(ramPlot,ramTrail,"ok");
 }
 void PauseResources(){pausedResources=!pausedResources;SyncResources();RefreshResources();}
 UIElement ResourcePanel(){
  var box=new StackPanel();
  var bar=new WrapPanel{Margin=new Thickness(0,12,0,0)};
  resourcePause=ButtonFor(Spec("",T("Pause","مکث")));
  resourcePause.Click+=delegate{PauseResources();};
  FieldName(resourcePause,T("Pause or resume monitoring","توقف یا ادامهٔ پایش"),"performance.pause");
  tags["performance.pause"]=resourcePause;
  bar.Children.Add(resourcePause);
  resourceStatus=Txt("",13,"muted");resourceStatus.Margin=new Thickness(12,6,0,6);bar.Children.Add(resourceStatus);
  box.Children.Add(bar);
  box.Children.Add(ResourceChart(T("Processor","پردازنده"),"accent",cpuTrail,out cpuPlot,out cpuNow,out cpuInfo));
  box.Children.Add(ResourceChart(T("Physical memory","حافظهٔ فیزیکی"),"ok",ramTrail,out ramPlot,out ramNow,out ramInfo));
  var note=Txt(T("0–100%  ·  Last 60 samples, one per second. Leaving this page clears the charts.",
   "۰ تا ۱۰۰ درصد  ·  ۶۰ نمونهٔ آخر، هر ثانیه یک بار. با خروج از این صفحه نمودارها پاک می‌شوند."),12,"muted");
  note.Margin=new Thickness(0,14,0,0);box.Children.Add(note);
  if(resourceTimer==null){
   resourceTimer=new DispatcherTimer{Interval=TimeSpan.FromSeconds(1)};
   resourceTimer.Tick+=delegate{ReadResources();};
  }
  RefreshResources();SyncResources();
  return box;
 }
}
}
