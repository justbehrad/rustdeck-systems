using System;
using System.Collections.Generic;
using System.Collections.Concurrent;
using System.Globalization;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Automation;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Threading;
using System.Windows.Interop;
using System.IO;
using Microsoft.Win32;
using System.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 IntPtr hwnd;
 Grid root=new Grid(),body,workspace;
 Border pane,sidebar;
 bool fa,compact,motion=true,dark,quitting,applying,started,forceExit,drawer,rail,small,waiting;
 double scale=1;
 D data=new D(),config,prefs,look;
 Dictionary<string,Brush> brushes=new Dictionary<string,Brush>();
 readonly FontFamily latinFont=new FontFamily("Segoe UI Variable Text, Segoe UI");
 readonly FontFamily persianFont=new FontFamily(new Uri(AppDomain.CurrentDomain.BaseDirectory),"./fonts/#Vazirmatn, Segoe UI");
 string lastFamily;
 FontFamily hostFont;
 Dictionary<string,string> invalid=new Dictionary<string,string>();
 BlockingCollection<Action> work=new BlockingCollection<Action>();
 Thread worker;
 FileSystemWatcher watch;
 DispatcherTimer refreshTimer,powerTimer,lookTimer;
 string reload="refresh",error="",previousPage="",lastStyle="";
 D renderedModel;
 string renderedError;
 bool actionNeedsRender;
 int sent,seen;
 DispatcherTimer delayedRead;
 bool osFa=CultureInfo.CurrentUICulture.TwoLetterISOLanguageName=="fa";
 string T(string en,string ir){return fa?ir:en;}
 Brush C(string role){return brushes.ContainsKey(role)?brushes[role]:Brushes.Gray;}
 static SolidColorBrush ColorBrush(string s){
  var c=(Color)ColorConverter.ConvertFromString(s);
  var b=new SolidColorBrush(c); b.Freeze(); return b;
 }
 Brush Alpha(string id,double a){
  var b=C(id).Clone();b.Opacity=Math.Max(0,Math.Min(1,a));b.Freeze();return b;
 }
 void UpdateWashes(bool glass){
  double surface=I(Obj(look,"glass"),"surface",50)/100.0;
  Func<double,double,double> wash=(mid,full)=>surface<.5?surface*2*mid:mid+(surface*2-1)*(full-mid);
  root.Background=glass?Alpha("frame",dark?wash(.18,.4):wash(.2,.3)):systemBackdrop?Alpha("frame",look==null?.74:1):C("frame");
  if(sidebar!=null)sidebar.Background=drawer?C("overlay"):glass?Brushes.Transparent:C("sidebar");
  if(pane!=null)pane.Background=glass?Alpha("pane",dark?wash(.22,.45):wash(.35,.5)):C("pane");
  if(surfaces.Count!=0){
   var fill=Finish(glass?"glassCard":"surface");
   foreach(var panel in surfaces)panel.Background=fill;
  }
 }
 static double Lum(Color c){
  Func<byte,double> f=x=>x<=10?x/3294.6:Math.Pow((x/255.0+.055)/1.055,2.4);
  return f(c.R)*.2126+f(c.G)*.7152+f(c.B)*.0722;
 }
 void StyleView(){
  prefs=Obj(data,"prefs");look=Obj(data,"look");
  fa=B(data,"fa");compact=B(prefs,"compact");motion=!B(prefs,"motion")&&SystemParameters.ClientAreaAnimation&&!SystemParameters.HighContrast;
  string mode=S(prefs,"theme","auto");
  bool follow=mode=="auto"&&look!=null;
  if(mode=="auto")mode=S(look,"theme",S(config,"theme"));
  bool hc=SystemParameters.HighContrast;
  var systemLight=(int)Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize","AppsUseLightTheme",1)==1;
  dark=mode=="dark"||mode=="black"||(mode=="system"&&!systemLight);
  var colors=Obj(Obj(config,"tokens"),dark?"dark":"light");
  foreach(var x in colors)brushes[x.Key]=ColorBrush((string)x.Value);
  brushes["sidebar"]=Brushes.Transparent;
  var pal=Obj(look,"colors");
  string mat=S(prefs,"material","auto");
  if(mat=="auto")mat=S(look,"material","mica");
  if(mode=="black"){mat="solid";brushes["frame"]=Brushes.Black;}
  if(follow&&pal!=null){
   string[] from={"window","sidebar","content","card","text","text_secondary","text_tertiary","border","divider","accent","accent_text","hover","pressed","selection","danger"};
   string[] to={"frame","sidebar","pane","group","ink","muted","quiet","controlEdge","line","accent","onAccent","hover","pressed","selected","error"};
   for(int i=0;i<from.Length;i++){
    string hex=S(pal,from[i]);if(hex.Length!=7&&hex.Length!=9)continue;
    if(hex.Length==9)hex="#"+hex.Substring(7)+hex.Substring(1,6);
    brushes[to[i]]=ColorBrush(hex);
   }
   if(mode=="black")brushes["frame"]=Brushes.Black;
  }
  bool useAccent=B(prefs,"accent");
  if(useAccent){
   var c=SystemParameters.WindowGlassColor;c.A=255;
   double l=Lum(c);
   if(Math.Max((l+.05)/.05,1.05/(l+.05))>=4.5){
    brushes["accent"]=new SolidColorBrush(c);brushes["onAccent"]=l>.179?Brushes.Black:Brushes.White;
   }
  }
  if(follow||useAccent){
   // Derive hover and pressed states from the chosen accent. The built-in
   // orange variants may be unreadable with a host's accent text color.
   var baseColor=Tone("accent",1);var text=Tone("onAccent",1);
   var edge=Lum(baseColor)>Lum(text)?Colors.White:Colors.Black;
   brushes["accentHover"]=new SolidColorBrush(Mix(baseColor,edge,.09));
   brushes["accentDown"]=new SolidColorBrush(Mix(baseColor,edge,.16));
  }
  if(hc){
   foreach(string s in new[]{"frame","pane","field","group","overlay","sidebar"})brushes[s]=SystemColors.WindowBrush;
   foreach(string s in new[]{"ink","muted","quiet","line","controlEdge","warning","error","ok","focus"})brushes[s]=SystemColors.WindowTextBrush;
   foreach(string s in new[]{"accent","accentHover","accentDown"})brushes[s]=SystemColors.HighlightBrush;
   brushes["onAccent"]=SystemColors.HighlightTextBrush;
   foreach(string s in new[]{"selected","pressed","hover"})brushes[s]=SystemColors.ControlBrush;
  }
  scale=I(look,"text_percent",100)/100.0;
  object percent=Registry.GetValue(@"HKEY_CURRENT_USER\Software\Microsoft\Accessibility","TextScaleFactor",100);
  if(percent is int)scale*=Math.Max(1,Math.Min(2.25,(int)percent/100.0));
  var ff=fa?persianFont:latinFont;
  string host=S(look,"font");
  if(follow&&host!=""&&!fa){
   if(lastFamily!=host){
    lastFamily=host;hostFont=null;
    foreach(var font in Fonts.SystemFontFamilies)
     if(string.Equals(font.Source,host,StringComparison.OrdinalIgnoreCase)){hostFont=font;break;}
   }
   if(hostFont!=null)ff=hostFont;
  }
  root.FlowDirection=fa?FlowDirection.RightToLeft:FlowDirection.LeftToRight;
  TextElementFont(ff);
  var glass=Obj(look,"glass");
  string style=String.Join("|",mat,dark,hc,S(glass,"frost"),S(glass,"tint"),S(glass,"refraction"),S(glass,"saturation"));
  if(lastStyle!=style){lastStyle=style;SetMaterial(mat,dark,look);}
  UpdateWashes(glassRunning);
 }
 void TextElementFont(FontFamily f){System.Windows.Documents.TextElement.SetFontFamily(root,f);}
 DispatcherTimer Later(int ms,Action callback){
  var timer=new DispatcherTimer{Interval=TimeSpan.FromMilliseconds(ms)};
  timer.Tick+=delegate{timer.Stop();if(!quitting)callback();};return timer;
 }
 void Restart(DispatcherTimer t){t.Stop();t.Start();}
 public View(){
  config=Call(new{a="tokens"});
  Title="RustDeck Systems";MinWidth=320;MinHeight=300;
  Width=Math.Min(1280,SystemParameters.WorkArea.Width);Height=Math.Min(800,SystemParameters.WorkArea.Height);
  WindowStartupLocation=WindowStartupLocation.CenterScreen;UseLayoutRounding=true;
  Content=root;root.PreviewKeyDown+=Keys;root.SizeChanged+=delegate{ResizeView();};
  TextOptions.SetTextFormattingMode(root,TextFormattingMode.Display);
  refreshTimer=Later(220,delegate{if(!applying)Send(reload);reload="audio";});
  powerTimer=Later(5000,delegate{Send("power");});
  lookTimer=Later(150,delegate{Send("look");});
  SourceInitialized+=delegate{
   hwnd=new WindowInteropHelper(this).Handle;
   HwndSource.FromHwnd(hwnd).AddHook(WinEvent);
   worker=new Thread(delegate(){foreach(var action in work.GetConsumingEnumerable())action();Call(new{a="stop"});});
   worker.SetApartmentState(ApartmentState.MTA);worker.Name="RustDeck Worker";worker.IsBackground=true;worker.Start();
   string path=S(config,"path");
   if(path.Length>0)try{
    watch=new FileSystemWatcher(Path.GetDirectoryName(path),Path.GetFileName(path));
    FileSystemEventHandler changed=delegate{Dispatcher.BeginInvoke(new Action(delegate{if(!quitting)Restart(lookTimer);}));};
    watch.Created+=changed;watch.Changed+=changed;
    watch.Renamed+=delegate(object sender,RenamedEventArgs e){changed(sender,e);};
    watch.EnableRaisingEvents=true;
   }catch(IOException){}catch(ArgumentException){}
   delayedRead=Later(150,delegate{
    if(started)return;
    var reading=new TextBlock{Text=osFa?"در حال خواندن…":"Reading settings…",Margin=new Thickness(26),FontSize=14,Foreground=SystemColors.WindowTextBrush};
    root.Background=SystemColors.WindowBrush;root.Children.Add(reading);
    var slow=Later(1850,delegate{if(!started)reading.Text=osFa?"خواندن دستگاه‌ها طول کشیده است. برای لغو پنجره را ببندید.":"Device reads are taking longer than usual. Close the window to cancel.";});slow.Start();
   });delayedRead.Start();
   Send("start");
  };
  Activated+=delegate{if(started&&!applying){reload="refresh";Restart(refreshTimer);}};
  Closing+=delegate(object sender,System.ComponentModel.CancelEventArgs e){
   if(forceExit)return;
   if(applying){e.Cancel=true;return;}
   if(started&&(I(data,"count")>0||invalid.Count>0||waiting)){e.Cancel=true;ExitDialog();}
  };
  StateChanged+=delegate{SyncResources();SyncGlassVisibility();};
  IsVisibleChanged+=delegate{SyncResources();SyncGlassVisibility();};
  Closed+=delegate{quitting=true;StopResources();StopMeter();StopInternetChecks();StopUpdates();if(watch!=null)watch.Dispose();StopMaterial();work.CompleteAdding();if(worker!=null)worker.Join(3500);};
 }
 IntPtr WinEvent(IntPtr h,int id,IntPtr w,IntPtr l,ref bool handled){
  if(started&&!quitting){
   if(id==0x218)Restart(powerTimer);
   if(id==0x1a||id==0x7e||id==0x31a||id==0x8001){
    if(id!=0x8001){lastStyle="";reload="refresh";}
    else if(w.ToInt64()==1)reload="devices";
    Restart(refreshTimer);
   }
  }return IntPtr.Zero;
 }
 // Compare the actual rendered model, not an intermediate worker reply.
 // Only the top-level transport sequence is irrelevant to the view.
 static bool SameModel(object left,object right,bool envelope=false){
  if(ReferenceEquals(left,right))return true;
  var a=left as D;var b=right as D;
  if(a!=null&&b!=null){
   if(a.Count!=b.Count)return false;
   foreach(var entry in a){
    object value;
    if(!b.TryGetValue(entry.Key,out value))return false;
    if(!(envelope&&entry.Key=="seq")&&!SameModel(entry.Value,value))return false;
   }
   return true;
  }
  var x=left as System.Collections.IList;var y=right as System.Collections.IList;
  if(x==null||y==null)return Object.Equals(left,right);
  if(x.Count!=y.Count)return false;
  for(int i=0;i<x.Count;i++)if(!SameModel(x[i],y[i]))return false;
  return true;
 }
 void Send(string action,string val=""){
  if(quitting||applying)return;
  bool transient=action=="audio"||action=="refresh"||action=="devices"||action=="look"||action=="power";
  if(action=="apply"||action=="review"){
   if(!CommitField()||invalid.Count!=0){ValidationChanged();return;}
   if(action=="apply"){applying=true;root.IsEnabled=false;}
  }
  if(action=="discard"||action=="clearData"||action=="ed:cancel")ClearFieldEdits();
  if(!transient)error="";
  bool search=action=="search";
  int seq=search?++searchSeq:++sent;
  if(!search)waiting=true;
  long handle=hwnd.ToInt64();
  work.Add(delegate{
   if(search&&seq!=searchSeq)return;
   D result;
   try{result=Call(new{a=action,v=val,seq=seq,hwnd=handle,fa=osFa});}
   catch(Exception e){result=new D{{"error",e.Message}};}
   Dispatcher.BeginInvoke(new Action(delegate{
    if(quitting)return;
    if(search){if(seq==searchSeq&&searchBox!=null)ShowHits(result);return;}
    if(seq<seen)return;seen=seq;waiting=seq!=sent;
    if(action=="apply"){applying=false;root.IsEnabled=true;}
    if(result.ContainsKey("error"))error=S(result,"error");
    if(!result.ContainsKey("page")){
     if(!started){delayedRead.Stop();root.Background=Brushes.White;root.Children.Clear();root.Children.Add(new TextBlock{Text=error,TextWrapping=TextWrapping.Wrap,Margin=new Thickness(32)});}
     else Alert(error);return;
    }
    started=true;
    // A notification queued behind a user action still owns the final render.
    // Do not discard an edit or navigation just because the user still has focus.
    if(!transient)actionNeedsRender=true;
    if(!actionNeedsRender&&transient&&(Keyboard.FocusedElement is TextBox||overlay!=null||Mouse.Captured!=null||
       Keyboard.FocusedElement is ComboBoxItem)&&action!="look"&&action!="power"){return;}
    if(!transient&&result.ContainsKey("error")&&Obj(result,"modal")==null)Dispatcher.BeginInvoke(DispatcherPriority.ContextIdle,new Action(()=>Alert(error)));
    string oldPage=S(renderedModel,"page");bool oldReview=B(renderedModel,"review");
    data=result;
    if(!waiting||action=="apply"||action=="start"){
     // Notifications often have no visible change. Keep the existing tree
     // and its keyboard focus, scroll position and control lifetimes intact.
     bool unchanged=!actionNeedsRender&&transient&&lastStyle!=""&&renderedError==error&&SameModel(renderedModel,result,true);
     if(!unchanged)Render(oldPage,oldReview);
     renderedModel=result;renderedError=error;actionNeedsRender=false;
    }
    ScheduleUpdates();
   }));
  });
 }
}
}
