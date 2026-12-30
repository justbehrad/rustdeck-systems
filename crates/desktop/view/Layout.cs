using System;
using System.Collections.Generic;
using System.Linq;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Automation;
using System.Windows.Input;
using System.Windows.Media;
using System.Windows.Media.Animation;
using System.Windows.Threading;
using D = System.Collections.Generic.Dictionary<string,object>;
namespace RustDeck {
public partial class View {
 Dictionary<string,double> offsets=new Dictionary<string,double>();
 Dictionary<string,FrameworkElement> anchors=new Dictionary<string,FrameworkElement>();
 Dictionary<string,FrameworkElement> tags=new Dictionary<string,FrameworkElement>();
 List<FrameworkElement> regions=new List<FrameworkElement>();
 ScrollViewer mainScroll,sideScroll,reviewScroll;
 Button submit,searchButton;
 DockPanel frame,content;
 Border inspector;
 FrameworkElement searchLabel,trail;
 readonly List<Border> surfaces=new List<Border>();
 readonly List<Button> sideButtons=new List<Button>();
 List<FrameworkElement> sideText=new List<FrameworkElement>();
 bool railOverride;
 TextBlock Txt(string text,int size=14,string role="ink",bool bold=false){
  return new TextBlock{Text=fa?FieldDigits(text):text,Foreground=C(role),FontSize=size*scale,FontWeight=bold?FontWeights.SemiBold:FontWeights.Normal,
   TextWrapping=TextWrapping.Wrap,LineHeight=Math.Ceiling((size+(size==12?6:8)+(fa?2:0))*scale),VerticalAlignment=VerticalAlignment.Center};
 }
 readonly FontFamily glyphFont=new FontFamily("Segoe Fluent Icons, Segoe MDL2 Assets");
 TextBlock Glyph(string glyph,int size=18,string role="muted"){
  return new TextBlock{FontFamily=glyphFont,Text=glyph,FontSize=size,
   Foreground=C(role),FlowDirection=FlowDirection.LeftToRight,VerticalAlignment=VerticalAlignment.Center,HorizontalAlignment=HorizontalAlignment.Center};
 }
 static Grid GridOf(params double[] sizes){
  var g=new Grid();foreach(double n in sizes)g.ColumnDefinitions.Add(new ColumnDefinition{Width=n==0?GridLength.Auto:n<0?new GridLength(-n,GridUnitType.Star):new GridLength(n)});return g;
 }
 static void Put(Grid g,UIElement c,int col=0){Grid.SetColumn(c,col);g.Children.Add(c);}
 static void Docked(DockPanel p,UIElement el,Dock dock){DockPanel.SetDock(el,dock);p.Children.Add(el);}
 static D Spec(string a,string label,string glyph=""){return new D{{"a",a},{"label",label},{"icon",glyph}};}
 ScrollViewer Scroll(UIElement v){
  var viewer=new ScrollViewer{Content=v,Focusable=false,VerticalScrollBarVisibility=ScrollBarVisibility.Auto,HorizontalScrollBarVisibility=ScrollBarVisibility.Disabled,PanningMode=PanningMode.VerticalOnly};
  if(!SystemParameters.HighContrast){
   var style=new Style(typeof(System.Windows.Controls.Primitives.ScrollBar));
   style.Setters.Add(new Setter(WidthProperty,9.0));
   style.Setters.Add(new Setter(Control.ForegroundProperty,Alpha("quiet",.36)));
   style.Setters.Add(new Setter(Control.TemplateProperty,FieldTemplate("scroll","ScrollBar",@"
    <Grid Background='Transparent' Width='9'>
     <Track x:Name='PART_Track' IsDirectionReversed='True' Orientation='Vertical'>
      <Track.DecreaseRepeatButton><RepeatButton Command='{x:Static ScrollBar.PageUpCommand}' Focusable='False' Opacity='0'/></Track.DecreaseRepeatButton>
      <Track.Thumb><Thumb MinHeight='24' Background='{TemplateBinding Foreground}'><Thumb.Template>
       <ControlTemplate TargetType='Thumb'><Grid Background='Transparent'><Border x:Name='Bar' CornerRadius='3' Width='4' Margin='0,2,0,2' Background='{TemplateBinding Background}'/></Grid>
        <ControlTemplate.Triggers><Trigger Property='IsMouseOver' Value='True'><Setter TargetName='Bar' Property='Width' Value='7'/></Trigger></ControlTemplate.Triggers>
       </ControlTemplate></Thumb.Template></Thumb></Track.Thumb>
      <Track.IncreaseRepeatButton><RepeatButton Command='{x:Static ScrollBar.PageDownCommand}' Focusable='False' Opacity='0'/></Track.IncreaseRepeatButton>
     </Track>
    </Grid>")));
   viewer.Resources[style.TargetType]=style;
  }
  return viewer;
 }
 Button ButtonFor(D spec){
  string label=S(spec,"label"),g=S(spec,"icon"),a=S(spec,"a");
  bool primary=B(spec,"primary"),ghost=g!=""||B(spec,"external")||B(spec,"ghost");
  var b=new Button{MinWidth=32,MinHeight=32,Margin=new Thickness(2),VerticalContentAlignment=VerticalAlignment.Center,HorizontalContentAlignment=HorizontalAlignment.Center,
   Background=primary?C("accent"):ghost?Brushes.Transparent:C("selected"),Foreground=C(primary?"onAccent":"ink"),Tag=a,IsEnabled=!B(spec,"disabled"),
   Padding=new Thickness(ghost?6:12,3,ghost?6:12,3),FocusVisualStyle=null,Cursor=Cursors.Hand};
  b.Resources["hover"]=C(primary?"accentHover":"hover");b.Resources["pressed"]=C(primary?"accentDown":"pressed");b.Resources["focus"]=C("focus");
  b.Template=FieldTemplate("btn","Button",@"
   <Grid><Border x:Name='F' BorderThickness='2' Margin='-4' CornerRadius='9'/>
   <Border x:Name='B' CornerRadius='{DynamicResource radius}' BorderBrush='{TemplateBinding BorderBrush}' BorderThickness='{TemplateBinding BorderThickness}' Padding='{TemplateBinding Padding}' Background='{TemplateBinding Background}'><ContentPresenter HorizontalAlignment='{TemplateBinding HorizontalContentAlignment}' VerticalAlignment='Center'/></Border></Grid>
   <ControlTemplate.Triggers>
    <Trigger Property='IsMouseOver' Value='True'><Setter TargetName='B' Property='Background' Value='{DynamicResource hover}'/></Trigger>
    <Trigger Property='IsPressed' Value='True'><Setter TargetName='B' Property='Background' Value='{DynamicResource pressed}'/></Trigger>
    <Trigger Property='IsKeyboardFocused' Value='True'><Setter TargetName='F' Property='BorderBrush' Value='{DynamicResource focus}'/></Trigger>
    <Trigger Property='IsEnabled' Value='False'><Setter Property='Opacity' Value='0.5'/></Trigger>
   </ControlTemplate.Triggers>");
  FinishButton(b,primary?"primary":ghost?"ghost":"button");
  if(a=="nav:controls"||a=="controls"||a=="pins"){
   var inside=new DockPanel();string tone=primary?"onAccent":"ink";
   var symbol=Glyph(a=="pins"?"\uE70F":"\uE9E9",15,tone);
   symbol.Margin=new Thickness(0,0,8,0);Docked(inside,symbol,Dock.Left);
   inside.Children.Add(Txt(label,14,tone,primary));b.Content=inside;
  }else if(g!=""){b.Content=Glyph(g,16);b.ToolTip=label;}
  else if(B(spec,"external")){
   var row=new StackPanel{Orientation=Orientation.Horizontal};
   row.Children.Add(Txt(label,12,"muted"));var glyph=Glyph("\uE8A7",15);glyph.Margin=new Thickness(10,0,0,0);row.Children.Add(glyph);b.Content=row;
  }else b.Content=Txt(label,14,primary?"onAccent":"ink",primary);
  AutomationProperties.SetName(b,label);AutomationProperties.SetAutomationId(b,a);
  // Search results are transient. Do not retain detached results or overwrite
  // persistent page controls that happen to have the same navigation action.
  if(a!=""&&overlay==null&&a!="close")tags[a]=b;
  b.Click+=delegate{Click(spec,S(spec,"v"));};
  return b;
 }
 void Click(D spec,string val=""){
  string action=S(spec,"a");
  if(action==""&&!spec.ContainsKey("copy"))return;
  if(action=="sidebar"){ToggleSidebar();return;}
  if(action=="search"){OpenSearch("");return;}
  if(action=="licenses"){Licenses();return;}
  if(action.StartsWith("update:")){UpdateAction(action);return;}
  if(action=="close"){Dismiss();return;}
  if(action=="exit"){forceExit=true;Close();return;}
  if(spec.ContainsKey("copy")){try{Clipboard.SetText(S(spec,"copy"));}catch(Exception e){Alert(e.Message);}return;}
  if(spec.ContainsKey("confirm")){
   string prompt=S(spec,"confirm");
   var yes=Spec(action,T("Continue","ادامه"));yes["v"]=action=="apply"?"confirmed":val;yes["primary"]=true;
   Dialog("RustDeck Systems",prompt,new[]{Spec("close",T("Cancel","لغو")),yes},null);return;
  }
  if(action=="apply"&&waiting){return;}
  if(S(spec,"file")!=""){
   Microsoft.Win32.FileDialog file=S(spec,"file")=="open"?(Microsoft.Win32.FileDialog)new Microsoft.Win32.OpenFileDialog{CheckFileExists=true}:new Microsoft.Win32.SaveFileDialog{OverwritePrompt=true,AddExtension=true,DefaultExt=".json"};
   file.Filter="JSON (*.json)|*.json";if(file.ShowDialog(this)!=true)return;val=file.FileName;
  }
  if(overlay!=null&&!action.StartsWith("map:"))Dismiss(false);
  if(action.StartsWith("nav:"))drawer=false;
  if(action.StartsWith("net:")&&mainScroll!=null&&action!="net:reload"&&action!="net:adapter")mainScroll.ScrollToTop();
  Send(action,val);
 }
 void ValidationChanged(){
  if(submit!=null)submit.IsEnabled=invalid.Count==0&&!applying&&!B(Obj(Obj(data,"diff"),"apply"),"disabled");
 }
 FrameworkElement Row(D item){
  if(Obj(item,"comparison")!=null)return ComparisonRow(item);
  string id=S(item,"id"),title=S(item,"title"),sub=S(item,"sub"),glyph=S(item,"icon");
  var outer=new Border{Padding=new Thickness(15,compact?5:10,13,compact?5:10),MinHeight=compact?48:64,Focusable=false,CornerRadius=new CornerRadius(7)};
  bool pending=B(item,"pending");
  bool home=S(data,"page")=="home";
  if(pending&&!SystemParameters.HighContrast)outer.Background=Finish("draft");
  if(id!=""){anchors[id]=outer;AutomationProperties.SetAutomationId(outer,id);}
  var grid=GridOf(-1,0);outer.Child=grid;
  grid.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});grid.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});
  var labels=new StackPanel{VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(0,0,8,0)};
  labels.Children.Add(Txt(title,14,"ink",true));
  if(sub!=""){
   var small=Txt(sub,12,B(item,"pending")?"accent":"muted");
   if(B(item,"technical")){
    small.Text=sub;small.FlowDirection=FlowDirection.LeftToRight;
    small.HorizontalAlignment=fa?HorizontalAlignment.Right:HorizontalAlignment.Left;
    small.FontFamily=new FontFamily("Cascadia Mono, Consolas");
   }else if(fa&&id.StartsWith("audio.")){
    // Preserve the driver's literal product name, digits and parentheses.
    int separator=sub.LastIndexOf(" · فعلی ",StringComparison.Ordinal);
    if(separator>0){
     small.Inlines.Clear();
     string device=sub.Substring(0,separator);
     var run=new System.Windows.Documents.Run(device);
     if(device[0]<128)run.FlowDirection=FlowDirection.LeftToRight;
     small.Inlines.Add(run);
     small.Inlines.Add(new System.Windows.Documents.Run(FieldDigits(sub.Substring(separator))));
    }
   }
   small.Margin=new Thickness(0,2,0,0);labels.Children.Add(small);
  }
  var left=new DockPanel{VerticalAlignment=VerticalAlignment.Center};
  if(glyph!=""){
   string role=pending||home?"accent":"muted";
   FrameworkElement mark=home?Marker(glyph,role):(FrameworkElement)Glyph(glyph,18,role);
   mark.Margin=new Thickness(0,0,home?12:15,0);Docked(left,mark,Dock.Left);
  }
  left.Children.Add(labels);Put(grid,left);
  var tools=new WrapPanel{VerticalAlignment=VerticalAlignment.Center,HorizontalAlignment=HorizontalAlignment.Right};
  foreach(D spec in A(item,"buttons")){
   var f=Field(spec,id);if(tools.Children.Count>0&&S(spec,"type")!="")f.Margin=new Thickness(6,0,0,0);tools.Children.Add(f);
   if(S(spec,"a")!="")tags[S(spec,"a")]=f;
  }
  if(Obj(item,"pin")!=null){
   D pin=Obj(item,"pin");var b=ButtonFor(pin);b.Opacity=SystemParameters.HighContrast?1:.75;tools.Children.Add(b);
   var m=new ContextMenu();var mi=new MenuItem{Header=S(pin,"label")};mi.Click+=delegate{Click(pin);};m.Items.Add(mi);outer.ContextMenu=m;
  }
  Put(grid,tools,1);
  if(item.ContainsKey("drag")){
   int i=I(item,"drag");outer.AllowDrop=true;left.Cursor=Cursors.SizeAll;
   Point p=new Point();left.MouseLeftButtonDown+=(o,e)=>p=e.GetPosition(left);
   left.MouseMove+=(o,e)=>{if(e.LeftButton==MouseButtonState.Pressed&&(e.GetPosition(left)-p).Length>8)DragDrop.DoDragDrop(outer,new DataObject("RustDeck.Pin",i),DragDropEffects.Move);};
   outer.Drop+=(o,e)=>{if(e.Data.GetDataPresent("RustDeck.Pin"))Send("move:"+e.Data.GetData("RustDeck.Pin"),i.ToString());};
  }
  if(tools.Children.Count>0){
   tools.Measure(new Size(double.PositiveInfinity,double.PositiveInfinity));
   double toolWidth=tools.DesiredSize.Width;
   Action<double> adapt=w=>{
    bool below=w<480||w<toolWidth+195*scale;
    Grid.SetColumn(tools,below?0:1);Grid.SetRow(tools,below?1:0);
    tools.HorizontalAlignment=below?HorizontalAlignment.Left:HorizontalAlignment.Right;
    tools.Margin=below?new Thickness(0,10,0,0):new Thickness(0);
    tools.MaxWidth=Math.Max(120,w);
   };
   adapt(700);grid.SizeChanged+=(o,e)=>adapt(e.NewSize.Width);
  }
  return outer;
 }
 void Group(StackPanel page,D group){
  var rows=A(group,"rows");if(rows.Length==0)return;
  string title=S(group,"title");
  if(title!=""){var h=Txt(title,14,"ink",true);h.Margin=new Thickness(0,20,0,8);page.Children.Add(h);}
  if(S(data,"page")=="home"&&rows.Length>1&&rows.Cast<D>().All(x=>S(x,"id").StartsWith("template")&&A(x,"buttons").Length==1)){
   page.Children.Add(Surface(TemplateGrid(rows),false));return;
  }
  var panel=new StackPanel();
  int n=0;
  foreach(D item in rows){
   if(n++>0)panel.Children.Add(new Border{Height=1,Background=C("line"),Margin=new Thickness(S(item,"icon")==""?16:S(data,"page")=="home"?61:48,0,14,0)});
   panel.Children.Add(Row(item));
  }
  page.Children.Add(Surface(panel,title==""));
 }
 Border Surface(UIElement contents,bool gap){
  var panel=new Border{Background=Finish(glassRunning?"glassCard":"surface"),BorderThickness=new Thickness(1),
   BorderBrush=Finish("edge"),CornerRadius=new CornerRadius(8),Child=contents,Margin=new Thickness(0,gap?12:0,0,1)};
  surfaces.Add(panel);
  return panel;
 }
 // The three suggested profiles share one surface. Reflow existing controls,
 // preserving keyboard focus, instead of regenerating them on every resize.
 FrameworkElement TemplateGrid(object[] rows){
  var grid=new Grid();
  var cells=new List<Border>();
  var actions=new List<Button>();
  for(int n=0;n<rows.Length;n++){
   var item=(D)rows[n];
   grid.ColumnDefinitions.Add(new ColumnDefinition());
   grid.RowDefinitions.Add(new RowDefinition{Height=GridLength.Auto});
   var body=new DockPanel{LastChildFill=true};
   var head=new DockPanel();
   string id=S(item,"id");
   var icon=Glyph(S(item,"icon"),18,"muted");icon.Margin=new Thickness(0,0,11,0);Docked(head,icon,Dock.Left);
   head.Children.Add(Txt(S(item,"title"),14,"ink",true));
   var labels=new StackPanel{VerticalAlignment=VerticalAlignment.Top};
   labels.Children.Add(head);
   var desc=Txt(S(item,"sub"),12,"muted");desc.Margin=new Thickness(0,4,0,0);labels.Children.Add(desc);
   var command=ButtonFor((D)A(item,"buttons")[0]);
   actions.Add(command);Docked(body,command,Dock.Right);body.Children.Add(labels);
   var cell=new Border{Child=body,MinHeight=64,BorderBrush=C("line")};
   cells.Add(cell);anchors[id]=cell;AutomationProperties.SetAutomationId(cell,id);
   grid.Children.Add(cell);
  }
  int previous=-1;
  Action<double> adapt=w=>{
   bool wide=w>=248*scale*rows.Length;
   bool tiny=w<380*scale;
   int mode=wide?2:tiny?0:1;
   if(previous==mode)return;
   previous=mode;
   for(int i=0;i<rows.Length;i++){
    var cell=cells[i];var b=actions[i];
    grid.ColumnDefinitions[i].Width=new GridLength(wide||i==0?1:0,GridUnitType.Star);
    Grid.SetColumn(cell,wide?i:0);Grid.SetRow(cell,wide?0:i);
    cell.BorderThickness=new Thickness(wide&&i>0?1:0,!wide&&i>0?1:0,0,0);
    cell.Padding=wide?new Thickness(18,12,16,12):new Thickness(15,10,13,10);
    DockPanel.SetDock(b,wide||tiny?Dock.Bottom:Dock.Right);
    b.HorizontalAlignment=HorizontalAlignment.Left;b.VerticalAlignment=VerticalAlignment.Center;
    b.Margin=wide||tiny?new Thickness(0,wide?10:8,0,0):new Thickness(10,0,0,0);
   }
  };
  adapt(0);grid.SizeChanged+=(o,e)=>adapt(e.NewSize.Width);
  return grid;
 }
 FrameworkElement Toolbar(){
  var bar=new DockPanel{MinHeight=48,Margin=new Thickness(10,0,14,0)};
  var menu=ButtonFor(Spec("sidebar",T("Toggle navigation","نمایش پیمایش"),"\uE700"));Docked(bar,menu,Dock.Left);regions.Add(menu);
  foreach(string a in new[]{"back","forward"}){
   bool back=a=="back";var b=ButtonFor(Spec(a,back?T("Back","عقب"):T("Forward","جلو"),back!=fa?"\uE76B":"\uE76C"));b.IsEnabled=B(data,a);Docked(bar,b,Dock.Left);
  }
  string name=T("Search settings","جست‌وجوی تنظیمات");searchButton=ButtonFor(Spec("search",name,"\uE721"));FinishButton(searchButton,"search");searchButton.VerticalAlignment=VerticalAlignment.Center;searchButton.MinHeight=32;
  var inside=new DockPanel();var k=Txt("Ctrl  K",11,"muted",true);k.FlowDirection=FlowDirection.LeftToRight;Docked(inside,new Border{CornerRadius=new CornerRadius(4),Background=Alpha("muted",.11),Padding=new Thickness(6,0,6,0),Margin=new Thickness(0,0,6,0),Child=k},Dock.Right);
  var lens=Glyph("\uE721",15);lens.Margin=new Thickness(6,0,10,0);Docked(inside,lens,Dock.Left);inside.Children.Add(Txt(name,13,"muted"));
  searchLabel=inside;searchButton.HorizontalContentAlignment=HorizontalAlignment.Stretch;Docked(bar,searchButton,Dock.Right);regions.Add(searchButton);
  var crumbs=new StackPanel{Orientation=Orientation.Horizontal,VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(8,0,4,0)};
  var home=ButtonFor(Spec("nav:home",T("Home","خانه"),"\uE80F"));if(S(data,"page")!="home"){crumbs.Children.Add(home);crumbs.Children.Add(Glyph(fa?"\uE76B":"\uE76C",12));}
  var current=Txt(S(data,"title"),14,"ink",true);current.Margin=new Thickness(12,0,0,0);crumbs.Children.Add(current);crumbs.ClipToBounds=true;trail=crumbs;bar.Children.Add(crumbs);return bar;
 }
 Border Navigation(){
  var dock=new DockPanel();var bottom=new StackPanel();var list=new StackPanel();
  sideButtons.Clear();
  Docked(dock,bottom,Dock.Bottom);sideScroll=Scroll(list);dock.Children.Add(sideScroll);
  bottom.Children.Add(new Border{Margin=new Thickness(14,6,14,6),Height=1,Background=C("line")});
  sideText.Clear();int index=0;
  foreach(D nav in A(data,"nav")){
   if(index==4){var label=Txt(T("Windows","ویندوز"),12,"muted",true);label.Margin=new Thickness(21,15,0,5);sideText.Add(label);list.Children.Add(label);}
   bool active=S(nav,"id")==S(data,"page")||(S(nav,"id")=="profiles"&&(S(data,"page")=="editor"||S(data,"page")=="compare"))
    ||(S(nav,"id")=="home"&&S(data,"page")=="controls");
   var b=ButtonFor(nav);
   sideButtons.Add(b);
   if(active)AutomationProperties.SetItemStatus(b,T("Selected","انتخاب شده"));
   b.Resources["radius"]=new CornerRadius(16);b.Padding=new Thickness(0);b.Margin=new Thickness(12,1,12,1);b.MinHeight=34;b.HorizontalContentAlignment=HorizontalAlignment.Stretch;
   var inside=GridOf(3,40,-1);
   if(active){
    FinishButton(b,"nav");b.Resources["hover"]=Finish("lens");regions.Add(b);
    Put(inside,new Border{CornerRadius=new CornerRadius(2),Background=C("accent"),Height=18,Width=3,Margin=new Thickness(5,0,-5,0)});
   }
   Put(inside,Glyph(S(nav,"icon"),18,active?"accent":"muted"),1);
   var text=Txt(S(nav,"label"),14,"ink",active);text.Margin=new Thickness(1,4,4,4);sideText.Add(text);Put(inside,text,2);
   b.Content=inside;b.IsTabStop=active;
   b.PreviewKeyDown+=(o,e)=>{
    int current=sideButtons.IndexOf(b);
    if(current<0)return;
    int target;
    switch(e.Key){
     case Key.Down:target=(current+1)%sideButtons.Count;break;
     case Key.Up:target=(current+sideButtons.Count-1)%sideButtons.Count;break;
     case Key.Home:target=0;break;
     case Key.End:target=sideButtons.Count-1;break;
     default:return;
    }
    sideButtons[target].Focus();sideButtons[target].BringIntoView();e.Handled=true;
   };
   (index++<17?list:bottom).Children.Add(b);
  }
  if(sideButtons.Count!=0&&!sideButtons.Any(b=>b.IsTabStop)){
   sideButtons[0].IsTabStop=true;regions.Add(sideButtons[0]);
  }
  var navigation=new Border{Child=dock,Padding=new Thickness(0,2,0,6)};
  AutomationProperties.SetName(navigation,T("Navigation","پیمایش"));
  return navigation;
 }
 void ResizeView(){
  if(body==null)return;
  double w=ActualWidth>0?ActualWidth:Width;
  if(w>=656)drawer=false;
  small=w<480;
  bool strip=!drawer&&(w<656||(w<920?!railOverride:rail));
  double nav=small?0:(w<656||strip?60:248);
  sidebar.Width=drawer?Math.Min(248,w):nav;
  Grid.SetColumnSpan(sidebar,drawer?2:1);
  sidebar.Visibility=small&&!drawer?Visibility.Collapsed:Visibility.Visible;
  sidebar.HorizontalAlignment=HorizontalAlignment.Left;
  Panel.SetZIndex(sidebar,drawer?10:0);
  sidebar.Background=drawer?C("overlay"):glassRunning?Brushes.Transparent:C("sidebar");
  pane.IsEnabled=!drawer;
  pane.Opacity=drawer&&!SystemParameters.HighContrast ? .52 : 1;
  drawerDismiss.Visibility=drawer?Visibility.Visible:Visibility.Collapsed;
  body.ColumnDefinitions[0].Width=new GridLength(nav);
  foreach(var l in sideText)l.Visibility=strip?Visibility.Collapsed:Visibility.Visible;
  foreach(var b in sideButtons)b.Margin=new Thickness(strip?4:12,1,strip?4:12,1);
  bool iconOnly=w<656||w*.36<218*scale||scale>1.45;
  searchButton.Width=iconOnly?36:Math.Min(320,w*.36);
  if(!iconOnly)searchButton.Content=searchLabel;
  else if(searchButton.Content==searchLabel||searchButton.Content==null)searchButton.Content=Glyph("\uE721",16);
  trail.Visibility=w<480?Visibility.Collapsed:Visibility.Visible;
  bool inline=w>=1180||(w>=920&&w-nav-336>=600);
  workspace.ColumnDefinitions[1].Width=new GridLength(inline&&inspector!=null?328:0);
  if(inspector!=null){
   Grid.SetColumn(inspector,inline?1:0);Grid.SetColumnSpan(inspector,inline?1:2);
   inspector.Width=w<656?double.NaN:328;inspector.HorizontalAlignment=w<656?HorizontalAlignment.Stretch:HorizontalAlignment.Right;
   inspector.Background=Finish("inspector");
   content.Visibility=w<656?Visibility.Collapsed:Visibility.Visible;
   content.IsEnabled=inline;
   content.Opacity=inline||SystemParameters.HighContrast?1:.42;
   inspector.CornerRadius=w<656?new CornerRadius(11,11,0,0):fa?new CornerRadius(11,0,0,0):new CornerRadius(0,11,0,0);
  }
  pane.Margin=new Thickness(0,0,w<656?0:8,w<656?0:8);
  mainScroll.Padding=new Thickness(w-nav<600?16:24,16,w-nav<600?16:24,6);
 }
 void ToggleSidebar(){
  if(ActualWidth<656){drawer=!drawer;}else if(ActualWidth<920)railOverride=!railOverride;else rail=!rail;
  ResizeView();
  if(drawer){
   var selected=sideButtons.FirstOrDefault(b=>b.IsTabStop);
   if(selected!=null){selected.Focus();selected.BringIntoView();}
  }else if(ActualWidth<656&&tags.ContainsKey("sidebar"))FocusControl(tags["sidebar"]);
 }
}
}
