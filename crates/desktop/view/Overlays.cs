using System;
using System.Collections.Generic;
using System.IO;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Automation;
using System.Windows.Automation.Peers;
using D=System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 Grid overlay;
 TextBox searchBox;
 TextBlock searchStatus;
 StackPanel hits;
 volatile int searchSeq;
 List<Button> results=new List<Button>();
 int chosen,remembered;
 string lastQuery,SearchedText;
 IInputElement origin;
 void Dismiss(bool focus=true){
  if(overlay==null)return;
  root.Children.Remove(overlay);overlay=null;frame.IsEnabled=true;searchBox=null;searchStatus=null;hits=null;results.Clear();searchSeq++;
  if(focus&&origin!=null)Keyboard.Focus(origin);origin=null;
 }
 void CancelLayer(){
  if(overlay!=null){
   Dismiss();if(Obj(data,"modal")!=null)Send("cancel");
  }else if(drawer)ToggleSidebar();
  else if(B(data,"review"))Send("closeReview");
 }
 void Layer(FrameworkElement el,double width,bool search){
  Dismiss(false);origin=Keyboard.FocusedElement;frame.IsEnabled=false;
  overlay=new Grid{Background=SystemParameters.HighContrast?SystemColors.WindowBrush:ColorBrush("#65000000")};
  var box=new Border{Margin=new Thickness(search&&root.ActualWidth<656?0:16),MaxWidth=width,MaxHeight=search?840:620,VerticalAlignment=search?VerticalAlignment.Top:VerticalAlignment.Center,
   Background=C("overlay"),BorderBrush=Finish("rim"),BorderThickness=new Thickness(1),CornerRadius=new CornerRadius(12),Padding=new Thickness(search?12:20),Child=el};
  if(search&&root.ActualWidth>=656)box.Margin=new Thickness(16,48,16,16);
  KeyboardNavigation.SetTabNavigation(overlay,KeyboardNavigationMode.Cycle);
  overlay.Children.Add(box);root.Children.Add(overlay);Fade(box);
  overlay.MouseLeftButtonDown+=(o,e)=>{if(e.OriginalSource==overlay)CancelLayer();};
 }
 void Dialog(string title,string message,IEnumerable<D> buttons,IEnumerable<D> fields){
  var layout=new DockPanel();var head=Txt(title,20,"ink",true);head.Margin=new Thickness(0,0,0,12);Docked(layout,head,Dock.Top);
  var footer=new WrapPanel{Margin=new Thickness(0,16,0,0),HorizontalAlignment=HorizontalAlignment.Right};Button first=null;
  foreach(D b in buttons){var button=ButtonFor(b);if(first==null)first=button;footer.Children.Add(button);}
  Docked(layout,footer,Dock.Bottom);
  var body=new StackPanel();body.Children.Add(Txt(message));
  if(fields!=null)foreach(D field in fields){body.Children.Add(Txt(S(field,"label"),12,"muted"));body.Children.Add(Field(field,S(field,"a")));}
  layout.Children.Add(Scroll(body));Layer(layout,500,false);if(first!=null)first.Focus();
 }
 void ExitDialog(){
  var buttons=new List<D>{Spec("close",T("Keep editing","ادامه ویرایش"))};
  if(I(data,"count")>0&&invalid.Count==0)buttons.Add(Spec("ed:saveDraft",T("Save as profile","ذخیره به‌عنوان پروفایل")));
  buttons.Add(Spec("exit",T("Exit without saving","خروج بدون ذخیره")));
  Dialog(T("Pending changes","تغییرات در انتظار"),T("Your draft has not been applied.","پیش‌نویس شما اعمال نشده است."),buttons,null);
 }
 void Alert(string msg){
  if(frame==null)return;Dialog(T("Check this action","بررسی عملیات"),msg,new[]{Spec("close",T("Close","بستن"))},null);
 }
 void Licenses(){
  string path=Path.Combine(AppDomain.CurrentDomain.BaseDirectory,"NOTICE.md");
  Dialog(T("Licenses","مجوزها"),File.Exists(path)?File.ReadAllText(path):"Vazirmatn  •  SIL OFL 1.1\nrf-glass  •  MIT\nSee NOTICE.md in the repository.",new[]{Spec("close",T("Close","بستن"))},null);
 }
 void OpenSearch(string q){
  if(overlay!=null)Dismiss(false);
  var layout=new DockPanel();
  var input=new DockPanel{Margin=new Thickness(6,1,2,1)};
  var lens=Glyph("\uE721",17);lens.Margin=new Thickness(8,0,12,0);Docked(input,lens,Dock.Left);
  Docked(input,ButtonFor(Spec("close",T("Close search","بستن جست‌وجو"),"\uE711")),Dock.Right);
  var box=new TextBox{Text=q,MaxLength=150,MinHeight=36,Background=Brushes.Transparent,Foreground=C("ink"),CaretBrush=C("ink"),BorderThickness=new Thickness(0),FontSize=15*scale,Padding=new Thickness(2,4,6,4),VerticalContentAlignment=VerticalAlignment.Center,FocusVisualStyle=null};
  AutomationProperties.SetName(box,T("Search settings","جست‌وجوی تنظیمات"));
  input.Children.Add(box);
  var field=new Border{Child=input,CornerRadius=new CornerRadius(8),BorderThickness=new Thickness(2),BorderBrush=C("focus"),Background=Finish("field"),Margin=new Thickness(0,0,0,6)};
  box.GotKeyboardFocus+=delegate{field.BorderBrush=C("focus");};
  box.LostKeyboardFocus+=delegate{field.BorderBrush=C("controlEdge");};
  Docked(layout,field,Dock.Top);
  var statusLine=new DockPanel{Margin=new Thickness(10,8,10,0)};
  var hint=Txt(T("↑ ↓  Navigate     Enter  Open     Esc  Close","↑ ↓  پیمایش     Enter  باز کردن     Esc  بستن"),12,"muted");
  Docked(statusLine,hint,Dock.Right);
  searchStatus=Txt("",12,"ink",true);
  AutomationProperties.SetAutomationId(searchStatus,"search.status");
  AutomationProperties.SetLiveSetting(searchStatus,AutomationLiveSetting.Polite);
  statusLine.Children.Add(searchStatus);
  hint.Visibility=Visibility.Collapsed;
  statusLine.SizeChanged+=(o,e)=>hint.Visibility=e.NewSize.Width>=470*scale?Visibility.Visible:Visibility.Collapsed;
  Docked(layout,new Border{Child=statusLine,BorderBrush=C("line"),BorderThickness=new Thickness(0,1,0,0),Margin=new Thickness(0,6,0,0)},Dock.Bottom);
  hits=new StackPanel();layout.Children.Add(Scroll(hits));
  Layer(layout,580,true);searchBox=box;box.Focus();box.CaretIndex=box.Text.Length;
  box.TextChanged+=delegate{
   if(searchBox!=box)return;
   // A previous result must not remain clickable while the worker is busy.
   remembered=0;SearchedText=null;results.Clear();hits.Children.Clear();
   searchStatus.Text=T("Searching…","در حال جست‌وجو…");
   Send("search",box.Text);
  };
  Send("search",q);
 }
 void AnnounceSearch(string summary,string spoken){
  searchStatus.Text=FieldDigits(summary);
  AutomationProperties.SetName(searchStatus,FieldDigits(spoken));
  if(AutomationPeer.ListenerExists(AutomationEvents.LiveRegionChanged)){
   var peer=UIElementAutomationPeer.FromElement(searchStatus)??UIElementAutomationPeer.CreatePeerForElement(searchStatus);
   if(peer!=null)peer.RaiseAutomationEvent(AutomationEvents.LiveRegionChanged);
  }
 }
 void HighlightHit(Button result,bool selected){
  result.Background=selected?Finish("lens"):Brushes.Transparent;
  result.BorderBrush=selected?(SystemParameters.HighContrast?C("focus"):Finish("rim")):Brushes.Transparent;
  if(SystemParameters.HighContrast)result.BorderThickness=new Thickness(selected?2:1);
  AutomationProperties.SetItemStatus(result,selected?T("Selected","انتخاب شده"):"");
 }
 void SelectHit(int i){
  if(results.Count==0)return;
  if(chosen>=0&&chosen<results.Count)HighlightHit(results[chosen],false);
  chosen=(i+results.Count)%results.Count;
  HighlightHit(results[chosen],true);
  string position=String.Format(T("{0} of {1}","{0} از {1}"),chosen+1,results.Count);
  AnnounceSearch(position,AutomationProperties.GetName(results[chosen])+", "+position);
  results[chosen].BringIntoView();
 }
 void ShowHits(D response){
  if(S(response,"query")!=searchBox.Text)return;SearchedText=searchBox.Text;
  hits.Children.Clear();results.Clear();string group="";
  foreach(D hit in A(response,"hits")){
   if(S(hit,"group")!=group){group=S(hit,"group");var h=Txt(group,12,"muted",true);h.Margin=new Thickness(10,8,0,4);hits.Children.Add(h);}
   var row=new DockPanel();
   if(Obj(hit,"pin")!=null)Docked(row,ButtonFor(Obj(hit,"pin")),Dock.Right);
   var b=ButtonFor(hit);int itemIndex=results.Count;b.HorizontalContentAlignment=HorizontalAlignment.Stretch;b.MinHeight=48;
   HighlightHit(b,false);
   if(S(hit,"sub")!="")AutomationProperties.SetHelpText(b,S(hit,"sub"));
   var inside=new DockPanel();var g=Glyph(S(hit,"icon"));g.Margin=new Thickness(6,0,14,0);Docked(inside,g,Dock.Left);
   var words=new StackPanel();words.Children.Add(Txt(S(hit,"label"),14,"ink",true));if(S(hit,"sub")!="")words.Children.Add(Txt(S(hit,"sub"),12,"muted"));
   inside.Children.Add(words);b.Content=inside;b.Click+=delegate{lastQuery=S(response,"query");remembered=itemIndex;};
   row.Children.Add(b);hits.Children.Add(row);results.Add(b);
  }
  if(results.Count==0){
   var msg=Txt(T("Try a shorter name or search in Persian or English.","نام کوتاه‌تری را به فارسی یا انگلیسی جست‌وجو کنید."));msg.Margin=new Thickness(10,20,10,20);hits.Children.Add(msg);
   string empty=T("No results found","موردی پیدا نشد");AnnounceSearch(empty,empty);
   var clear=ButtonFor(Spec("close",T("Clear search","پاک کردن")));clear.Click+=delegate{OpenSearch("");};hits.Children.Add(clear);
  }
  SelectHit(Math.Max(0,remembered));
 }
 void Keys(object sender,KeyEventArgs e){
  if(e.Handled||e.Key==Key.ImeProcessed||e.Key==Key.DeadCharProcessed)return;
  bool ctrl=(Keyboard.Modifiers&ModifierKeys.Control)!=0,alt=(Keyboard.Modifiers&ModifierKeys.Alt)!=0,shift=(Keyboard.Modifiers&ModifierKeys.Shift)!=0;
  Key k=e.Key==Key.System?e.SystemKey:e.Key;
  if(k==Key.Escape&&!(Keyboard.FocusedElement is TextBox&&searchBox==null)&&!(Keyboard.FocusedElement is ComboBox)){CancelLayer();e.Handled=true;return;}
  if(overlay!=null){
   if(searchBox!=null&&searchBox.IsKeyboardFocused){
    if(k==Key.Down||k==Key.Up){SelectHit(chosen+(k==Key.Down?1:-1));e.Handled=true;}
    if(ctrl&&(k==Key.Home||k==Key.End)){SelectHit(k==Key.Home?0:results.Count-1);e.Handled=true;}
    if(k==Key.Enter&&results.Count>0&&SearchedText==searchBox.Text){var b=results[chosen];b.RaiseEvent(new RoutedEventArgs(Button.ClickEvent));e.Handled=true;}
   }
   return;
  }
  if(ctrl&&k==Key.K)OpenSearch("");
  else if(ctrl&&shift&&k==Key.P)OpenSearch(">");
  else if(ctrl&&k==Key.B)ToggleSidebar();
  else if(ctrl&&k==Key.Enter)Send("review");
  else if(ctrl&&k==Key.Z&&!(Keyboard.FocusedElement is TextBox))Send("undoLast");
  else if(alt&&k==Key.Left){if(lastQuery!=null){var q=lastQuery;lastQuery=null;OpenSearch(q);}else Send("back");}
  else if(alt&&k==Key.Right)Send("forward");
  else if(k==Key.F5)Send("refresh");
  else if(k==Key.F6&&regions.Count>0){
   int i=regions.FindIndex(x=>x.IsKeyboardFocusWithin);
   for(int step=1;step<=regions.Count;step++){
    var target=regions[(i+(shift?-step:step)+regions.Count*2)%regions.Count];
    if(target.IsVisible&&target.IsEnabled){FocusControl(target);break;}
   }
  }
  else return;
  e.Handled=true;
 }
}
}
