using System;
using System.Globalization;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 string plannedSize="",plannedRate="";
 int plannedUnit=1;
 TextBox PlannerField(string key,string name,string value){
  var box=new TextBox{Width=154,MaxLength=14,Padding=new Thickness(9,4,9,4),Margin=new Thickness(1,6,12,8),Text=FieldDigits(value),FlowDirection=FlowDirection.LeftToRight,VerticalContentAlignment=VerticalAlignment.Center};
  StyleField(box,Spec("network.plan."+key,name));
  box.CaretBrush=C("ink");box.SelectionBrush=C("accent");
  box.Template=FieldTemplate("plannerNumber","TextBox",@"
   <Grid><Border x:Name='Ring' BorderThickness='2' Margin='-4' CornerRadius='10'/>
    <Border CornerRadius='7' Background='{TemplateBinding Background}' BorderBrush='{TemplateBinding BorderBrush}' BorderThickness='{TemplateBinding BorderThickness}'>
     <ScrollViewer x:Name='PART_ContentHost' VerticalAlignment='Center' HorizontalScrollBarVisibility='Hidden' VerticalScrollBarVisibility='Hidden'/>
    </Border>
   </Grid>
   <ControlTemplate.Triggers>
    <Trigger Property='IsKeyboardFocused' Value='True'><Setter TargetName='Ring' Property='BorderBrush' Value='{DynamicResource rd.focus}'/></Trigger>
   </ControlTemplate.Triggers>");
  return box;
 }
 static bool PlannerNumber(string value,out double n){
  string digits=ReadFieldDigits(value).Replace('٫','.');
  return Double.TryParse(digits,NumberStyles.AllowDecimalPoint,CultureInfo.InvariantCulture,out n)&&n>=.001&&n<=1000000;
 }
 FrameworkElement Planner(){
  var panel=new StackPanel();
  panel.Children.Add(Txt(T("Transfer time","زمان انتقال"),16,"ink",true));
  var note=Txt(T("Estimate a transfer at a steady speed. No file or network access. Units use powers of 1,000.","زمان انتقال را با سرعت ثابت تخمین بزنید. نیازی به دسترسی به فایل یا شبکه نیست. واحدها بر مبنای ۱۰۰۰ هستند."),12,"muted");
  note.Margin=new Thickness(0,4,0,14);panel.Children.Add(note);
  var titleSize=T("File size","حجم فایل");var titleRate=T("Speed in Mbps","سرعت به مگابیت بر ثانیه");
  var size=PlannerField("size",titleSize,plannedSize);var rate=PlannerField("rate",titleRate,plannedRate);
  var result=Txt("",18,"ink",true);var usage=Txt("",13,"muted");
  result.Margin=new Thickness(0,12,0,6);
  Action compute=delegate{
   plannedSize=ReadFieldDigits(size.Text);plannedRate=ReadFieldDigits(rate.Text);
   double quantity,mbps;
   if(!PlannerNumber(plannedSize,out quantity)||!PlannerNumber(plannedRate,out mbps)){
    result.Text="—";
    usage.Text=T("Enter a size and speed between 0.001 and 1,000,000.","حجم و سرعت را از ۰٫۰۰۱ تا ۱٬۰۰۰٬۰۰۰ وارد کنید.");
    return;
   }
   double seconds=quantity*Math.Pow(1000,plannedUnit)*8/mbps;
   double whole=Math.Ceiling(seconds);
   result.Text=seconds<1?T("Under one second","کمتر از یک ثانیه"):
    (whole>=86400?DisplayCount(Math.Floor(whole/86400),"0")+T(" days  "," روز  "):"")+
    DisplayCount(Math.Floor(whole/3600)%24,"00")+":"+DisplayCount(Math.Floor(whole/60)%60,"00")+":"+DisplayCount(whole%60,"00");
   usage.Text=DisplayBytes(mbps*125000)+T(" per second  ·  "," در ثانیه  ·  ")+DisplayBytes(mbps*450000000)+T(" per hour"," در ساعت");
  };
  var units=NetworkChoice(T("Unit","واحد"),"size",new[]{"MB","GB","TB"},plannedUnit,i=>{plannedUnit=i;compute();});
  panel.Children.Add(Txt(titleSize,13,"ink",true));var first=new WrapPanel();
  first.Children.Add(size);first.Children.Add(units);panel.Children.Add(first);
  panel.Children.Add(Txt(titleRate,13,"ink",true));var second=new WrapPanel();second.Children.Add(rate);
  var measured=internetResults[2];
  if(measured!=null&&measured.Error==null&&measured.Milliseconds>0){
   var use=CheckButton(T("Use last speed test","استفاده از آخرین آزمون سرعت"),"estimate",delegate{
    rate.Text=DisplayCount(measured.Count*8/(1000*measured.Milliseconds),"0.000");
   });
   second.Children.Add(use);
  }
  panel.Children.Add(second);
  panel.Children.Add(result);panel.Children.Add(usage);
  size.TextChanged+=delegate{compute();};rate.TextChanged+=delegate{compute();};compute();
  return NetworkFrame(panel);
 }
}
}
