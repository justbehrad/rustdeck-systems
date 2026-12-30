using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using System.Windows.Input;
using D = System.Collections.Generic.Dictionary<string,object>;

namespace RustDeck {
public partial class View {
 string subnetDraft,subnetSaved;

 FrameworkElement SubnetPanel(D g){
  string saved=S(g,"input");
  if(subnetSaved!=saved){subnetDraft=subnetSaved=saved;}
  var p=new StackPanel();
  p.Children.Add(Txt(T("Subnet calculator","ماشین‌حساب زیرشبکه"),18,"ink",true));
  p.Children.Add(Txt(T("Enter an IPv4 or IPv6 address in CIDR notation. Calculations run offline.",
    "نشانی IPv4 یا IPv6 را در قالب CIDR وارد کنید. محاسبه آفلاین انجام می‌شود."),13,"muted"));
  var box=PlannerField("cidr",T("IP address and prefix","نشانی IP و پیشوند"),"");
  box.Width=double.NaN;box.MaxLength=80;box.Text=subnetDraft;
  box.Tag="subnet-input";tags["subnet-input"]=box;
  AutomationProperties.SetAutomationId(box,"subnet-input");
  p.Children.Add(box);
  var controls=new WrapPanel();
  Action submit=delegate{Send("net:subnet",box.Text);};
  controls.Children.Add(CheckButton(T("Calculate","محاسبه"),"cidr",submit,true));
  foreach(string sample in new[]{"192.0.2.42/24","2001:db8::1/64"}){
   string cidr=sample;
   var example=CheckButton(cidr,"cidr"+(cidr.Contains(":")?"6":"4"),delegate{box.Text=cidr;submit();});
   example.FlowDirection=FlowDirection.LeftToRight;
   example.ToolTip=T("Calculate this example","محاسبهٔ این نمونه");
   controls.Children.Add(example);
  }
  p.Children.Add(controls);
  var results=new StackPanel{Margin=new Thickness(0,12,0,0)};
  var lines=new List<string>();
  foreach(D field in A(g,"fields")){
   string label=S(field,"label"),value=S(field,"value");
   lines.Add(label+": "+value);
   var row=new DockPanel{Margin=new Thickness(0,4,0,4)};
   var copy=ButtonFor(new D{{"copy",value},{"label",T("Copy ","کپی ")+label},{"icon","\uE8C8"}});
   Docked(row,copy,Dock.Right);
   var pair=new StackPanel();
   pair.Children.Add(Txt(label,12,"muted"));
   var address=Txt("",15,"ink",true);
   address.Text=value;address.FlowDirection=FlowDirection.LeftToRight;
   address.TextWrapping=TextWrapping.Wrap;
   pair.Children.Add(address);row.Children.Add(pair);results.Children.Add(row);
  }
  if(lines.Count>0){
   anchors["subnet-result"]=results;
   AutomationProperties.SetAutomationId(results,"subnet-result");
   results.Children.Add(Txt(S(g,"note"),12,"muted"));
   controls.Children.Add(ButtonFor(new D{{"copy",String.Join(Environment.NewLine,lines)},{"label",T("Copy all","کپی همه")}}));
  }
  if(S(g,"error")!="")results.Children.Add(Txt(S(g,"error"),14,"error"));
  p.Children.Add(results);
  Action sync=delegate{
   subnetDraft=box.Text;
   results.Visibility=box.Text==saved?Visibility.Visible:Visibility.Collapsed;
   if(lines.Count>0)controls.Children[3].Visibility=results.Visibility;
  };
  sync();box.TextChanged+=delegate{sync();};
  box.PreviewKeyDown+=delegate(object sender,KeyEventArgs e){
   if(e.Key==Key.Enter){e.Handled=true;submit();}
  };
  return NetworkFrame(p);
 }
}
}
