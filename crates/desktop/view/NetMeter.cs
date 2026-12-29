using System;
using System.Collections.Generic;
using System.Globalization;
using System.Text;

namespace RustDeck {
 public enum MeterState { Idle, Baseline, Measuring, Gap, CounterReset, Paused, Unavailable }
 // Which direction the usage budget counts.
 public enum MeterCount { Both, Download, Upload }

 // One rated interval. Times are monotonic seconds, never clock time. Rates are bytes per second.
 public sealed class MeterSample {
  public double At,Seconds,Down,Up;
  public bool Break; // Not continuous with the sample before it.
 }
 public sealed class MeterBucket {
  public int Slot;
  public double Down,Up; // Highest rate inside the bucket.
  public bool Break;
 }
 public sealed class MeterWindow {
  public int Count;
  public double Seconds,AverageDown,AverageUp,PeakDown,PeakUp;
 }
 public sealed class MeterRequest {
  public readonly string Adapter;
  internal MeterRequest(string adapter){Adapter=adapter;}
 }

 // All arithmetic of the traffic page. No WPF, no timers, no storage, no identifiers in any output.
 public sealed class NetMeter {
  public const int Capacity=3600,Points=60;
  public const double MinimumSeconds=.5,MaximumRateSeconds=4;
  const double ImplausibleBytesPerSecond=125e9; // 1 Tbit/s

  readonly List<MeterSample> samples=new List<MeterSample>();
  MeterRequest pending;
  bool based,dropped,broken=true;
  ulong baseRx,baseTx,oldRx,oldTx;
  double baseAt,oldAt,summaryAt=double.NegativeInfinity;
  int noticed;

  public string Adapter{get;private set;}
  public MeterState State{get;private set;}
  public double Clock{get;private set;} // Time of the newest accepted reading.
  public double TotalDown{get;private set;}
  public double TotalUp{get;private set;}
  public double UnratedBytes{get;private set;} // Counted across gaps; part of the totals, not of any rate.
  public double MeasuredSeconds{get;private set;}
  public double PeakDown{get;private set;}
  public double PeakUp{get;private set;}
  double ratedDown,ratedUp;
  public double AverageDown{get{return MeasuredSeconds>0?ratedDown/MeasuredSeconds:0;}}
  public double AverageUp{get{return MeasuredSeconds>0?ratedUp/MeasuredSeconds:0;}}
  public IList<MeterSample> Samples{get{return samples.AsReadOnly();}}
  public bool HasData{get{return samples.Count>0||TotalDown+TotalUp>0;}}
  // Kept across sessions until the user changes it.
  public double BudgetBytes{get;set;}
  public MeterCount Counting{get;set;}

  public void Select(string adapter){
   if(adapter==Adapter)return;
   Reset();Adapter=adapter;
  }
  public void Reset(){
   samples.Clear();pending=null;based=dropped=false;broken=true;noticed=0;
   Clock=TotalDown=TotalUp=UnratedBytes=MeasuredSeconds=PeakDown=PeakUp=ratedDown=ratedUp=0;
   summaryAt=double.NegativeInfinity;State=MeterState.Idle;
  }
  // Bytes moved while paused are not counted: the next reading is a new baseline.
  public void Pause(){
   pending=null;based=dropped=false;broken=true;
   if(State!=MeterState.Idle&&State!=MeterState.Unavailable)State=MeterState.Paused;
  }
  // Null while a reply is still outstanding.
  public MeterRequest Begin(){
   if(pending!=null)return null;
   return pending=new MeterRequest(Adapter);
  }
  public bool Fail(MeterRequest request){
   if(request==null||request!=pending)return false;
   Pause();State=MeterState.Unavailable;return true;
  }
  // False for a duplicate reply or one from before a pause, reset or adapter change.
  public bool Complete(MeterRequest request,double now,ulong rx,ulong tx){
   if(request==null||request!=pending)return false;
   pending=null;
   if(!based){Base(now,rx,tx);State=MeterState.Baseline;return true;}
   if(dropped){
    // Both counters are back above the values before the drop: it was a bad reading, not a reset.
    if(rx>=oldRx&&tx>=oldTx){baseRx=oldRx;baseTx=oldTx;baseAt=oldAt;}
    dropped=false;
   }
   if(rx<baseRx||tx<baseTx){
    // Reset, driver restart or 32-bit rollover. The amount is unknown, so nothing is counted.
    oldRx=baseRx;oldTx=baseTx;oldAt=baseAt;dropped=true;
    Base(now,rx,tx);broken=true;State=MeterState.CounterReset;return true;
   }
   double seconds=now-baseAt;
   // A standing clock or a doubled tick: keep the baseline, so the bytes arrive with the next reading.
   if(seconds>=0&&seconds<MinimumSeconds)return true;
   double down=rx-baseRx,up=tx-baseTx;
   if(seconds>0&&Math.Max(down,up)/seconds>ImplausibleBytesPerSecond){
    Base(now,rx,tx);broken=true;State=MeterState.CounterReset;return true;
   }
   Base(now,rx,tx);
   TotalDown+=down;TotalUp+=up;
   if(seconds<0||seconds>MaximumRateSeconds){
    // Sleep, a minimised window or a stalled worker: real bytes, no honest rate.
    UnratedBytes+=down+up;broken=true;State=MeterState.Gap;return true;
   }
   var sample=new MeterSample{At=now,Seconds=seconds,Down=down/seconds,Up=up/seconds,Break=broken};
   broken=false;
   if(samples.Count==Capacity)samples.RemoveAt(0);
   samples.Add(sample);
   MeasuredSeconds+=seconds;ratedDown+=down;ratedUp+=up;
   PeakDown=Math.Max(PeakDown,sample.Down);PeakUp=Math.Max(PeakUp,sample.Up);
   State=MeterState.Measuring;return true;
  }
  void Base(double now,ulong rx,ulong tx){
   based=true;baseAt=now;baseRx=rx;baseTx=tx;Clock=Math.Max(Clock,now);
  }

  // The rate of the newest interval, unknown after a gap or reset.
  public MeterSample Current{get{
   if(samples.Count==0||(State!=MeterState.Measuring&&State!=MeterState.Paused))return null;
   return samples[samples.Count-1];
  }}

  // Bucket numbers are aligned to the width, so a drawn peak does not move between buckets.
  int Slot(MeterSample s,double window){
   double width=window/Points;
   return (int)(Math.Floor(s.At/width)-Math.Floor(Clock/width))+Points-1;
  }
  List<MeterSample> Visible(double window){
   var list=new List<MeterSample>();
   foreach(var s in samples){int slot=Slot(s,window);if(slot>=0&&slot<Points)list.Add(s);}
   return list;
  }
  public List<MeterBucket> Buckets(double window){
   var list=new List<MeterBucket>();MeterBucket last=null;
   foreach(var s in Visible(window)){
    int slot=Slot(s,window);
    if(last==null||last.Slot!=slot){last=new MeterBucket{Slot=slot};list.Add(last);}
    last.Down=Math.Max(last.Down,s.Down);last.Up=Math.Max(last.Up,s.Up);last.Break|=s.Break;
   }
   return list;
  }
  public MeterWindow Window(double window){
   var w=new MeterWindow();double down=0,up=0;
   foreach(var s in Visible(window)){
    w.Count++;w.Seconds+=s.Seconds;down+=s.Down*s.Seconds;up+=s.Up*s.Seconds;
    w.PeakDown=Math.Max(w.PeakDown,s.Down);w.PeakUp=Math.Max(w.PeakUp,s.Up);
   }
   if(w.Seconds>0){w.AverageDown=down/w.Seconds;w.AverageUp=up/w.Seconds;}
   return w;
  }

  double Counted(double down,double up){
   return Counting==MeterCount.Download?down:Counting==MeterCount.Upload?up:down+up;
  }
  public double Used{get{return Counted(TotalDown,TotalUp);}}
  public double Remaining{get{return Math.Max(0,BudgetBytes-Used);}}
  public double Ratio{get{return BudgetBytes>0?Used/BudgetBytes:0;}}
  // Seconds until the budget at the average of the last minute, or null when there is no estimate.
  public double? SecondsToBudget(){
   if(BudgetBytes<=0||Remaining<=0||State!=MeterState.Measuring)return null;
   double bytes=0,seconds=0;
   for(int i=samples.Count-1;i>=0&&samples[i].At>Clock-60;i--){
    var s=samples[i];seconds+=s.Seconds;bytes+=Counted(s.Down,s.Up)*s.Seconds;
   }
   if(seconds<5||bytes<=0)return null;
   return Remaining/(bytes/seconds);
  }
  // 50, 80 or 100 the first time the session passes it, otherwise 0.
  public int NewNotice(){
   int level=Ratio>=1?100:Ratio>=.8?80:Ratio>=.5?50:0;
   if(level<=noticed)return 0;
   return noticed=level;
  }
  // Lets the spoken summary change at most every ten seconds. Text without data does not start the clock.
  public bool SummaryDue(double now){
   if(now-summaryAt<10)return false;
   if(samples.Count>0)summaryAt=now;
   return true;
  }

  public static bool TryAmount(string text,bool gigabytes,out double bytes){
   bytes=0;if(text==null)return false;
   var latin=new StringBuilder();
   foreach(char c in text.Trim())
    latin.Append(c>='۰'&&c<='۹'?(char)('0'+c-'۰'):c>='٠'&&c<='٩'?(char)('0'+c-'٠'):c=='٫'?'.':c);
   double n;
   if(!double.TryParse(latin.ToString(),NumberStyles.AllowDecimalPoint,CultureInfo.InvariantCulture,out n))return false;
   double value=n*(gigabytes?1e9:1e6);
   if(!(value>=1e6&&value<=1e15))return false;
   bytes=value;return true;
  }
  static string Scaled(double value,string[] units){
   int i=0;while(value>=999.5&&i<units.Length-1){value/=1000;i++;}
   return value.ToString(i==0||value>=99.95?"0":value>=9.995?"0.0":"0.00",CultureInfo.InvariantCulture)+" "+units[i];
  }
  public static string Size(double bytes){return Scaled(bytes,new[]{"B","kB","MB","GB","TB"});}
  public static string Rate(double bytesPerSecond,bool bytes){
   return bytes?Scaled(bytesPerSecond,new[]{"B/s","kB/s","MB/s","GB/s","TB/s"}):
    Scaled(bytesPerSecond*8,new[]{"bit/s","kbit/s","Mbit/s","Gbit/s","Tbit/s"});
  }
  // Top of the chart: 1, 2 or 5 times a power of ten in the shown unit, returned in bytes per second.
  public static double Scale(double peakBytesPerSecond,bool bytes){
   double factor=bytes?1:8,value=Math.Max(1000,peakBytesPerSecond*factor);
   double step=Math.Pow(10,Math.Floor(Math.Log10(value)));
   double top=value<=step?step:value<=2*step?2*step:value<=5*step?5*step:10*step;
   return top/factor;
  }

  // A cell that a spreadsheet could run as a formula is made plain text.
  public static string Cell(string value){
   if(string.IsNullOrEmpty(value))return "";
   if("=+-@\t\r\n".IndexOf(value[0])>=0)value="'"+value;
   if(value.IndexOfAny(new[]{',','"','\r','\n'})>=0)value="\""+value.Replace("\"","\"\"")+"\"";
   return value;
  }
  static void Row(StringBuilder text,params string[] cells){
   for(int i=0;i<cells.Length;i++){if(i>0)text.Append(',');text.Append(Cell(cells[i]));}
   text.Append("\r\n");
  }
  static string Number(double n){return n.ToString("0.###",CultureInfo.InvariantCulture);}
  public string Csv(double window){
   var text=new StringBuilder();
   Row(text,"window_second","interval_seconds","download_bytes_per_second","upload_bytes_per_second");
   var list=Visible(window);
   double start=list.Count>0?list[0].At-list[0].Seconds:0;
   foreach(var s in list)Row(text,Number(Math.Max(0,s.At-start)),Number(s.Seconds),Number(s.Down),Number(s.Up));
   return text.ToString();
  }
  public string Summary(double window,bool bytes,bool persian){
   var w=Window(window);var text=new StringBuilder();
   Action<string,string,string> line=(en,fa,value)=>Row(text,persian?fa:en,value);
   Func<double,bool,string> rate=(n,known)=>known?Rate(n,bytes):"—";
   line("Window (minutes)","بازه (دقیقه)",Number(window/60));
   line("Measured in window (seconds)","اندازه‌گیری‌شده در بازه (ثانیه)",Number(Math.Round(w.Seconds)));
   line("Window download average","میانگین دانلود بازه",rate(w.AverageDown,w.Count>0));
   line("Window download peak","اوج دانلود بازه",rate(w.PeakDown,w.Count>0));
   line("Window upload average","میانگین آپلود بازه",rate(w.AverageUp,w.Count>0));
   line("Window upload peak","اوج آپلود بازه",rate(w.PeakUp,w.Count>0));
   line("Session downloaded","دانلود جلسه",Size(TotalDown));
   line("Session uploaded","آپلود جلسه",Size(TotalUp));
   line("Session measured (seconds)","زمان اندازه‌گیری جلسه (ثانیه)",Number(Math.Round(MeasuredSeconds)));
   line("Counted across gaps without a rate","شمرده‌شده در وقفه‌ها بدون نرخ",Size(UnratedBytes));
   return text.ToString();
  }
 }
}
