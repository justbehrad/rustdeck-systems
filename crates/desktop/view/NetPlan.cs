using System;
using System.Globalization;

namespace RustDeck {
// Transfer arithmetic in decimal. No WPF, files or network. A value that cannot be computed is reported, never shown.
public static partial class NetPlan {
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
}
}
