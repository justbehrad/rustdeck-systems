using System;
using System.Windows;
using System.Windows.Controls;
using System.Windows.Media;
using System.Collections.Generic;

namespace RustDeck {
public partial class View {
 // The rim and tint are sampled from the current palette. No bitmap caches,
 // blur passes or per-frame animation are needed when the window is at rest.
 readonly Dictionary<string,Brush> finishes=new Dictionary<string,Brush>();
 Color Tone(string key,double alpha) {
  Color c=((SolidColorBrush)C(key)).Color;c.A=(byte)Math.Round(c.A*alpha);return c;
 }
 static Color Mix(Color a,Color b,double amount){
  Func<byte,byte,byte> blend=(x,y)=>(byte)Math.Round(x*(1-amount)+y*amount);
  return Color.FromArgb(a.A,blend(a.R,b.R),blend(a.G,b.G),blend(a.B,b.B));
 }
 Brush Finish(string key) {
  if(SystemParameters.HighContrast) {
   switch(key){
    case "rim": case "edge":return C("controlEdge");
    case "lens":return C("selected");
    case "primary":return C("accent");
    case "field":case "search":return C("field");
    default:return C("group");
   }
  }
  Brush result;if(finishes.TryGetValue(key,out result))return result;
  var stops=new GradientStopCollection();
  Action<string,double,double> stop=(role,opacity,at)=>stops.Add(new GradientStop(Tone(role,opacity),at));
  Action<string,string,double,double> blend=(baseRole,tint,amount,at)=>
   stops.Add(new GradientStop(Mix(Tone(baseRole,1),Tone(tint,1),amount),at));
  bool vertical=false;
  switch(key){
   case "rim":
    stop("ink",dark?.42:.23,0);stop("ink",dark?.15:.1,.31);stop("ink",.07,.67);stop("ink",dark?.26:.18,1);break;
   case "edge":
    stop("ink",dark?.22:.16,0);stop("ink",.079,.21);stop("ink",.056,.7);stop("ink",.13,1);break;
   case "lens":
    vertical=true;stop("ink",dark?.25:.12,0);stop("accent",dark?.16:.13,.24);
    stop("accent",dark?.095:.08,.8);stop("accent",dark?.21:.16,1);break;
   case "button":
    vertical=true;stop("ink",dark?.15:.064,0);stop("ink",dark?.105:.055,.36);stop("ink",dark?.078:.075,1);break;
   case "primary":
    vertical=true;blend("accent","accentHover",.6,0);stop("accent",1,.54);blend("accent","accentDown",.4,1);break;
   case "search":
    vertical=true;stop("field",.98,0);stop("group",.68,1);break;
   case "field":
    vertical=true;blend("field","line",.15,0);stop("field",1,.21);stop("field",1,1);break;
   case "surface":
    // The default page remains opaque even on top of system Mica.
    blend("group","muted",dark?.053:.018,0);stop("group",1,.46);blend("group","frame",.11,1);break;
   case "glassCard":
    // Keep an opaque-enough reading surface while letting the live backdrop
    // show through its lower edge. Use the same frozen brush across all rows.
    vertical=true;
    stops.Add(new GradientStop(Mix(Tone("group",.94),Tone("ink",1),dark?.065:.025),0));
    stop("group",.89,.32);stop("group",.83,1);break;
   case "marker":
    stop("accent",dark?.22:.13,0);stop("accent",dark?.09:.055,.8);stop("muted",.1,1);break;
   case "draft":
    stop("accent",.10,0);stop("accent",.022,.32);stop("accent",0,1);break;
   case "inspector":
    blend("pane","muted",.065,0);blend("pane","muted",.018,.54);stop("pane",1,1);break;
   default:return C("group");
  }
  var brush=new LinearGradientBrush(stops,new Point(0,0),new Point(vertical?0:1,1));brush.Freeze();
  return finishes[key]=brush;
 }
 void FinishButton(Button b,string shape){
  bool round=shape=="nav"||shape=="search";
  bool flat=shape=="ghost";
  b.BorderBrush=flat?Brushes.Transparent:Finish(round?"rim":"edge");
  b.BorderThickness=new Thickness(1);
  b.Resources["radius"]=new CornerRadius(round?16:6);
  if(!flat)b.Background=Finish(shape=="nav"?"lens":shape);
 }
 void BackgroundLight(){
  if(SystemParameters.HighContrast||activeMaterial=="solid"||S(look,"theme")=="black")return;
  // A cool reflection along the exposed frame. Respect the host palette.
  var tint=Tone("muted",dark?.24:.175);
  if(look==null)tint=Mix(tint,Color.FromRgb(87,152,221),.57);
  var clear=tint;clear.A=0;
  var amb=new RadialGradientBrush(tint,clear);
  amb.Center=amb.GradientOrigin=new Point(.01,.015);amb.RadiusX=.61;amb.RadiusY=.9;amb.Freeze();
  root.Children.Add(new Border{Background=amb,IsHitTestVisible=false});
 }
 // Draw the two control tracks from the product mark at the actual DPI.
 FrameworkElement Brand(){
  var drawing=new DrawingGroup();
  using(var dc=drawing.Open()){
   Brush ink=C("onAccent"),fill=C("accent");
   if(!SystemParameters.HighContrast){
    var brand=Obj(Obj(config,"tokens"),"dark");
    ink=ColorBrush(S(brand,"onAccent"));fill=ColorBrush(S(brand,"accent"));
   }
   dc.DrawRoundedRectangle(fill,null,new Rect(0,0,32,32),8,8);
   var pen=new Pen(ink,2.6){StartLineCap=PenLineCap.Round,EndLineCap=PenLineCap.Round};
   foreach(Point p in new[]{new Point(12,11),new Point(20,21)}){
    dc.DrawLine(pen,new Point(7,p.Y),new Point(25,p.Y));
    dc.DrawEllipse(ink,null,p,4,4);
    dc.DrawLine(new Pen(fill,1.6),new Point(p.X,p.Y-1),new Point(p.X,p.Y+1));
   }
  }
  drawing.Freeze();
  return new Image{Source=new DrawingImage(drawing),Width=24,Height=24,
   FlowDirection=FlowDirection.LeftToRight,VerticalAlignment=VerticalAlignment.Center,Margin=new Thickness(0,0,10,0)};
 }
 FrameworkElement Marker(string glyph,string role){
  return new Border{Child=Glyph(glyph,18,role),Width=34,Height=34,CornerRadius=new CornerRadius(10),
   Background=Finish("marker"),BorderBrush=Finish("edge"),BorderThickness=new Thickness(1),VerticalAlignment=VerticalAlignment.Center};
 }
}
}
