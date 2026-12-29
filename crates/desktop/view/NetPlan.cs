using System;
using System.Globalization;

namespace RustDeck {
// Transfer arithmetic in decimal. No WPF, files or network. A value that cannot be computed is reported, never shown.
public static class NetPlan {
 // Size units, and the prefixes of speed units: powers of 1000, then powers of 1024.
 public static readonly string[] Units={"B","kB","MB","GB","TB","KiB","MiB","GiB","TiB"};
 public const decimal Smallest=0.000001m,Largest=1000000000m,MostOverhead=90m;
 public const int MonthDays=30;
 public enum Solve{Duration,Size,Speed}
 public enum Input{Ok,Empty,Invalid,Range}

 public static decimal Factor(int unit){
  if(unit<0||unit>=Units.Length)throw new ArgumentOutOfRangeException("unit");
  decimal step=unit<5?1000m:1024m,result=1m;
  for(int n=unit<5?unit:unit-4;n>0;n--)result*=step;
  return result;
 }
 static decimal TimeFactor(int unit){return new[]{1m,60m,3600m,86400m}[unit];}

 // Accepts Latin, Persian and Arabic digits with a point or the Persian decimal mark. No grouping, sign or exponent.
 public static Input Read(string text,decimal low,decimal high,out decimal value){
  value=0;
  if(text==null||text.Trim().Length==0)return Input.Empty;
  char[] chars=text.Trim().ToCharArray();
  if(chars.Length>20)return Input.Invalid;
  for(int i=0;i<chars.Length;i++){
   char c=chars[i];
   if(c>='۰'&&c<='۹')chars[i]=(char)('0'+(c-'۰'));
   else if(c>='٠'&&c<='٩')chars[i]=(char)('0'+(c-'٠'));
   else if(c=='٫')chars[i]='.';
  }
  if(!Decimal.TryParse(new string(chars),NumberStyles.AllowDecimalPoint,CultureInfo.InvariantCulture,out value))return Input.Invalid;
  return value<low||value>high?Input.Range:Input.Ok;
 }
 public static decimal Bytes(decimal value,int unit){return value*Factor(unit);}
 public static decimal BitsPerSecond(decimal value,int prefix,bool bytes){return value*Factor(prefix)*(bytes?8m:1m);}
 public static decimal Seconds(decimal value,int timeUnit){return value*TimeFactor(timeUnit);}

 public sealed class Transfer {
  public decimal Bytes,LineBits,Seconds;
 }
 // Overhead is the share of the line speed that carries no file data. The two given values must be positive.
 // Returns null when an answer is outside what decimal can hold.
 public static Transfer Calculate(Solve solve,decimal bytes,decimal lineBits,decimal seconds,decimal overhead){
  if(overhead<0||overhead>MostOverhead)return null;
  try{
   decimal share=(100m-overhead)/100m;
   var t=new Transfer{Bytes=bytes,LineBits=lineBits,Seconds=seconds};
   if(solve==Solve.Duration)t.Seconds=bytes*8m/(lineBits*share);
   else if(solve==Solve.Size)t.Bytes=lineBits*share*seconds/8m;
   else t.LineBits=bytes*8m/seconds/share;
   return t.Bytes>0&&t.LineBits>0&&t.Seconds>0?t:null;
  }catch(OverflowException){return null;}catch(DivideByZeroException){return null;}
 }
 public sealed class Allowance {
  public decimal Seconds,BytesPerDay;
  public decimal? Percent; // Of the allowance, used by this transfer including overhead.
 }
 public static Allowance Monthly(decimal allowanceBytes,decimal lineBits,decimal transferBytes,decimal overhead){
  if(allowanceBytes<=0||lineBits<=0||overhead<0||overhead>MostOverhead)return null;
  try{
   var a=new Allowance{Seconds=allowanceBytes*8m/lineBits,BytesPerDay=allowanceBytes/MonthDays};
   if(transferBytes>0){
    try{a.Percent=transferBytes/((100m-overhead)/100m)/allowanceBytes*100m;}catch(OverflowException){}
   }
   return a;
  }catch(OverflowException){return null;}
 }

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
