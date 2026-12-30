using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Media;
using System.Windows.Shapes;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 Border NetworkFrame(UIElement child){
  return new Border{Child=child,Background=glassRunning?Alpha("group",.83):C("group"),CornerRadius=new CornerRadius(10),BorderBrush=Finish("edge"),BorderThickness=new Thickness(1),Padding=new Thickness(18),Margin=new Thickness(0,16,0,0)};
 }
 WrapPanel NetworkChoice(string title,string key,string[] options,int current,Action<int> change){
  var line=new WrapPanel{Margin=new Thickness(0,4,12,4)};
  var lbl=Txt(title,12,"muted");lbl.Margin=new Thickness(0,0,8,0);line.Children.Add(lbl);
  var buttons=new List<Button>();
  Action draw=()=>{
   for(int i=0;i<buttons.Count;i++){
    var btn=buttons[i];bool on=i==current;
    FinishButton(btn,on?"nav":"ghost");
    if(!on)btn.Background=Brushes.Transparent;
    btn.Resources["radius"]=new CornerRadius(15);
    btn.Content=Txt(options[i],13,on?"accent":"ink",on);
    AutomationProperties.SetItemStatus(btn,on?T("Selected","انتخاب شده"):"");
   }
  };
  for(int n=0;n<options.Length;n++){
   int i=n;
   var b=CheckButton(options[i],key+i,delegate{current=i;draw();change(i);});
   b.Padding=new Thickness(10,4,10,4);
   AutomationProperties.SetName(b,title+" · "+options[i]);
   buttons.Add(b);line.Children.Add(b);
  }
  draw();return line;
 }
 FrameworkElement Connection(D g){
  var dock=new DockPanel();var mark=new Grid{Width=54,Height=54,Margin=new Thickness(0,0,16,0),VerticalAlignment=VerticalAlignment.Center};
  string role=S(g,"tone")!=""?S(g,"tone"):B(g,"online")?"ok":"warning";
  mark.Children.Add(new Ellipse{Fill=Alpha(role,.09),Stroke=Alpha(role,.38),StrokeThickness=1});
  mark.Children.Add(Glyph(S(g,"kind")=="Wi-Fi"?"\uE701":"\uE774",26,role));Docked(dock,mark,Dock.Left);
  var desc=new StackPanel();desc.Children.Add(Txt(S(g,"title"),17,"ink",true));
  var label=S(g,"name")+"  ·  "+S(g,"kind");if(I(g,"signal",-1)>=0)label+="  ·  "+T("Signal ","سیگنال ")+I(g,"signal")+"/5";
  desc.Children.Add(Txt(label,13,"muted"));desc.Children.Add(Txt(S(g,"sub"),12,"muted"));dock.Children.Add(desc);
  return NetworkFrame(dock);
 }
 // The words next to it carry the same meaning, so nothing depends on seeing the color.
 static string ToneGlyph(string tone){return tone=="error"?"\uE783":tone=="warning"?"\uE7BA":tone=="ok"?"\uE73E":"\uE946";}
 FrameworkElement Findings(D g){
  var panel=new StackPanel();
  string tone=S(g,"tone");
  var head=new DockPanel();
  var mark=Glyph(ToneGlyph(tone),22,tone);
  mark.VerticalAlignment=VerticalAlignment.Top;mark.Margin=new Thickness(0,2,14,0);Docked(head,mark,Dock.Left);
  var text=new StackPanel();
  text.Children.Add(Txt(S(g,"title"),17,"ink",true));text.Children.Add(Txt(S(g,"sub"),12,"muted"));
  head.Children.Add(text);panel.Children.Add(head);
  foreach(D item in A(g,"rows"))panel.Children.Add(Finding(item));
  return NetworkFrame(panel);
 }
 // Everything sits below the title, so the same layout serves narrow and wide windows.
 FrameworkElement Finding(D item){
  string id=S(item,"id"),tone=S(item,"tone"),facts=S(item,"technical");
  var dock=new DockPanel();
  var mark=Glyph(ToneGlyph(tone),17,tone);
  mark.VerticalAlignment=VerticalAlignment.Top;mark.Margin=new Thickness(2,3,17,0);Docked(dock,mark,Dock.Left);
  var text=new StackPanel();
  text.Children.Add(Txt(S(item,"title"),14,"ink",true));
  text.Children.Add(Txt(S(item,"sure"),12,tone));
  text.Children.Add(Txt(S(item,"seen"),13));
  if(facts!=""){
   var line=Txt(facts,12);line.Text=facts;line.FlowDirection=FlowDirection.LeftToRight;
   line.HorizontalAlignment=fa?HorizontalAlignment.Right:HorizontalAlignment.Left;
   line.FontFamily=new FontFamily("Cascadia Mono, Consolas");text.Children.Add(line);
  }
  text.Children.Add(Txt(S(item,"sub"),12,"muted"));
  var tools=new WrapPanel{Margin=new Thickness(-2,6,0,0)};
  foreach(D spec in A(item,"buttons"))tools.Children.Add(ButtonFor(spec));
  text.Children.Add(tools);dock.Children.Add(text);
  var outer=new Border{Child=dock,Focusable=false,Padding=new Thickness(0,14,0,0),Margin=new Thickness(0,14,0,0),BorderBrush=C("line"),BorderThickness=new Thickness(0,1,0,0)};
  anchors[id]=outer;AutomationProperties.SetAutomationId(outer,id);
  return outer;
 }
 void Special(StackPanel container,D g){
  switch(S(g,"special")){
   case "tabs":
    var tabs=new WrapPanel{Margin=new Thickness(0,12,0,0)};
    int i=0;
    foreach(object label in A(g,"options")){
     var spec=Spec("net:"+i,label.ToString());spec["ghost"]=true;
     var b=ButtonFor(spec);b.Padding=new Thickness(13,4,13,4);b.Resources["radius"]=new CornerRadius(15);
     if(i==I(g,"active")){
      FinishButton(b,"nav");b.Content=Txt(label.ToString(),14,"accent",true);
      AutomationProperties.SetItemStatus(b,T("Selected","انتخاب شده"));
     }
     tabs.Children.Add(b);i++;
    }
    container.Children.Add(tabs);break;
   case "tests":container.Children.Add(InternetChecks());break;
   case "planner":container.Children.Add(Planner());break;
   case "subnet":container.Children.Add(SubnetPanel(g));break;
   case "chart":container.Children.Add(Traffic(g));break;
   case "connection":container.Children.Add(Connection(g));break;
   case "findings":container.Children.Add(Findings(g));break;
  }
 }
}
}
