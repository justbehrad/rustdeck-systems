# Disposable lab machine only: the reason a normal user sees, then the read-only access test.
$exe=(Get-ChildItem target\release\*console*.exe | Select-Object -First 1).FullName
$dir=(New-Item -ItemType Directory -Force C:\deck).FullName; Copy-Item $exe $dir\d.exe; icacls $dir /grant 'Users:(OI)(CI)F' | Out-Null
$lines=@('@echo off','set LOCALAPPDATA=C:\deck')
foreach($s in 'power.modePlugged 0','power.criticalLevelBattery 6','power.plan Balanced'){ $lines+="C:\deck\d.exe --json set $s --apply"; $lines+='echo exit %errorlevel%' }
$lines+='echo done'; $lines | Set-Content -Encoding ascii $dir\t.cmd
runas /machine:amd64 /trustlevel:0x20000 "cmd /c C:\deck\t.cmd > C:\deck\o.txt 2>&1" | Out-Null
for($i=0;$i -lt 40 -and -not ((Test-Path $dir\o.txt) -and ((Get-Content $dir\o.txt) -match '^done'));$i++){Start-Sleep -Milliseconds 500}
"normal user on a server:"; Get-Content $dir\o.txt | ForEach-Object { if($_ -match '"error":"(.*?)"'){$Matches[1]}else{$_} }
"active plan: $(powercfg /getactivescheme)"
cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_power_indexes 2>&1 | Select-String 'power|readable|test result' | ForEach-Object { $_.Line }
& $exe --json search 'power plan' | ConvertFrom-Json | Select-Object -First 3 | ForEach-Object { "search: $($_.id) $($_.title)" }
