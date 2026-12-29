$f=(Resolve-Path tests/acceptance/Capture.cs).Path
$s=[IO.File]::ReadAllText($f)
$old='for(int j=0;j<6;j++)tests.Enqueue(()=>{});tests.Enqueue(()=>Send("net:3"));'
$new=@'
for(int j=0;j<14;j++)tests.Enqueue(()=>{});
  tests.Enqueue(()=>{if(usage.Samples.Count<1)throw new Exception("No traffic samples "+usage.State);ownBudget=false;budgetMb=50;RefreshBudget();Preview(true);});
  tests.Enqueue(()=>{mainScroll.ScrollToTop();Capture("meter-wide-a");mainScroll.ScrollToVerticalOffset(420);Capture("meter-wide-b");mainScroll.ScrollToEnd();Capture("meter-wide-c");});
  tests.Enqueue(()=>{Preview(false);Width=360;});
  tests.Enqueue(()=>{for(int k=0;k<4;k++){mainScroll.ScrollToVerticalOffset(150+k*520);Capture("meter-narrow-"+k);}Width=1280;});
  tests.Enqueue(()=>Send("net:3"));
'@
if(!$s.Contains($old)){throw 'anchor missing'}
[IO.File]::WriteAllText($f,$s.Replace($old,$new))
New-Item lab-out -ItemType Directory -Force | Out-Null
try{ ./tests/acceptance/capture.ps1; "capture ok" }catch{ "capture FAILED: $_" }
Get-ChildItem .cache/qa-*/meter-*.png | Copy-Item -Destination lab-out
