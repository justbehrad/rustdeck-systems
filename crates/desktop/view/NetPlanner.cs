using System;
using System.Collections.Generic;
using System.Windows;
using System.Windows.Automation;
using System.Windows.Controls;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 // What was typed and chosen is kept in memory while the app runs.
 readonly Dictionary<string,string> planned=new Dictionary<string,string>();
 int planSolve,planSizeUnit=3,planRatePrefix=2,planRateBytes,planTimeUnit=2,planCapUnit;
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
 // A labelled number box whose text survives a redraw of the page.
 StackPanel PlanInput(string key,string name,Dictionary<string,TextBox> boxes,Action changed){
  var holder=new StackPanel();
  var label=Txt(name,13,"ink",true);label.Margin=new Thickness(0,0,14,0);holder.Children.Add(label);
  string value;if(!planned.TryGetValue(key,out value))value="";
  var box=PlannerField(key,name,value);box.HorizontalAlignment=HorizontalAlignment.Left;
  tags["network.plan."+key]=box;
  box.TextChanged+=delegate{planned[key]=ReadFieldDigits(box.Text);changed();};
  boxes[key]=box;holder.Children.Add(box);return holder;
 }
 // Left to right inside a right to left line, so a number keeps its unit beside it.
 string PlanValue(string text){return "\u2066"+FieldDigits(text)+"\u2069";}

 FrameworkElement Planner(){
  var panel=new StackPanel();
  panel.Children.Add(Txt(T("Transfer planner","برنامه‌ریز انتقال"),16,"ink",true));
  var note=Txt(T("Estimates at a steady speed, offline. kB to TB are powers of 1000; KiB to TiB are powers of 1024.",
    "تخمین آفلاین با سرعت ثابت. واحدهای kB تا TB بر مبنای ۱۰۰۰ و KiB تا TiB بر مبنای ۱۰۲۴ هستند."),12,"muted");
  note.Margin=new Thickness(0,4,0,10);panel.Children.Add(note);
  var boxes=new Dictionary<string,TextBox>();
  Action compute=null;
  Action changed=delegate{if(compute!=null)compute();};

  panel.Children.Add(NetworkChoice(T("Find","محاسبهٔ"),"plan-find",new[]{T("Time","زمان"),T("File size","حجم فایل"),T("Speed","سرعت")},planSolve,i=>{planSolve=i;changed();}));
  panel.Children.Add(NetworkChoice(T("Size unit","واحد حجم"),"size",NetPlan.Units,planSizeUnit,i=>{planSizeUnit=i;changed();}));
  var prefixes=new[]{T("none","بدون پیشوند"),"k","M","G","T","Ki","Mi","Gi","Ti"};
  panel.Children.Add(NetworkChoice(T("Speed prefix","پیشوند سرعت"),"plan-prefix",prefixes,planRatePrefix,i=>{planRatePrefix=i;changed();}));
  panel.Children.Add(NetworkChoice(T("Speed in","واحد سرعت"),"plan-bytes",new[]{T("bits per second","بیت بر ثانیه"),T("bytes per second","بایت بر ثانیه")},planRateBytes,i=>{planRateBytes=i;changed();}));
  var timeUnits=NetworkChoice(T("Time unit","واحد زمان"),"plan-time",new[]{T("seconds","ثانیه"),T("minutes","دقیقه"),T("hours","ساعت"),T("days","روز")},planTimeUnit,i=>{planTimeUnit=i;changed();});
  panel.Children.Add(timeUnits);

  var sizes=new StackPanel[2];var rates=new StackPanel[2];var times=new StackPanel[2];var results=new TextBlock[2];
  var titles=new[]{T("Download","دانلود"),T("Upload","آپلود")};
  var measured=internetResults[2];
  for(int d=0;d<2;d++){
   var title=Txt(titles[d],14,"accent",true);title.Margin=new Thickness(0,12,0,4);panel.Children.Add(title);
   var row=new WrapPanel();
   sizes[d]=PlanInput("size"+d,titles[d]+" · "+T("file size","حجم فایل"),boxes,changed);
   rates[d]=PlanInput("rate"+d,titles[d]+" · "+T("speed","سرعت"),boxes,changed);
   times[d]=PlanInput("time"+d,titles[d]+" · "+T("time","زمان"),boxes,changed);
   row.Children.Add(sizes[d]);row.Children.Add(rates[d]);row.Children.Add(times[d]);panel.Children.Add(row);
   if(d==0&&measured!=null&&measured.Error==null&&measured.Milliseconds>0&&measured.Count>0){
    var use=CheckButton(T("Use last speed test","استفاده از آخرین آزمون سرعت"),"estimate",delegate{
     decimal bits=(decimal)measured.Count*8000m/(decimal)measured.Milliseconds;
     boxes["rate0"].Text=FieldDigits(NetPlan.Plain(bits/(planRateBytes==1?8m:1m)/NetPlan.Factor(planRatePrefix)));
    });
    use.HorizontalAlignment=HorizontalAlignment.Left;rates[d].Children.Add(use);
   }
   results[d]=Txt("",15,"ink",true);AutomationProperties.SetAutomationId(results[d],"network.plan.result"+d);
   panel.Children.Add(results[d]);
  }

  var extra=new WrapPanel{Margin=new Thickness(0,14,0,0)};
  extra.Children.Add(PlanInput("overhead",T("Protocol overhead (%), optional","سربار پروتکل (٪)، اختیاری"),boxes,changed));
  extra.Children.Add(PlanInput("cap",T("Monthly allowance, optional","سقف ماهانه، اختیاری"),boxes,changed));
  panel.Children.Add(extra);
  var capUnits=new[]{3,4,7,8};
  panel.Children.Add(NetworkChoice(T("Allowance unit","واحد سقف"),"plan-cap",new[]{"GB","TB","GiB","TiB"},planCapUnit,i=>{planCapUnit=i;changed();}));
  var hint=Txt(T("Overhead is the share of the speed that carries no file data. A measured speed already excludes it.",
    "سربار سهمی از سرعت است که دادهٔ فایل را حمل نمی‌کند. سرعت اندازه‌گیری‌شده از پیش آن را کنار گذاشته است."),12,"muted");
  panel.Children.Add(hint);
  var allowance=Txt("",13,"ink");AutomationProperties.SetAutomationId(allowance,"network.plan.allowance");
  allowance.Margin=new Thickness(0,8,0,0);panel.Children.Add(allowance);
  string report="";
  var copy=CheckButton(T("Copy plan","کپی برنامه"),"plan-copy",delegate{
   try{Clipboard.SetText(report);}catch(Exception e){Alert(e.Message);}
  });
  copy.HorizontalAlignment=HorizontalAlignment.Left;copy.Margin=new Thickness(2,8,2,0);panel.Children.Add(copy);

  compute=delegate{
   var solve=(NetPlan.Solve)planSolve;
   bool inBytes=planRateBytes==1,binary=planSizeUnit>=5;
   timeUnits.Visibility=solve==NetPlan.Solve.Duration?Visibility.Collapsed:Visibility.Visible;
   var lines=new List<string>();var used=new List<string>();
   decimal overhead;var overheadState=NetPlan.Read(boxes["overhead"].Text,0,NetPlan.MostOverhead,out overhead);
   bool badOverhead=overheadState==NetPlan.Input.Invalid||overheadState==NetPlan.Input.Range;
   decimal cap;var capState=NetPlan.Read(boxes["cap"].Text,NetPlan.Smallest,NetPlan.Largest,out cap);
   decimal capBytes=capState==NetPlan.Input.Ok?NetPlan.Bytes(cap,capUnits[planCapUnit]):0;
   decimal together=0;int directions=0;
   for(int d=0;d<2;d++){
    sizes[d].Visibility=solve==NetPlan.Solve.Size?Visibility.Collapsed:Visibility.Visible;
    rates[d].Visibility=solve==NetPlan.Solve.Speed?Visibility.Collapsed:Visibility.Visible;
    times[d].Visibility=solve==NetPlan.Solve.Duration?Visibility.Collapsed:Visibility.Visible;
    decimal size=0,rate=0,time=0;
    var states=new List<NetPlan.Input>();
    if(solve!=NetPlan.Solve.Size)states.Add(NetPlan.Read(boxes["size"+d].Text,NetPlan.Smallest,NetPlan.Largest,out size));
    if(solve!=NetPlan.Solve.Speed)states.Add(NetPlan.Read(boxes["rate"+d].Text,NetPlan.Smallest,NetPlan.Largest,out rate));
    if(solve!=NetPlan.Solve.Duration)states.Add(NetPlan.Read(boxes["time"+d].Text,NetPlan.Smallest,NetPlan.Largest,out time));
    NetPlan.Transfer t=null;string problem=null;
    if(states.Contains(NetPlan.Input.Invalid)||states.Contains(NetPlan.Input.Range))
     problem=T("Use a number from 0.000001 to 1,000,000,000, without separators.","عددی از ۰٫۰۰۰۰۰۱ تا ۱٬۰۰۰٬۰۰۰٬۰۰۰ و بدون جداکننده وارد کنید.");
    else if(states.Contains(NetPlan.Input.Empty))problem=T("Enter both values.","هر دو مقدار را وارد کنید.");
    else if(badOverhead)problem=T("Overhead must be from 0 to 90 percent.","سربار باید از ۰ تا ۹۰ درصد باشد.");
    else{
     t=NetPlan.Calculate(solve,NetPlan.Bytes(size,planSizeUnit),NetPlan.BitsPerSecond(rate,planRatePrefix,inBytes),NetPlan.Seconds(time,planTimeUnit),overhead);
     if(t==null)problem=T("The answer is too large to calculate.","نتیجه برای محاسبه بیش از حد بزرگ است.");
    }
    if(t==null){
     results[d].Text=problem;results[d].Foreground=C("muted");
     // The speed alone is enough for the allowance.
     if(solve!=NetPlan.Solve.Speed&&!badOverhead&&NetPlan.Read(boxes["rate"+d].Text,NetPlan.Smallest,NetPlan.Largest,out rate)==NetPlan.Input.Ok&&capBytes>0){
      var alone=NetPlan.Monthly(capBytes,NetPlan.BitsPerSecond(rate,planRatePrefix,inBytes),0,overhead);
      if(alone!=null){used.Add(titles[d]+": "+T("used up after ","پس از این مدت تمام می‌شود: ")+PlanValue(NetPlan.Duration(alone.Seconds,fa)));together+=NetPlan.BitsPerSecond(rate,planRatePrefix,inBytes);directions++;}
     }
     continue;
    }
    string answer=solve==NetPlan.Solve.Duration?T("Time: ","زمان: ")+PlanValue(NetPlan.Duration(t.Seconds,fa)):
     solve==NetPlan.Solve.Size?T("File size: ","حجم فایل: ")+PlanValue(NetPlan.In(t.Bytes,planSizeUnit))+" ("+PlanValue(NetPlan.Size(t.Bytes,binary))+")":
     T("Speed needed: ","سرعت لازم: ")+PlanValue(NetPlan.Speed(t.LineBits,planRatePrefix,inBytes));
    results[d].Text=answer;results[d].Foreground=C("ink");
    lines.Add(titles[d]+" · "+answer+" · "+PlanValue(NetPlan.Size(t.Bytes,binary))+" · "+PlanValue(NetPlan.Speed(t.LineBits,planRatePrefix,inBytes))+" · "+PlanValue(NetPlan.Duration(t.Seconds,fa)));
    var month=capBytes>0?NetPlan.Monthly(capBytes,t.LineBits,t.Bytes,overhead):null;
    if(month!=null){
     string line=titles[d]+": "+T("used up after ","پس از این مدت تمام می‌شود: ")+PlanValue(NetPlan.Duration(month.Seconds,fa));
     if(month.Percent.HasValue)line+=" · "+T("this transfer uses ","سهم این انتقال: ")+PlanValue(NetPlan.Number(month.Percent.Value)+"%");
     used.Add(line);together+=t.LineBits;directions++;
    }
   }
   if(capState==NetPlan.Input.Invalid||capState==NetPlan.Input.Range)
    allowance.Text=T("Enter the allowance as a number from 0.000001 to 1,000,000,000.","سقف را با عددی از ۰٫۰۰۰۰۰۱ تا ۱٬۰۰۰٬۰۰۰٬۰۰۰ وارد کنید.");
   else if(capBytes>0){
    if(directions==2){
     var both=NetPlan.Monthly(capBytes,together,0,0);
     if(both!=null)used.Add(T("Both at once: ","هر دو هم‌زمان: ")+PlanValue(NetPlan.Duration(both.Seconds,fa)));
    }
    used.Insert(0,T("Share per day (30-day month): ","سهم هر روز (ماه ۳۰ روزه): ")+PlanValue(NetPlan.Size(capBytes/NetPlan.MonthDays,capUnits[planCapUnit]>=5)));
    allowance.Text=String.Join(Environment.NewLine,used);
   }else allowance.Text="";
   allowance.Visibility=allowance.Text==""?Visibility.Collapsed:Visibility.Visible;
   if(capBytes>0)lines.AddRange(used);
   report=String.Join(Environment.NewLine,lines).Replace("\u2066","").Replace("\u2069","");
   copy.IsEnabled=lines.Count>0;
  };
  compute();
  return NetworkFrame(panel);
 }
}
}
