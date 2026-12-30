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
  string role=B(g,"online")?"ok":"warning";
  mark.Children.Add(new Ellipse{Fill=Alpha(role,.09),Stroke=Alpha(role,.38),StrokeThickness=1});
  mark.Children.Add(Glyph(S(g,"kind")=="Wi-Fi"?"\uE701":"\uE774",26,role));Docked(dock,mark,Dock.Left);
  var desc=new StackPanel();desc.Children.Add(Txt(S(g,"title"),17,"ink",true));
  var label=S(g,"name")+"  ·  "+S(g,"kind");if(I(g,"signal",-1)>=0)label+="  ·  "+T("Signal ","سیگنال ")+I(g,"signal")+"/5";
  desc.Children.Add(Txt(label,13,"muted"));desc.Children.Add(Txt(S(g,"sub"),12,"muted"));dock.Children.Add(desc);
  return NetworkFrame(dock);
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
  }
 }
}
}
