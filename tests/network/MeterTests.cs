// sources: NetMeter.cs
using System;
using System.Globalization;
using System.Threading;
using RustDeck;

static class MeterTests {
 static int failed;
 static void Check(bool ok,string name){if(!ok){failed++;Console.WriteLine("FAIL "+name);}}
 static bool Near(double a,double b){return Math.Abs(a-b)<1e-6*Math.Max(1,Math.Abs(b));}
 static bool Read(NetMeter m,double now,ulong rx,ulong tx){return m.Complete(m.Begin(),now,rx,tx);}
 static NetMeter New(){var m=new NetMeter();m.Select("a");return m;}

 static int Main(){
  Thread.CurrentThread.CurrentCulture=new CultureInfo("de-DE");
  var m=New();
  Read(m,10,5000,900);
  Check(m.State==MeterState.Baseline&&m.Current==null&&m.TotalDown==0,"first reading is a baseline");
  Read(m,11,6000,1100);
  Check(m.State==MeterState.Measuring&&Near(m.Current.Down,1000)&&Near(m.Current.Up,200)&&m.TotalUp==200,"rate");
  Read(m,13,10000,1100);
  Check(Near(m.AverageDown,5000/3.0)&&Near(m.PeakDown,2000)&&Near(m.PeakUp,200),"average and peak");

  // Sleep or a long gap: the bytes count, no rate appears.
  Read(m,3613,1000010000,2100);
  Check(m.State==MeterState.Gap&&Near(m.TotalDown,1000005000)&&m.Samples.Count==2&&m.Current==null&&Near(m.PeakDown,2000)&&Near(m.UnratedBytes,1000001000),"gap bytes counted without a rate");
  Read(m,3614,1000011000,2100);
  Check(m.Samples[2].Break&&!m.Samples[1].Break,"a gap breaks the line");

  // Clock standing still or doubled tick keeps the baseline.
  double before=m.TotalDown;
  Read(m,3614,1000012000,2100);Read(m,3614.1,1000013000,2100);
  Check(m.TotalDown==before&&m.Samples.Count==3,"standing clock adds nothing yet");
  Read(m,3615,1000014000,2100);
  Check(Near(m.TotalDown,before+3000)&&Near(m.Current.Down,3000),"its bytes arrive with the next reading");

  // Decreasing counters, one direction only, and 32-bit rollover.
  m=New();Read(m,0,4294967000UL,100);Read(m,1,4294967200UL,200);
  Read(m,2,500,300);
  Check(m.State==MeterState.CounterReset&&m.TotalDown==200&&m.TotalUp==100&&m.PeakDown==200,"rollover is a reset");
  Read(m,3,1500,400);
  Check(Near(m.Current.Down,1000)&&m.TotalDown==1200&&m.TotalUp==200,"counting continues after a reset");
  m=New();Read(m,0,0,0);Read(m,1,5000000000UL,10);Read(m,2,0,0);
  Check(m.State==MeterState.CounterReset,"zero reading");
  Read(m,3,5000001000UL,10);
  Check(m.TotalDown==5000001000d&&Near(m.PeakDown,5000000000d)&&Near(m.Samples[1].Down,500),"a bad zero reading makes no spike");
  m=New();Read(m,0,0,0);Read(m,1,ulong.MaxValue,0);
  Check(m.TotalDown==0&&m.Samples.Count==0,"implausible jump is not counted");

  // Pause and resume.
  m=New();Read(m,0,0,0);Read(m,1,100,0);m.Pause();
  Check(m.State==MeterState.Paused&&m.Current!=null,"paused keeps last sample");
  Read(m,50,100000,0);Read(m,51,100100,0);
  Check(m.TotalDown==200&&m.Samples[1].Break,"bytes while paused are not counted");

  // Delayed, duplicate, old session and other adapter replies.
  m=New();var first=m.Begin();
  Check(m.Begin()==null,"one request at a time");
  Check(m.Complete(first,0,10,10)&&!m.Complete(first,1,999,999)&&m.TotalDown==0,"duplicate reply");
  var old=m.Begin();m.Reset();
  Check(!m.Complete(old,2,50,50)&&m.State==MeterState.Idle,"reply from an old session");
  old=m.Begin();m.Pause();var next=m.Begin();
  Check(!m.Complete(old,3,50,50)&&!m.Fail(old)&&m.Complete(next,4,50,50),"reply from before a pause");
  Read(m,5,60,60);old=m.Begin();m.Select("b");
  Check(!m.Complete(old,6,900,900)&&m.TotalDown==0&&m.Samples.Count==0&&m.Adapter=="b","adapter change");
  Check(!m.Complete(null,6,1,1),"no request");
  Check(m.Fail(m.Begin())&&m.State==MeterState.Unavailable,"failure");

  // Memory limit, windows and buckets.
  m=New();ulong rx=0;
  for(int i=0;i<=5000;i++){rx+=i==4990?9000UL:100UL;Read(m,i,rx,0);}
  Check(m.Samples.Count==3600,"at most 3600 samples");
  foreach(double window in new double[]{60,300,900,3600}){
   var buckets=m.Buckets(window);double peak=0;
   foreach(var b in buckets)peak=Math.Max(peak,b.Down);
   Check(buckets.Count<=60&&buckets.Count>=59&&peak==9000&&buckets[buckets.Count-1].Slot==59,"buckets keep the peak "+window);
  }
  var w=m.Window(60);
  Check(w.Count==60&&w.PeakDown==9000&&Near(w.AverageDown,(59*100+9000)/60.0),"window values");
  Check(m.Window(3600).Count<=3600&&m.Window(3600).Count>=3540,"hour window");

  // Budget.
  m=New();m.BudgetBytes=10000;m.Counting=MeterCount.Download;
  Read(m,0,0,0);
  Check(m.SecondsToBudget()==null&&m.NewNotice()==0,"no estimate yet");
  for(int i=1;i<=5;i++)Read(m,i,(ulong)(i*1000),(ulong)(i*7000));
  Check(m.Used==5000&&m.Remaining==5000&&Near(m.SecondsToBudget().Value,5),"estimate from download only");
  Check(m.NewNotice()==50&&m.NewNotice()==0,"50 once");
  m.Counting=MeterCount.Upload;
  Check(m.Used==35000&&m.NewNotice()==100&&m.NewNotice()==0&&m.SecondsToBudget()==null,"upload only, 100 once");
  m.Counting=MeterCount.Both;Check(m.Used==40000,"both");
  m.Reset();Check(m.BudgetBytes==10000&&m.Used==0,"reset keeps the budget");
  Read(m,0,0,0);Read(m,1,0,8500);
  Check(m.NewNotice()==80,"notices reset with the session");
  Read(m,100,0,9000);
  Check(m.Used==9000&&m.SecondsToBudget()==null,"gap counts to the budget, no estimate");

  double bytes;
  Check(NetMeter.TryAmount("۱٫۵",true,out bytes)&&bytes==1.5e9,"Persian amount");
  Check(NetMeter.TryAmount(" ٢٥٠ ",false,out bytes)&&bytes==250e6,"Arabic digits");
  foreach(string bad in new[]{"","0","-5","1,5","abc","1e9","99999999999"})
   Check(!NetMeter.TryAmount(bad,true,out bytes),"rejects "+bad);

  Check(NetMeter.Rate(125,false)=="1.00 kbit/s"&&NetMeter.Rate(1500000,true)=="1.50 MB/s"&&NetMeter.Rate(0,false)=="0 bit/s","units");
  Check(NetMeter.Size(999.9e3)=="1.00 MB"&&NetMeter.Size(12)=="12 B","sizes");
  Check(NetMeter.Scale(0,false)==125&&NetMeter.Scale(3000,true)==5000&&NetMeter.Scale(1000000,false)==1250000,"scale");

  // Summary speaks at most every ten seconds.
  m=New();Check(m.SummaryDue(0)&&m.SummaryDue(1),"empty summary");
  Read(m,0,0,0);Read(m,1,1500,0);
  Check(m.SummaryDue(2)&&!m.SummaryDue(11)&&m.SummaryDue(12),"ten seconds");

  // Export.
  Check(NetMeter.Cell("=1+1")=="'=1+1"&&NetMeter.Cell("-1")=="'-1"&&NetMeter.Cell("\tx")=="'\tx"&&NetMeter.Cell("@a")=="'@a"&&NetMeter.Cell("+")=="'+"&&NetMeter.Cell("a,b")=="\"a,b\"","formula guard");
  m=New();m.Select("{SECRET-GUID}");Read(m,987654,0,0);Read(m,987655.5,1500,3);
  string csv=m.Csv(60);
  Check(csv=="window_second,interval_seconds,download_bytes_per_second,upload_bytes_per_second\r\n1.5,1.5,1000,2\r\n","invariant csv without identifiers: "+csv);
  foreach(bool persian in new[]{false,true}){
   string summary=m.Summary(300,false,persian);
   Check(!summary.Contains("SECRET")&&!summary.Contains("987")&&summary.Contains("8.00 kbit/s"),"summary");
   foreach(string line in summary.Split(new[]{"\r\n"},StringSplitOptions.RemoveEmptyEntries))
    foreach(string cell in line.Split(','))Check("=+-@\t".IndexOf(cell[0])<0,"cell "+cell);
  }
  return failed==0?0:1;
 }
}
