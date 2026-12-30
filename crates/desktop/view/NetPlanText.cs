using System;
using System.Globalization;

namespace RustDeck {
// How the planner writes numbers, sizes, speeds and durations.
public static partial class NetPlan {
 // At least three significant digits for small values, three decimals otherwise. Never an exponent.
 public static string Number(decimal value){
  if(value==0)return "0";
  int places=3;
  for(decimal v=Math.Abs(value);v<1m&&places<28;v*=10m)places++;
  if(Math.Abs(value)>=1m)places=3;else places=Math.Min(28,places-1);
  return Math.Round(value,places).ToString("#,##0.############################",CultureInfo.InvariantCulture);
 }
 // A number that can be typed back into a box: no grouping.
 public static string Plain(decimal value){return Number(value).Replace(",","");}
 // The largest unit of the same family (1000 or 1024) that keeps the number at one or more.
 public static string Size(decimal bytes,bool binary){
  int unit=0;
  for(int i=binary?5:1;i<=(binary?8:4);i++)if(bytes>=Factor(i))unit=i;
  return Number(bytes/Factor(unit))+" "+Units[unit];
 }
 public static string In(decimal bytes,int unit){return Number(bytes/Factor(unit))+" "+Units[unit];}
 public static string Speed(decimal lineBits,int prefix,bool bytes){
  return Number(lineBits/(bytes?8m:1m)/Factor(prefix))+" "+Units[prefix].Replace("B",bytes?"B":"bit")+"/s";
 }
 // Under a minute in seconds, then days and hh:mm:ss rounded up to a whole second.
 public static string Duration(decimal seconds,bool fa){
  if(seconds<0.001m)return fa?"کمتر از یک میلی‌ثانیه":"Under one millisecond";
  if(seconds<60m)return Number(seconds)+(fa?" ثانیه":" s");
  decimal whole=Math.Ceiling(seconds),days=Math.Floor(whole/86400m),rest=whole-days*86400m;
  string clock=((int)Math.Floor(rest/3600m)).ToString("00",CultureInfo.InvariantCulture)+":"+
   ((int)Math.Floor(rest/60m)%60).ToString("00",CultureInfo.InvariantCulture)+":"+((int)(rest%60m)).ToString("00",CultureInfo.InvariantCulture);
  return days==0?clock:Number(days)+(fa?" روز و ":" d ")+clock;
 }
}
}
