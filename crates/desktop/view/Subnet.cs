using System;
using System.Collections.Generic;
using System.Web.Script.Serialization;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Input;
using D = System.Collections.Generic.Dictionary<string,object>;

namespace RustDeck {
public partial class View {
 // What is typed, and what Rust last answered for, per tool and box.
 readonly Dictionary<string,string> ipDraft=new Dictionary<string,string>(),ipSaved=new Dictionary<string,string>();

 FrameworkElement SubnetPanel(D g){
  string[] modes={"calculate","contains","split","summarize","range","mask"};
  string mode=S(g,"mode");
  int current=Math.Max(0,Array.IndexOf(modes,mode));mode=modes[current];
  var p=new StackPanel();
  p.Children.Add(Txt(T("Address tools","ابزارهای نشانی"),18,"ink",true));
  var choice=NetworkChoice(T("Tool","ابزار"),"ipmode",new[]{
    T("Calculate","محاسبه"),T("Contains and overlap","دربرگیری و هم‌پوشانی"),T("Split","تقسیم"),
    T("Summarize","خلاصه‌سازی"),T("Range to prefixes","بازه به پیشوند"),T("Prefix and mask","پیشوند و ماسک")},
   current,i=>Send("net:ip:mode",modes[i]));
  for(int i=0;i<modes.Length;i++){
   var b=(Button)choice.Children[i+1];b.Tag="ip-mode-"+i;tags["ip-mode-"+i]=b;
  }
  p.Children.Add(choice);
  string help;string[] keys,names;
  switch(mode){
   case "contains":
    help=T("Compare two networks, or an address and a network.","دو شبکه، یا یک نشانی و یک شبکه را مقایسه کنید.");
    keys=new[]{"a","b"};names=new[]{T("First address or network","نشانی یا شبکهٔ اول"),T("Second address or network","نشانی یا شبکهٔ دوم")};break;
   case "split":
    help=T("Divide a network into equal subnets with a longer prefix.","یک شبکه را با پیشوند بلندتر به زیرشبکه‌های برابر تقسیم کنید.");
    keys=new[]{"network","prefix"};names=new[]{T("Network with prefix","شبکه با پیشوند"),T("New prefix","پیشوند جدید")};break;
   case "summarize":
    help=T("One network or address per line, up to 64. The result is the smallest exact set of prefixes.","در هر سطر یک شبکه یا نشانی، حداکثر ۶۴ سطر. نتیجه کوچک‌ترین مجموعهٔ دقیق پیشوندهاست.");
    keys=new[]{"list"};names=new[]{T("Networks and addresses","شبکه‌ها و نشانی‌ها")};break;
   case "range":
    help=T("Cover a first to last address with the fewest prefixes.","بازهٔ اولین تا آخرین نشانی را با کمترین تعداد پیشوند بپوشانید.");
    keys=new[]{"first","last"};names=new[]{T("First address","اولین نشانی"),T("Last address","آخرین نشانی")};break;
   case "mask":
    help=T("Convert between a prefix length, a mask and a wildcard mask.","طول پیشوند، ماسک و ماسک وارونه را به هم تبدیل کنید.");
    keys=new[]{"value"};names=new[]{T("Prefix or mask","پیشوند یا ماسک")};break;
   default:
    help=T("Enter an IPv4 or IPv6 address with a prefix or mask.","نشانی IPv4 یا IPv6 را همراه پیشوند یا ماسک وارد کنید.");
    keys=new[]{"cidr"};names=new[]{T("IP address and prefix","نشانی IP و پیشوند")};break;
  }
  var intro=Txt(help+T(" Calculations run offline."," محاسبه آفلاین انجام می‌شود."),13,"muted");
  intro.Margin=new Thickness(0,0,0,6);p.Children.Add(intro);

  object raw;var list=g.TryGetValue("inputs",out raw)?A(g,"inputs"):null;
  var given=new List<string>();if(list!=null)foreach(object o in list)given.Add(Convert.ToString(o));
  var boxes=new TextBox[keys.Length];var saved=new string[keys.Length];var ids=new string[keys.Length];
  for(int i=0;i<keys.Length;i++){
   string id=mode=="calculate"?"subnet-input":"ip-"+mode+"-"+keys[i];
   string answer=i<given.Count?given[i]:"",old;
   if(!ipSaved.TryGetValue(id,out old)||old!=answer){ipSaved[id]=answer;ipDraft[id]=answer;}
   var label=Txt(names[i],13,"ink",true);label.Margin=new Thickness(0,4,0,0);p.Children.Add(label);
   var box=PlannerField("ip."+mode+"."+keys[i],names[i],"");
   box.Width=double.NaN;box.MaxLength=mode=="summarize"?8000:96;box.Text=ipDraft[id];
   box.Tag=id;tags[id]=box;ids[i]=id;saved[i]=answer;
   AutomationProperties.SetAutomationId(box,id);
   if(mode=="summarize"){
    box.AcceptsReturn=true;box.MinLines=4;box.MaxLines=10;box.VerticalContentAlignment=VerticalAlignment.Top;
    box.TextWrapping=TextWrapping.Wrap;box.VerticalScrollBarVisibility=ScrollBarVisibility.Auto;
   }
   boxes[i]=box;p.Children.Add(box);
  }
  Action submit=delegate{
   if(keys.Length==1){Send(mode=="calculate"?"net:subnet":"net:ip:"+mode,boxes[0].Text);return;}
   var both=new D{{keys[0],boxes[0].Text},{keys[1],boxes[1].Text}};
   Send("net:ip:"+mode,new JavaScriptSerializer().Serialize(both));
  };
  var controls=new WrapPanel();
  var go=CheckButton(mode=="calculate"?T("Calculate","محاسبه"):T("Show result","نمایش نتیجه"),"cidr",submit,true);
  go.Tag="ip-go";tags["ip-go"]=go;controls.Children.Add(go);
  // Documentation addresses (RFC 5737 and RFC 3849) only.
  string[][] samples=
   mode=="contains"?new[]{new[]{"192.0.2.0/24","192.0.2.128/25"}}:
   mode=="split"?new[]{new[]{"192.0.2.0/24","26"},new[]{"2001:db8::/32","48"}}:
   mode=="summarize"?new[]{new[]{"192.0.2.0/25\n192.0.2.128/25\n198.51.100.7"}}:
   mode=="range"?new[]{new[]{"192.0.2.1","192.0.2.30"}}:
   mode=="mask"?new[]{new[]{"255.255.255.224"},new[]{"/64"}}:
   new[]{new[]{"192.0.2.42/24"},new[]{"2001:db8::1/64"}};
  for(int s=0;s<samples.Length;s++){
   var sample=samples[s];
   string caption=mode=="summarize"||mode=="range"||mode=="contains"?T("Example","نمونه"):
    mode=="split"?sample[0]+" → /"+sample[1]:sample[0];
   var example=CheckButton(caption,"cidr-example"+s,delegate{for(int i=0;i<boxes.Length;i++)boxes[i].Text=sample[i];submit();});
   if(caption==sample[0]||mode=="split"){
    // An address keeps its Latin digits, like in the boxes.
    example.FlowDirection=FlowDirection.LeftToRight;
    var face=example.Content as TextBlock;if(face!=null)face.Text=caption;
   }
   example.ToolTip=T("Use this example","استفاده از این نمونه");
   controls.Children.Add(example);
  }
  p.Children.Add(controls);

  var results=new StackPanel{Margin=new Thickness(0,12,0,0)};
  var lines=new List<string>();
  foreach(D field in A(g,"fields")){
   string label=S(field,"label"),value=S(field,"value");
   lines.Add(label+": "+value);
   results.Children.Add(AddressRow(label,value,B(field,"ltr")));
  }
  var found=new List<string>();
  if(g.ContainsKey("list"))foreach(object o in A(g,"list"))found.Add(Convert.ToString(o));
  if(found.Count>0){
   var title=Txt(T("Prefixes","پیشوندها"),12,"muted");title.Margin=new Thickness(0,8,0,2);results.Children.Add(title);
   // One selectable box keeps hundreds of prefixes light and reachable by keyboard.
   var all=new TextBox{Text=String.Join(Environment.NewLine,found),IsReadOnly=true,AcceptsReturn=true,MaxHeight=260,
    FlowDirection=FlowDirection.LeftToRight,VerticalScrollBarVisibility=ScrollBarVisibility.Auto,TextWrapping=TextWrapping.Wrap,
    Background=C("group"),Foreground=C("ink"),BorderBrush=C("controlEdge"),CaretBrush=C("ink"),SelectionBrush=C("accent"),
    Padding=new Thickness(8,4,8,4),FontSize=14*scale};
   AutomationProperties.SetName(all,T("Prefixes","پیشوندها"));
   all.Tag="ip-list";tags["ip-list"]=all;results.Children.Add(all);
   lines.AddRange(found);
  }
  Button copyAll=null;
  if(lines.Count>0){
   anchors["subnet-result"]=results;
   AutomationProperties.SetAutomationId(results,"subnet-result");
   if(S(g,"note")!=""){var note=Txt(S(g,"note"),12,"muted");note.Margin=new Thickness(0,8,0,0);results.Children.Add(note);}
   copyAll=ButtonFor(new D{{"copy",String.Join(Environment.NewLine,lines)},{"label",T("Copy all","کپی همه")}});
   controls.Children.Add(copyAll);
  }
  if(S(g,"error")!=""){
   var error=Txt(S(g,"error"),14,"error");
   AutomationProperties.SetLiveSetting(error,AutomationLiveSetting.Polite);
   results.Children.Add(error);
  }
  p.Children.Add(results);
  // An answer is shown only while the boxes still hold what it answers.
  Action sync=delegate{
   bool same=true;
   for(int i=0;i<boxes.Length;i++){ipDraft[ids[i]]=boxes[i].Text;same&=boxes[i].Text==saved[i];}
   results.Visibility=same?Visibility.Visible:Visibility.Collapsed;
   if(copyAll!=null)copyAll.Visibility=results.Visibility;
  };
  sync();
  foreach(var box in boxes){
   box.TextChanged+=delegate{sync();};
   box.PreviewKeyDown+=delegate(object sender,KeyEventArgs e){
    // In the list, Enter starts a line and Ctrl+Enter submits.
    if(e.Key==Key.Enter&&(mode!="summarize"||(Keyboard.Modifiers&ModifierKeys.Control)!=0)){e.Handled=true;submit();}
   };
  }
  return NetworkFrame(p);
 }
 FrameworkElement AddressRow(string label,string value,bool ltr){
  var row=new DockPanel{Margin=new Thickness(0,4,0,4)};
  var copy=ButtonFor(new D{{"copy",value},{"label",T("Copy ","کپی ")+label},{"icon","\uE8C8"}});
  Docked(row,copy,Dock.Right);
  var pair=new StackPanel();
  pair.Children.Add(Txt(label,12,"muted"));
  var text=Txt("",15,"ink",true);
  text.Text=value;text.TextWrapping=TextWrapping.Wrap;
  if(ltr){text.FlowDirection=FlowDirection.LeftToRight;text.TextAlignment=fa?TextAlignment.Right:TextAlignment.Left;}
  pair.Children.Add(text);row.Children.Add(pair);
  return row;
 }
}
}
