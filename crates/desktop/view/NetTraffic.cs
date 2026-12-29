using System;
using System.Collections.Generic;
using System.Diagnostics;
using System.Globalization;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Automation.Peers;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;
using System.Windows.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 // Arithmetic lives in NetMeter. Nothing here is stored, and no address or adapter name is exported.
 readonly NetMeter usage=new NetMeter();
 DispatcherTimer meterTimer;
 bool live,showBytes,meterHooked,previewCsv,ownBudget,ownGigabytes;
 string meterId,previewText,ownAmount="";
 int windowMinutes=1,budgetMb,alertLevel;
 double ownBytes;
 TextBlock rxValue,txValue,rxDetails,txDetails,usageSummary,windowSummary,budgetNotice,budgetAlert,meterNote,amountError,copyNote,timeStart;
 Canvas plot;
 Border budgetBar;
 Grid budgetTrack;
 Button monitorButton,resetSamples,previewSummaryButton,previewCsvButton,copyPreview;
 TextBox previewBox;
 StackPanel previewPanel,ownPanel;
 // Also used by the calculator and the resource page.
 string DisplayCount(double n,string format){
  return FieldDigits(n.ToString(format,CultureInfo.InvariantCulture));
 }
 string DisplayBytes(double bytes){
  if(bytes>=1e9)return DisplayCount(bytes/1e9,"0.00")+" GB";
  if(bytes>=1e6)return DisplayCount(bytes/1e6,"0.00")+" MB";
  if(bytes>=1e3)return DisplayCount(bytes/1e3,"0.00")+" kB";
  return DisplayCount(bytes,"0")+" B";
 }
 static double MeterNow(){return Stopwatch.GetTimestamp()/(double)Stopwatch.Frequency;}
 void StopMeter(){
  live=false;usage.Pause();if(meterTimer!=null)meterTimer.Stop();meterTimer=null;
 }
 void StartMeter(string id){
  StopMeter();SelectMeter(id);live=true;
  if(!meterHooked){
   meterHooked=true;
   StateChanged+=delegate{SyncMeter();};IsVisibleChanged+=delegate{SyncMeter();};
  }
  meterTimer=new DispatcherTimer{Interval=TimeSpan.FromSeconds(1)};meterTimer.Tick+=delegate{Sample();};
  SyncMeter();
 }
 void SelectMeter(string id){
  if(id!=meterId){StopMeter();previewText=null;alertLevel=0;}
  meterId=id;usage.Select(id);
 }
 bool MeterShown(){return IsVisible&&WindowState!=WindowState.Minimized;}
 // No wakeups while minimised or hidden. The bytes of that time arrive with the next reading.
 void SyncMeter(){
  if(meterTimer==null||quitting)return;
  bool run=MeterShown();
  if(run==meterTimer.IsEnabled)return;
  if(run){meterTimer.Start();Sample();}else meterTimer.Stop();
 }
 void Sample(){
  if(!live||quitting||!MeterShown())return;
  var request=usage.Begin();if(request==null)return;
  work.Add(delegate{
   D result;
   try{result=Call(new{a="counters",v=request.Adapter});}
   catch(Exception){result=null;}
   double now=MeterNow();
   Dispatcher.BeginInvoke(new Action(delegate{
    if(quitting)return;
    ulong rx,tx;
    if(!ulong.TryParse(S(result,"rx"),out rx)||!ulong.TryParse(S(result,"tx"),out tx)){
     if(usage.Fail(request)){StopMeter();RefreshMeter();}
    }else if(usage.Complete(request,now,rx,tx))RefreshMeter();
   }));
  });
 }
 void Say(TextBlock block,string text){
  text=FieldDigits(text);if(block.Text!=text)block.Text=text;
 }
 TextBlock LiveText(int size,string role){
  var block=Txt("",size,role);AutomationProperties.SetLiveSetting(block,AutomationLiveSetting.Polite);return block;
 }
 void Announce(TextBlock block){
  var peer=UIElementAutomationPeer.CreatePeerForElement(block);
  if(peer!=null)peer.RaiseAutomationEvent(AutomationEvents.LiveRegionChanged);
 }
 string Rate(double bytesPerSecond){return NetMeter.Rate(bytesPerSecond,showBytes);}
 string WindowName(){
  return windowMinutes==1?T("Last minute","یک دقیقهٔ اخیر"):T("Last "+windowMinutes+" minutes",windowMinutes+" دقیقهٔ اخیر");
 }
 void Scaled(string text,double top){
  var label=Txt(text,11,"muted");label.FlowDirection=FlowDirection.LeftToRight;
  Canvas.SetLeft(label,2);Canvas.SetTop(label,top);plot.Children.Add(label);
 }
 void DrawPlot(){
  if(plot==null||plot.ActualWidth<1)return;
  double w=plot.ActualWidth,h=plot.ActualHeight;plot.Children.Clear();
  var buckets=usage.Buckets(windowMinutes*60);
  double peak=0;
  foreach(var b in buckets)peak=Math.Max(peak,Math.Max(b.Down,b.Up));
  double top=NetMeter.Scale(peak,showBytes);
  var guide=Alpha("muted",.15);
  for(int n=0;n<5;n++)plot.Children.Add(new Line{X1=0,X2=w,Y1=h*n/4,Y2=h*n/4,Stroke=guide});
  Action<bool,string> render=(download,role)=>{
   var points=new PointCollection();
   Action flush=()=>{
    if(points.Count==0)return;
    if(points.Count>1){
     var area=new Polygon{Fill=Alpha(role,.09),Points=points.Clone()};
     area.Points.Add(new Point(points[points.Count-1].X,h));area.Points.Add(new Point(points[0].X,h));
     var line=new Polyline{Stroke=C(role),StrokeThickness=2,StrokeLineJoin=PenLineJoin.Round,Points=points};
     if(!download)line.StrokeDashArray=new DoubleCollection{4,2};
     plot.Children.Add(area);plot.Children.Add(line);
    }
    var last=points[points.Count-1];
    var dot=new Ellipse{Width=5,Height=5,Fill=C(role)};
    Canvas.SetLeft(dot,Math.Min(w-5,Math.Max(0,last.X-2.5)));Canvas.SetTop(dot,Math.Min(h-5,Math.Max(0,last.Y-2.5)));plot.Children.Add(dot);
    points=new PointCollection();
   };
   foreach(var b in buckets){
    if(b.Break)flush();
    points.Add(new Point(w*b.Slot/(NetMeter.Points-1.0),h-h*(download?b.Down:b.Up)/top));
   }
   flush();
  };
  render(true,"accent");render(false,"ok");
  Scaled(FieldDigits(Rate(top)),0);Scaled(FieldDigits(Rate(top/2)),h/2);
 }
 void RefreshBudget(){
  usage.BudgetBytes=ownBudget?ownBytes:budgetMb*1e6;
  bool on=usage.BudgetBytes>0;
  int notice=usage.NewNotice();
  if(notice>0)alertLevel=notice;
  budgetTrack.Visibility=on?Visibility.Visible:Visibility.Collapsed;
  budgetBar.Width=Math.Max(0,budgetTrack.ActualWidth*Math.Min(1,usage.Ratio));
  budgetBar.Background=C(usage.Ratio>=1?"warning":"accent");
  string text=T("Choose a usage warning for this session.","برای این جلسه هشدار مصرف انتخاب کنید.");
  if(on){
   text=T("Used ","مصرف‌شده ")+NetMeter.Size(usage.Used)+T(" of "," از ")+NetMeter.Size(usage.BudgetBytes)+
    T(" · remaining "," · باقی‌مانده ")+NetMeter.Size(usage.Remaining);
   if(usage.Remaining>0){
    double? left=usage.SecondsToBudget();
    text+="\n"+T("Time to budget at the last minute's average: ","زمان تا سقف با میانگین دقیقهٔ اخیر: ")+(left==null?T("no estimate yet","هنوز برآوردی نیست"):Duration(left.Value));
   }
  }
  Say(budgetNotice,text);
  string alert=!on||alertLevel==0?"":alertLevel==100?T("Budget reached. Traffic continues.","به سقف مصرف رسیدید. ترافیک ادامه دارد."):
   T(alertLevel+" percent of the budget is used.",alertLevel+" درصد سقف مصرف استفاده شده است.");
  budgetAlert.Visibility=alert==""?Visibility.Collapsed:Visibility.Visible;
  budgetAlert.Foreground=C(alertLevel>=80?"warning":"ink");
  Say(budgetAlert,alert);
  if(notice>0&&on)Announce(budgetAlert);
 }
 string Duration(double seconds){
  if(seconds<60)return T("under a minute","کمتر از یک دقیقه");
  if(seconds>=172800)return T("more than two days","بیش از دو روز");
  int minutes=(int)Math.Ceiling(seconds/60);
  if(minutes<60)return T("about "+minutes+" min","حدود "+minutes+" دقیقه");
  return T("about "+minutes/60+" h "+minutes%60+" min","حدود "+minutes/60+" ساعت و "+minutes%60+" دقیقه");
 }
 void RefreshSummary(bool asked){
  if(!usage.SummaryDue(MeterNow())&&!asked)return;
  var w=usage.Window(windowMinutes*60);
  string text=w.Count==0?WindowName()+T(": no measurements yet.",": هنوز اندازه‌گیری‌ای نیست."):
   WindowName()+T(" ("+Math.Round(w.Seconds)+" s measured): download average "," ("+Math.Round(w.Seconds)+" ثانیه اندازه‌گیری): دانلود میانگین ")+Rate(w.AverageDown)+
   T(", peak ","، اوج ")+Rate(w.PeakDown)+T("; upload average ","؛ آپلود میانگین ")+Rate(w.AverageUp)+T(", peak ","، اوج ")+Rate(w.PeakUp)+".";
  if(FieldDigits(text)==windowSummary.Text)return;
  Say(windowSummary,text);
  if(!asked&&w.Count>0)Announce(windowSummary);
 }
 void RefreshMeter(bool asked=false){
  var current=usage.Current;var window=usage.Window(windowMinutes*60);
  Say(rxValue,current==null?"—":Rate(current.Down));
  Say(txValue,current==null?"—":Rate(current.Up));
  Func<double,double,double,double,double,string> details=(average,peak,total,sessionAverage,sessionPeak)=>!usage.HasData?"—":
   WindowName()+T(": average ",": میانگین ")+(window.Count==0?"—":Rate(average))+T(" · peak "," · اوج ")+(window.Count==0?"—":Rate(peak))+"\n"+
   T("Session: ","جلسه: ")+NetMeter.Size(total)+
   (usage.MeasuredSeconds>0?T(" · average "," · میانگین ")+Rate(sessionAverage)+T(" · peak "," · اوج ")+Rate(sessionPeak):"");
  Say(rxDetails,details(window.AverageDown,window.PeakDown,usage.TotalDown,usage.AverageDown,usage.PeakDown));
  Say(txDetails,details(window.AverageUp,window.PeakUp,usage.TotalUp,usage.AverageUp,usage.PeakUp));
  Say(usageSummary,T("Session total ","مجموع جلسه ")+NetMeter.Size(usage.TotalDown+usage.TotalUp)+T(" · measured "," · پایش ")+Math.Round(usage.MeasuredSeconds)+T(" s"," ثانیه")+
   (usage.UnratedBytes>0?"\n"+T("Includes ","شامل ")+NetMeter.Size(usage.UnratedBytes)+T(" counted across gaps, without a rate."," شمرده‌شده در وقفه‌ها، بدون نرخ."):""));
  var state=usage.State;bool failed=state==MeterState.Unavailable,started=usage.HasData||state==MeterState.Paused;
  string label=live?T("Pause","مکث"):failed?T("Retry","تلاش مجدد"):started?T("Resume","ادامه"):T("Start monitoring","شروع پایش");
  if(label!=AutomationProperties.GetName(monitorButton)){
   monitorButton.Content=Txt(label,14,"onAccent",true);AutomationProperties.SetName(monitorButton,label);
  }
  Say(meterNote,failed?T("Counter unavailable. Refresh the adapter or try again.","شمارنده در دسترس نیست. آداپتور را تازه‌خوانی یا دوباره تلاش کنید."):
   !live?(started?T("Paused · last sample shown","متوقف · آخرین نمونه"):T("Ready","آماده")):
   state==MeterState.Gap?T("Readings had a gap. Its bytes are counted, without a rate.","خواندن وقفه داشت. حجم آن شمرده شد، بدون نرخ."):
   state==MeterState.CounterReset?T("Adapter counters restarted. Counting continues from here.","شمارنده‌های آداپتور از نو شروع شدند. شمارش از اینجا ادامه دارد."):
   T("Sampling while visible","پایش هنگام نمایش"));
  meterNote.Foreground=C(failed?"warning":live?"ok":"muted");
  resetSamples.IsEnabled=started||failed;
  previewSummaryButton.IsEnabled=usage.HasData;previewCsvButton.IsEnabled=usage.Samples.Count>0;
  Say(timeStart,T(windowMinutes+" min ago",windowMinutes+" دقیقه پیش"));
  RefreshSummary(asked);RefreshBudget();DrawPlot();
 }
 void ShowPreview(){
  previewPanel.Visibility=previewText==null?Visibility.Collapsed:Visibility.Visible;
  if(previewText==null)return;
  previewBox.Text=previewText;
  previewBox.TextWrapping=previewCsv?TextWrapping.NoWrap:TextWrapping.Wrap;
  previewBox.FlowDirection=fa&&!previewCsv?FlowDirection.RightToLeft:FlowDirection.LeftToRight;
  Say(copyNote,T("This is exactly what Copy puts on the clipboard. It does not change until you preview again.","دکمهٔ کپی دقیقاً همین متن را در کلیپ‌بورد می‌گذارد. تا پیش‌نمایش بعدی تغییر نمی‌کند."));
 }
 void Preview(bool csv){
  previewCsv=csv;
  previewText=csv?usage.Csv(windowMinutes*60):usage.Summary(windowMinutes*60,showBytes,fa);
  ShowPreview();
 }
 void CopyPreview(){
  if(previewText==null)return;
  try{
   Clipboard.SetText(previewText);
   Say(copyNote,T("Copied.","کپی شد."));
  }catch(System.Runtime.InteropServices.ExternalException){
   Say(copyNote,T("Clipboard is busy. Try again.","کلیپ‌بورد مشغول است. دوباره تلاش کنید."));
  }
  Announce(copyNote);
 }
 void SetOwnAmount(TextBox box){
  double bytes;
  bool good=NetMeter.TryAmount(box.Text,ownGigabytes,out bytes);
  amountError.Visibility=good?Visibility.Collapsed:Visibility.Visible;
  if(!good){Announce(amountError);return;}
  ownBytes=bytes;alertLevel=0;RefreshBudget();
 }
 FrameworkElement Traffic(D g){
  string id=S(g,"id");
  SelectMeter(id);
  if(!B(g,"online"))StopMeter();
  var panel=new StackPanel();
  var top=new WrapPanel();
  monitorButton=CheckButton(T("Start monitoring","شروع پایش"),"meter",delegate{
    if(live)StopMeter();else StartMeter(id);RefreshMeter();
  },true);
  monitorButton.IsEnabled=B(g,"online");
  resetSamples=CheckButton(T("Reset","بازنشانی"),"reset",delegate{
   bool restart=live;StopMeter();usage.Reset();previewText=null;alertLevel=0;
   if(restart)StartMeter(id);RefreshMeter(true);ShowPreview();
  });
  meterNote=Txt("",12,"muted");meterNote.Margin=new Thickness(10,0,0,0);
  top.Children.Add(monitorButton);top.Children.Add(resetSamples);top.Children.Add(meterNote);panel.Children.Add(top);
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
  plot=new Canvas{Height=128,Margin=new Thickness(0,10,0,0),ClipToBounds=true,FlowDirection=FlowDirection.LeftToRight};
  AutomationProperties.SetName(plot,T("Traffic chart","نمودار ترافیک"));
  plot.SizeChanged+=delegate{DrawPlot();};panel.Children.Add(plot);
  // Time runs left to right in both languages, like the chart above it.
  var axis=new DockPanel{FlowDirection=FlowDirection.LeftToRight,Margin=new Thickness(0,2,0,8)};
  var timeEnd=Txt(T("latest","آخرین"),11,"muted");DockPanel.SetDock(timeEnd,Dock.Right);
  timeStart=Txt("",11,"muted");timeStart.HorizontalAlignment=HorizontalAlignment.Left;
  timeStart.FlowDirection=timeEnd.FlowDirection=fa?FlowDirection.RightToLeft:FlowDirection.LeftToRight;
  axis.Children.Add(timeEnd);axis.Children.Add(timeStart);panel.Children.Add(axis);
  int[] ranges={1,5,15,60};
  panel.Children.Add(NetworkChoice(T("Window","بازه"),"window",new[]{T("1 min","۱ دقیقه"),T("5 min","۵ دقیقه"),T("15 min","۱۵ دقیقه"),T("60 min","۶۰ دقیقه")},Array.IndexOf(ranges,windowMinutes),i=>{windowMinutes=ranges[i];RefreshMeter(true);}));
  panel.Children.Add(NetworkChoice(T("Units","واحد"),"rate",new[]{"bit/s","byte/s"},showBytes?1:0,i=>{showBytes=i==1;RefreshMeter(true);}));
  windowSummary=LiveText(12,"ink");windowSummary.Margin=new Thickness(0,8,0,0);panel.Children.Add(windowSummary);
  usageSummary=Txt("",14,"ink",true);usageSummary.Margin=new Thickness(0,10,0,6);panel.Children.Add(usageSummary);

  int[] budgets={0,50,100,500,1000};
  panel.Children.Add(NetworkChoice(T("Budget","سقف مصرف"),"budget",new[]{T("Off","خاموش"),"50 MB","100 MB","500 MB","1 GB",T("Own amount","مقدار دلخواه")},ownBudget?5:Array.IndexOf(budgets,budgetMb),i=>{
   ownBudget=i==5;if(!ownBudget)budgetMb=budgets[i];
   ownPanel.Visibility=ownBudget?Visibility.Visible:Visibility.Collapsed;alertLevel=0;RefreshBudget();
  }));
  ownPanel=new StackPanel{Visibility=ownBudget?Visibility.Visible:Visibility.Collapsed};
  var ownRow=new WrapPanel();
  var amount=PlannerField("meterAmount",T("Own budget amount","مقدار سقف مصرف"),ownAmount);
  amount.TextChanged+=delegate{ownAmount=ReadFieldDigits(amount.Text);};
  amount.KeyDown+=(o,e)=>{if(e.Key==System.Windows.Input.Key.Enter){e.Handled=true;SetOwnAmount(amount);}};
  ownRow.Children.Add(amount);
  ownRow.Children.Add(NetworkChoice(T("Unit","واحد"),"amountUnit",new[]{"MB","GB"},ownGigabytes?1:0,i=>{ownGigabytes=i==1;}));
  ownRow.Children.Add(CheckButton(T("Set budget","تنظیم سقف"),"amount",delegate{SetOwnAmount(amount);}));
  ownPanel.Children.Add(ownRow);
  amountError=LiveText(12,"warning");amountError.Visibility=Visibility.Collapsed;
  Say(amountError,T("Enter an amount of at least 1 MB.","مقداری دست‌کم ۱ مگابایت وارد کنید."));
  ownPanel.Children.Add(amountError);panel.Children.Add(ownPanel);
  panel.Children.Add(NetworkChoice(T("Count","شمارش"),"count",new[]{T("Both","هر دو"),T("Download","دانلود"),T("Upload","آپلود")},(int)usage.Counting,i=>{usage.Counting=(MeterCount)i;alertLevel=0;RefreshBudget();}));
  budgetTrack=new Grid{Height=5,Background=C("controlEdge"),Margin=new Thickness(0,4,0,8)};
  budgetBar=new Border{HorizontalAlignment=HorizontalAlignment.Left,CornerRadius=new CornerRadius(2)};
  budgetTrack.Children.Add(budgetBar);budgetTrack.SizeChanged+=delegate{RefreshBudget();};panel.Children.Add(budgetTrack);
  budgetNotice=Txt("",12,"muted");panel.Children.Add(budgetNotice);
  budgetAlert=LiveText(13,"warning");panel.Children.Add(budgetAlert);
  panel.Children.Add(Txt(T("A budget only warns. It never blocks traffic.","سقف مصرف فقط هشدار می‌دهد و هرگز ترافیک را مسدود نمی‌کند."),12,"muted"));

  var export=new WrapPanel{Margin=new Thickness(0,12,0,0)};
  previewSummaryButton=CheckButton(T("Preview summary","پیش‌نمایش خلاصه"),"summary",delegate{Preview(false);});
  previewCsvButton=CheckButton(T("Preview CSV","پیش‌نمایش CSV"),"csv",delegate{Preview(true);});
  export.Children.Add(previewSummaryButton);export.Children.Add(previewCsvButton);panel.Children.Add(export);
  previewPanel=new StackPanel();
  previewBox=new TextBox{IsReadOnly=true,MaxHeight=180,Margin=new Thickness(0,8,0,4),Padding=new Thickness(8),Background=C("group"),Foreground=C("ink"),BorderBrush=C("controlEdge"),
   CaretBrush=C("ink"),SelectionBrush=C("accent"),VerticalScrollBarVisibility=ScrollBarVisibility.Auto,HorizontalScrollBarVisibility=ScrollBarVisibility.Auto};
  AutomationProperties.SetName(previewBox,T("Export preview","پیش‌نمایش خروجی"));
  copyPreview=CheckButton(T("Copy this text","کپی همین متن"),"copy",CopyPreview);
  copyPreview.HorizontalAlignment=HorizontalAlignment.Left;
  copyNote=LiveText(12,"muted");
  previewPanel.Children.Add(previewBox);previewPanel.Children.Add(copyPreview);previewPanel.Children.Add(copyNote);panel.Children.Add(previewPanel);

  var foot=Txt(T("Counts local adapter traffic, including LAN and VPN. Leaving this tab pauses sampling. Switching adapters clears the session.","ترافیک آداپتور شامل شبکهٔ محلی و VPN است. خروج از برگه پایش را متوقف و تغییر آداپتور جلسه را پاک می‌کند."),12,"muted");
  foot.Margin=new Thickness(0,10,0,0);panel.Children.Add(foot);
  RefreshMeter(true);ShowPreview();
  return NetworkFrame(panel);
 }
}
}
