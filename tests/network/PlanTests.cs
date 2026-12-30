// sources: NetPlan.cs, NetPlanText.cs
using System;
using RustDeck;

static class PlanTests {
 static int failed;
 static void Is(object actual,object expected,string what){
  if(!Object.Equals(actual,expected)){failed++;Console.WriteLine(what+": expected "+expected+", got "+actual);}
 }
 static decimal Read(string text){
  decimal v;Is(NetPlan.Read(text,NetPlan.Smallest,NetPlan.Largest,out v),NetPlan.Input.Ok,"read "+text);return v;
 }
 static int Main(){
  Is(NetPlan.Factor(4),1000000000000m,"TB");
  Is(NetPlan.Factor(8),1099511627776m,"TiB");
  Is(NetPlan.Factor(5),1024m,"KiB");
  Is(NetPlan.BitsPerSecond(1,2,false),1000000m,"Mbit");
  Is(NetPlan.BitsPerSecond(1,6,true),8388608m,"MiB/s");

  Is(Read("۱۲٫۵"),12.5m,"Persian digits");
  Is(Read("١٠٠"),100m,"Arabic digits");
  decimal v;
  foreach(string bad in new[]{"-1","1e3","1,000","NaN","Infinity","1.2.3","abc"})
   Is(NetPlan.Read(bad,NetPlan.Smallest,NetPlan.Largest,out v),NetPlan.Input.Invalid,bad);
  Is(NetPlan.Read("0",NetPlan.Smallest,NetPlan.Largest,out v),NetPlan.Input.Range,"zero");
  Is(NetPlan.Read("1000000001",NetPlan.Smallest,NetPlan.Largest,out v),NetPlan.Input.Range,"too large");
  Is(NetPlan.Read("  ",0,1,out v),NetPlan.Input.Empty,"empty");

  // 1 GB at 100 Mbit/s is 80 s; the three unknowns agree with each other.
  var time=NetPlan.Calculate(NetPlan.Solve.Duration,1000000000m,100000000m,0,0);
  Is(time.Seconds,80m,"duration");
  Is(NetPlan.Calculate(NetPlan.Solve.Size,0,100000000m,80,0).Bytes,1000000000m,"size");
  Is(NetPlan.Calculate(NetPlan.Solve.Speed,1000000000m,0,80,0).LineBits,100000000m,"speed");
  Is(NetPlan.Calculate(NetPlan.Solve.Duration,1000000000m,100000000m,0,20).Seconds,100m,"overhead slows");
  Is(NetPlan.Calculate(NetPlan.Solve.Size,0,100000000m,100,20).Bytes,1000000000m,"overhead size");
  Is(NetPlan.Calculate(NetPlan.Solve.Speed,1000000000m,0,100,20).LineBits,100000000m,"overhead speed");
  Is(NetPlan.Calculate(NetPlan.Solve.Duration,1,1,0,91),null,"overhead limit");

  // The extremes either give a positive number or nothing.
  var huge=NetPlan.Bytes(NetPlan.Largest,8);
  var slow=NetPlan.BitsPerSecond(NetPlan.Smallest,0,false);
  Is(NetPlan.Calculate(NetPlan.Solve.Duration,huge,slow,0,90),null,"overflow duration");
  Is(NetPlan.Calculate(NetPlan.Solve.Size,0,NetPlan.BitsPerSecond(NetPlan.Largest,8,true),NetPlan.Seconds(NetPlan.Largest,3),0),null,"overflow size");
  var tiny=NetPlan.Calculate(NetPlan.Solve.Duration,NetPlan.Smallest,NetPlan.BitsPerSecond(NetPlan.Largest,8,true),0,0);
  Is(tiny!=null&&tiny.Seconds>0,true,"tiny duration kept");
  Is(NetPlan.Duration(tiny.Seconds,false),"Under one millisecond","tiny duration text");

  var cap=NetPlan.Monthly(NetPlan.Bytes(300,3),100000000m,NetPlan.Bytes(3,3),0);
  Is(cap.Seconds,24000m,"allowance time");
  Is(cap.BytesPerDay,10000000000m,"per day");
  Is(cap.Percent,1m,"percent");
  Is(NetPlan.Monthly(0,1,1,0),null,"no allowance");

  Is(NetPlan.Number(0.000001234567m),"0.00000123","small number");
  Is(NetPlan.Number(1234567.89m),"1,234,567.89","large number");
  Is(NetPlan.Plain(1234.5m),"1234.5","plain");
  Is(NetPlan.Size(1536m,true),"1.5 KiB","binary size");
  Is(NetPlan.Size(1500000m,false),"1.5 MB","decimal size");
  Is(NetPlan.Size(12m,true),"12 B","bytes");
  Is(NetPlan.Speed(8000000m,2,true),"1 MB/s","byte rate");
  Is(NetPlan.Speed(1048576m,6,false),"1 Mibit/s","binary bit rate");
  Is(NetPlan.Duration(1.5m,false),"1.5 s","seconds");
  Is(NetPlan.Duration(90061m,false),"1 d 01:01:01","days");
  Is(NetPlan.Duration(3599.2m,false),"01:00:00","round up");
  return failed==0?0:1;
 }
}
