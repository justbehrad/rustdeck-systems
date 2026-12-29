# Disposable lab machine only: are administrator rights needed? Then the read times.
$ErrorActionPreference='Continue'
$exe=(Get-ChildItem target\release\*console*.exe | Select-Object -First 1).FullName
$dir=(New-Item -ItemType Directory -Force C:\deck).FullName; Copy-Item $exe $dir\d.exe; icacls $dir /grant 'Users:(OI)(CI)F' | Out-Null
@'
$t='[DllImport("powrprof.dll")] public static extern uint PowerSetUserConfiguredACPowerMode(ref Guid g);[DllImport("powrprof.dll")] public static extern uint PowerGetUserConfiguredACPowerMode(out Guid g);[DllImport("powrprof.dll")] public static extern uint PowerSetActiveScheme(IntPtr k, ref Guid g);[DllImport("powrprof.dll")] public static extern uint PowerWriteDCValueIndex(IntPtr k, ref Guid s, ref Guid g, ref Guid p, uint v);[DllImport("powrprof.dll")] public static extern uint PowerSettingAccessCheck(uint a, ref Guid g);'
$P=Add-Type -MemberDefinition $t -Name P -Namespace X -PassThru
$z=[IntPtr]::Zero; $m=[Guid]'961cc777-2547-4f9d-8174-7d86181b8a7a'; $n=[Guid]::NewGuid()
$h=[Guid]'8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c'; $b=[Guid]'381b4222-f694-41f0-9685-ff5bb260df2e'; $g=[Guid]'e73a048d-bf27-4f12-9731-8b2076e8891f'; $l=[Guid]'9a66d8d7-4ff7-4ef9-b5a2-5a326ca2a469'
"api mode set $($P::PowerSetUserConfiguredACPowerMode([ref]$m)) get $($P::PowerGetUserConfiguredACPowerMode([ref]$n)) $n"
"api level write $($P::PowerWriteDCValueIndex($z,[ref]$h,[ref]$g,[ref]$l,6)) check $($P::PowerSettingAccessCheck(1,[ref]$l))"
"api plan set $($P::PowerSetActiveScheme($z,[ref]$b)) back $($P::PowerSetActiveScheme($z,[ref]$h))"
$m=[Guid]::Empty; [void]$P::PowerSetUserConfiguredACPowerMode([ref]$m); [void]$P::PowerWriteDCValueIndex($z,[ref]$h,[ref]$g,[ref]$l,5)
'@ | Set-Content -Encoding utf8 $dir\api.ps1
@'
@echo off
set LOCALAPPDATA=C:\deck
whoami /groups | findstr /c:"S-1-5-32-544" /c:"Mandatory" 
powershell -NoProfile -ExecutionPolicy Bypass -File C:\deck\api.ps1
powercfg /setdcvalueindex SCHEME_CURRENT SUB_BATTERY BATLEVELCRIT 5
echo powercfg write %errorlevel%
C:\deck\d.exe --json get power.modePlugged
C:\deck\d.exe --json set power.modePlugged 0 --apply
echo exit %errorlevel%
C:\deck\d.exe --json set power.criticalLevelBattery 6 --apply
echo exit %errorlevel%
C:\deck\d.exe --json set power.plan Balanced --apply
echo exit %errorlevel%
powercfg /getactivescheme
echo done
'@ | Set-Content -Encoding ascii $dir\t.cmd
function Run($name,$o){ Remove-Item $dir\o.txt -ErrorAction SilentlyContinue; & runas @o "cmd /c C:\deck\t.cmd > C:\deck\o.txt 2>&1" 2>&1 | Out-String | Out-Null; for($i=0;$i -lt 60 -and -not ((Test-Path $dir\o.txt) -and ((Get-Content $dir\o.txt) -match '^done'));$i++){Start-Sleep -Milliseconds 500}; "=== $name"; if(Test-Path $dir\o.txt){ Get-Content $dir\o.txt | ForEach-Object { $_.Substring(0,[Math]::Min(330,$_.Length)) } } else {'nothing'} }
Run 'basic user token' @('/machine:amd64','/trustlevel:0x20000')
"--- after: $(powercfg /getactivescheme)"; powercfg /qh SCHEME_CURRENT SUB_BATTERY BATLEVELCRIT | Select-String 'Current'
powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c
Get-ChildItem -Recurse C:\deck | ForEach-Object { "$($_.FullName) $($_.Length)" } | Select-Object -First 12
"--- read times on this machine"
cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_power_indexes live_reads 2>&1 | Select-String 'power\.|readable|^[0-9.]+.?s ' | ForEach-Object { $_.Line }
