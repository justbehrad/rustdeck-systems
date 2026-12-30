$global:ErrorActionPreference='Continue';$ErrorActionPreference='Continue'
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
"--- offline network tests"; try{./tests/network/run.ps1}catch{"FAILED: $_"}
"--- pages"; try{./tests/network/pages.ps1 -Pictures lab-out}catch{"FAILED: $_"}
"--- acceptance"; try{./tests/acceptance/capture.ps1}catch{"FAILED: $_"}
"--- updater"; try{./tests/acceptance/UpdaterTests.ps1}catch{"FAILED: $_"}
"--- native read tests"; cargo test -p deck-windows --locked -- --ignored --skip live_write_and_restore --nocapture --test-threads=1 2>&1|Select-String 'readable|agree|FAILED|panicked|test result|^\d+(\.\d+)?(ms|µs|s) '
"--- catalog"; python scripts/catalog-docs.py --check; "exit $LASTEXITCODE"
$exe=(Get-ChildItem target\release\*.exe | Where-Object { $_.Name -match 'console' } | Select-Object -First 1).FullName
$c=(& $exe controls --json|ConvertFrom-Json); "controls: $($c.Count), duplicates: $(@($c|Group-Object id|Where-Object Count -gt 1).Count), without title: $(@($c|Where-Object{!$_.title}).Count)"
$w=[Diagnostics.Stopwatch]::StartNew();$read=0;$other=@{};foreach($x in $c){ $o=(& $exe get $x.id --json 2>&1|Out-String); if($LASTEXITCODE -eq 0){$read++}else{$other["$LASTEXITCODE"]=1+$other["$LASTEXITCODE"]} }; "readable by the console: $read of $($c.Count), others by exit code: $(($other.GetEnumerator()|ForEach-Object{"$($_.Key)=$($_.Value)"}) -join ' '), $($w.Elapsed.TotalSeconds.ToString('0')) s"
Get-ChildItem .cache -Recurse -Filter *.png -ErrorAction SilentlyContinue|Where-Object{$_.Name -in 'all-controls.png','home.png'}|ForEach-Object{Copy-Item $_.FullName "lab-out/acceptance-$($_.Name)"}
