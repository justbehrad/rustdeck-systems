using System;
using System.Collections.Generic;
using System.Linq;
using System.Diagnostics;
using System.Globalization;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 DispatcherTimer meter;
 int meterEpoch;
 bool live,reading,showBytes,meterFailed;
 string meterId;
 long previousRx,previousTx,previousTick;
 int windowSamples=60,budgetMb;
 double activeSeconds,downloadBytes,uploadBytes,peakDownload,peakUpload;
 // No IP addresses, adapter labels or absolute timestamps belong in the sample log.
 sealed class MeterPoint {
  public double Seconds,Duration,Download,Upload;
 }
 readonly List<MeterPoint> historyPoints=new List<MeterPoint>();
 TextBlock rxValue,txValue,rxDetails,txDetails,usageSummary,budgetNotice,meterNote;
 Canvas plot;
 Border budgetBar;
 Grid budgetTrack;
 Button monitorButton,copySamples,resetSamples;
 void StopMeter(){
  live=reading=false;meterEpoch++;if(meter!=null)meter.Stop();meter=null;
 }
 void ClearSamples(){
  previousTick=0;historyPoints.Clear();meterFailed=false;
  activeSeconds=downloadBytes=uploadBytes=peakDownload=peakUpload=0;
 }
 string DisplayCount(double n,string format){
  return FieldDigits(n.ToString(format,CultureInfo.InvariantCulture));
 }
 string DisplayRate(double mbps){
  return DisplayCount(showBytes?mbps/8:mbps,"0.000")+(showBytes?" MB/s":" Mbps");
 }
 string DisplayBytes(double bytes){
  if(bytes>=1e9)return DisplayCount(bytes/1e9,"0.00")+" GB";
  if(bytes>=1e6)return DisplayCount(bytes/1e6,"0.00")+" MB";
  if(bytes>=1e3)return DisplayCount(bytes/1e3,"0.00")+" kB";
  return DisplayCount(bytes,"0")+" B";
 }
 void DrawPlot(){
  if(plot==null||plot.ActualWidth<1)return;
  var w=plot.ActualWidth;var h=plot.ActualHeight;plot.Children.Clear();
  int start=Math.Max(0,historyPoints.Count-windowSamples);
  double max=.01;
  for(int i=start;i<historyPoints.Count;i++){
   var v=historyPoints[i];max=Math.Max(max,Math.Max(v.Download,v.Upload)*1.14);
  }
  var guide=Alpha("muted",.15);
  for(int n=0;n<5;n++)plot.Children.Add(new Line{X1=0,X2=w,Y1=h*n/4,Y2=h*n/4,Stroke=guide});
  if(historyPoints.Count==0)return;
  Action<bool,string> render=(download,role)=>{
   var points=new PointCollection(historyPoints.Count-start);
   for(int i=start;i<historyPoints.Count;i++){
    var v=historyPoints[i];double rate=download?v.Download:v.Upload;
    points.Add(new Point(w*(windowSamples-historyPoints.Count+i)/(windowSamples-1.0),h-h*rate/max));
   }
   var area=new Polygon{Fill=Alpha(role,.09),Points=points.Clone()};
   area.Points.Add(new Point(w,h));area.Points.Add(new Point(points[0].X,h));
   var line=new Polyline{Stroke=C(role),StrokeThickness=2,StrokeLineJoin=PenLineJoin.Round,Points=points};
   if(!download)line.StrokeDashArray=new DoubleCollection{4,2};
   plot.Children.Add(area);plot.Children.Add(line);
   var dot=new Ellipse{Width=7,Height=7,Fill=C(role)};
   Canvas.SetLeft(dot,w-7);Canvas.SetTop(dot,Math.Min(h-7,points[points.Count-1].Y-3.5));plot.Children.Add(dot);
  };
  render(true,"accent");render(false,"ok");
 }
 void RefreshBudget(){
  double used=downloadBytes+uploadBytes;
  double ratio=budgetMb==0?0:used/(budgetMb*1e6);
  budgetTrack.Visibility=budgetMb==0?Visibility.Collapsed:Visibility.Visible;
  budgetBar.Width=Math.Max(0,budgetTrack.ActualWidth*Math.Min(1,ratio));
  budgetBar.Background=C(ratio>=1?"warning":"accent");
  budgetNotice.Foreground=C(ratio>=1?"warning":"muted");
  budgetNotice.Text=budgetMb==0?T("Choose a usage warning for this session. Traffic is never blocked.","برای این جلسه هشدار مصرف انتخاب کنید. ترافیک مسدود نمی‌شود."):
   ratio>=1?T("Budget reached. Traffic continues.","به سقف مصرف رسیدید. ترافیک ادامه دارد."):
   DisplayBytes(budgetMb*1e6-used)+T(" remaining. Warning only."," باقی مانده است. فقط هشدار می‌دهد.");
 }
 void RefreshMeter(){
  var last=historyPoints.LastOrDefault();
  rxValue.Text=last==null?"—":DisplayRate(last.Download);
  txValue.Text=last==null?"—":DisplayRate(last.Upload);
  Func<double,double,string> details=(bytes,peak)=>activeSeconds<=0?"—":DisplayBytes(bytes)+"\n"+
   T("Avg ","میانگین ")+DisplayRate(8e-6*bytes/activeSeconds)+"  ·  "+T("Peak ","اوج ")+DisplayRate(peak);
  rxDetails.Text=details(downloadBytes,peakDownload);
  txDetails.Text=details(uploadBytes,peakUpload);
  usageSummary.Text=T("Session total  ","مجموع جلسه  ")+DisplayBytes(downloadBytes+uploadBytes)+"  ·  "+
   DisplayCount(activeSeconds,"0")+T(" s measured"," ثانیه پایش");
  string label=live?T("Pause","مکث"):meterFailed?T("Retry","تلاش مجدد"):last==null?T("Start monitoring","شروع پایش"):T("Resume","ادامه");
  if(label!=AutomationProperties.GetName(monitorButton)){
   monitorButton.Content=Txt(label,14,"onAccent",true);AutomationProperties.SetName(monitorButton,label);
  }
  meterNote.Text=meterFailed?T("Counter unavailable. Refresh the adapter or try again.","شمارنده در دسترس نیست. آداپتور را تازه‌خوانی یا دوباره تلاش کنید."):
   live?T("Sampling while visible","پایش هنگام نمایش"):last==null?T("Ready","آماده"):T("Paused · last sample shown","متوقف · آخرین نمونه");
  meterNote.Foreground=C(meterFailed?"warning":live?"ok":"muted");
  copySamples.IsEnabled=resetSamples.IsEnabled=last!=null;
  RefreshBudget();DrawPlot();
 }
 void CopySamples(){
  var csv=new System.Text.StringBuilder("session_seconds,interval_seconds,download_mbps,upload_mbps\r\n");
  foreach(var point in historyPoints.Skip(Math.Max(0,historyPoints.Count-windowSamples)))
   csv.AppendFormat(CultureInfo.InvariantCulture,"{0:F3},{1:F3},{2:F6},{3:F6}\r\n",point.Seconds,point.Duration,point.Download,point.Upload);
  try{
   Clipboard.SetText(csv.ToString());
   Alert(T("Visible samples copied as CSV without network identifiers.","نمونه‌های نمایش‌داده‌شده بدون شناسهٔ شبکه در قالب CSV کپی شدند."));
  }catch(System.Runtime.InteropServices.ExternalException){
   Alert(T("Clipboard is busy. Try again.","کلیپ‌بورد مشغول است. دوباره تلاش کنید."));
  }
 }
 void Sample(){
  if(reading||!live||quitting)return;
  if(WindowState==WindowState.Minimized||!IsVisible){previousTick=0;return;}
  string id=meterId;int gen=meterEpoch;reading=true;
  work.Add(delegate{
   D result;
   try{result=Call(new{a="counters",v=id});}
   catch(Exception){result=null;}
   long now=Stopwatch.GetTimestamp();
   Dispatcher.BeginInvoke(new Action(delegate{
    if(quitting||gen!=meterEpoch||!live)return;
    reading=false;
    long rx,tx;
    if(!long.TryParse(S(result,"rx"),out rx)||!long.TryParse(S(result,"tx"),out tx)){
     StopMeter();meterFailed=true;RefreshMeter();return;
    }
    // Skip a baseline after resume, counter reset, sleep or a long worker stall.
    double seconds=(now-previousTick)/(double)Stopwatch.Frequency;
    if(previousTick>0&&seconds>0&&seconds<=4&&rx>=previousRx&&tx>=previousTx){
     long down=rx-previousRx,up=tx-previousTx;
     activeSeconds+=seconds;downloadBytes+=down;uploadBytes+=up;
     var point=new MeterPoint{Seconds=activeSeconds,Duration=seconds,Download=down*8e-6/seconds,Upload=up*8e-6/seconds};
     peakDownload=Math.Max(peakDownload,point.Download);peakUpload=Math.Max(peakUpload,point.Upload);
     if(historyPoints.Count==300)historyPoints.RemoveAt(0);
     historyPoints.Add(point);
     RefreshMeter();
    }
    previousRx=rx;previousTx=tx;previousTick=now;
   }));
  });
 }
 void StartMeter(string id){
  StopMeter();if(meterId!=id)ClearSamples();meterId=id;live=true;previousTick=0;meterFailed=false;
  meter=new DispatcherTimer{Interval=TimeSpan.FromSeconds(1)};meter.Tick+=delegate{Sample();};meter.Start();Sample();
 }
 FrameworkElement Traffic(D g){
  string id=S(g,"id");
  if(id!=meterId){StopMeter();ClearSamples();meterId=id;}
  if(!B(g,"online"))StopMeter();
  var panel=new StackPanel();
  var top=new WrapPanel();
  monitorButton=CheckButton(T("Start monitoring","شروع پایش"),"meter",delegate{
    if(live)StopMeter();else StartMeter(id);RefreshMeter();
  },true);
  monitorButton.IsEnabled=B(g,"online");
  resetSamples=CheckButton(T("Reset","بازنشانی"),"reset",delegate{
   bool restart=live;StopMeter();ClearSamples();if(restart)StartMeter(id);RefreshMeter();
  });
  copySamples=CheckButton(T("Copy CSV","کپی CSV"),"csv",CopySamples);
  meterNote=Txt("",12,"muted");meterNote.Margin=new Thickness(10,0,0,0);
  top.Children.Add(monitorButton);top.Children.Add(resetSamples);top.Children.Add(copySamples);top.Children.Add(meterNote);panel.Children.Add(top);
  var legend=new WrapPanel{Margin=new Thickness(0,12,0,0)};
  rxValue=Txt("—",20,"accent",true);txValue=Txt("—",20,"ok",true);
  rxDetails=Txt("",12,"muted");txDetails=Txt("",12,"muted");
  foreach(var v in new[]{rxValue,txValue}){
   var p=new StackPanel{Margin=new Thickness(0,4,22,4)};
   p.Children.Add(Txt(v==rxValue?T("Download · solid","دانلود · پیوسته"):T("Upload · dashed","آپلود · خط‌چین"),13,"ink",true));
   p.Children.Add(v);p.Children.Add(v==rxValue?rxDetails:txDetails);legend.Children.Add(p);
   v.FlowDirection=FlowDirection.LeftToRight;v.HorizontalAlignment=HorizontalAlignment.Left;
  }
  panel.Children.Add(legend);
  plot=new Canvas{Height=128,Margin=new Thickness(0,10,0,12),ClipToBounds=true,FlowDirection=FlowDirection.LeftToRight};
  plot.SizeChanged+=delegate{DrawPlot();};panel.Children.Add(plot);
  var choices=new WrapPanel();
  int[] ranges={30,60,300};
  choices.Children.Add(NetworkChoice(T("Samples","نمونه‌ها"),"samples",new[]{"30","60","300"},Array.IndexOf(ranges,windowSamples),i=>{windowSamples=ranges[i];DrawPlot();}));
  choices.Children.Add(NetworkChoice(T("Rate","نرخ"),"rate",new[]{"Mbps","MB/s"},showBytes?1:0,i=>{showBytes=i==1;RefreshMeter();}));
  panel.Children.Add(choices);
  usageSummary=Txt("",14,"ink",true);usageSummary.Margin=new Thickness(0,12,0,2);panel.Children.Add(usageSummary);
  int[] budgets={0,50,100,500,1000};
  panel.Children.Add(NetworkChoice(T("Alert","هشدار"),"budget",new[]{T("Off","خاموش"),"50 MB","100 MB","500 MB","1 GB"},Array.IndexOf(budgets,budgetMb),i=>{budgetMb=budgets[i];RefreshBudget();}));
  budgetTrack=new Grid{Height=5,Background=C("controlEdge"),Margin=new Thickness(0,4,0,8)};
  budgetBar=new Border{HorizontalAlignment=HorizontalAlignment.Left,CornerRadius=new CornerRadius(2)};
  budgetTrack.Children.Add(budgetBar);budgetTrack.SizeChanged+=delegate{RefreshBudget();};panel.Children.Add(budgetTrack);
  budgetNotice=Txt("",12,"muted");panel.Children.Add(budgetNotice);
  var foot=Txt(T("Counts local adapter traffic, including LAN and VPN. Leaving this tab pauses sampling. Switching adapters clears the session.","ترافیک آداپتور شامل شبکهٔ محلی و VPN است. خروج از برگه پایش را متوقف و تغییر آداپتور جلسه را پاک می‌کند."),12,"muted");
  foot.Margin=new Thickness(0,6,0,0);panel.Children.Add(foot);
  RefreshMeter();
  return NetworkFrame(panel);
 }
}
}
