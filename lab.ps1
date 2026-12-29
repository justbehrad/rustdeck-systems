# Runs on the disposable lab machine only. Drives the real console and watches with powercfg.
$ErrorActionPreference='Continue'
$exe=(Get-ChildItem target\release\*.exe | Where-Object { $_.Name -match 'console' } | Select-Object -First 1).FullName
if(-not $exe){ "no console binary: $((Get-ChildItem target\release\*.exe).Name -join ' ')"; return }
$bat='e73a048d-bf27-4f12-9731-8b2076e8891f';$slp='238c9fa8-0aad-41ed-83f4-97be242c8f20';$no='fea3413e-7e05-4911-9a71-700331f1c294';$cpu='54533251-82be-4824-96c1-47b60b740d00'
function Deck { $o=(& $exe --json @args 2>&1 | Out-String).Trim(); $script:code=$LASTEXITCODE; try { $j=$o | ConvertFrom-Json; if($j.run){ $script:rid=$j.run.id }; $j } catch { $o } }
function Err($r){ if($r -is [string]){$r}elseif($r.error){$r.error}elseif($r.run){ ($r.run.items | ForEach-Object { "$($_.status) $($_.error)" }) -join '; ' }else{ ($r | ConvertTo-Json -Depth 8 -Compress) } }
function Cfg($g,$p){ $t=(powercfg /qh SCHEME_CURRENT $g $p) -join "`n"; $a=[regex]::Match($t,'Current AC Power Setting Index: 0x([0-9a-f]+)').Groups[1].Value; $d=[regex]::Match($t,'Current DC Power Setting Index: 0x([0-9a-f]+)').Groups[1].Value; "$([Convert]::ToInt64($a,16))/$([Convert]::ToInt64($d,16))" }
function RunId { $script:rid }
$first=Deck set power.lowLevelBattery 15 --apply; $t=($first | ConvertTo-Json -Depth 9 -Compress); "shape: $code $($t.Substring(0,[Math]::Min(620,$t.Length)))"
[void](Deck undo (RunId) --apply); "undo: $code -> low level $(Cfg $bat '8183ba9a-e910-48da-8769-14ae6dc1170a')"
"--- powercfg before | after set | after undo (ac/dc)"
$rows=@(
@('power.lowLevelBattery','15',$bat,'8183ba9a-e910-48da-8769-14ae6dc1170a'),@('power.lowActionBattery','1',$bat,'d8742dcb-3e6a-4b3c-b3fe-374623cdcf06'),@('power.lowNoticeBattery','false',$bat,'bcded951-187b-4d05-bccc-f7e51960c258'),
@('power.criticalLevelBattery','7',$bat,'9a66d8d7-4ff7-4ef9-b5a2-5a326ca2a469'),@('power.criticalActionBattery','Hibernate',$bat,'637ea02f-bbcb-4015-8e2c-a1c7b9c0b546'),
@('power.unattendedSleepPlugged','1800',$slp,'7bc4a2f9-d8fc-4469-b07b-33eb785aaca0'),@('power.unattendedSleepBattery','1800',$slp,'7bc4a2f9-d8fc-4469-b07b-33eb785aaca0'),
@('power.hybridSleepPlugged','false',$slp,'94ac6d29-73ce-41a6-809f-6363ba21b47e'),@('power.hybridSleepBattery','false',$slp,'94ac6d29-73ce-41a6-809f-6363ba21b47e'),
@('power.awayModePlugged','false',$slp,'25dfa149-5dd1-4736-b5ab-e8a37b5b8187'),@('power.awayModeBattery','true',$slp,'25dfa149-5dd1-4736-b5ab-e8a37b5b8187'),
@('power.coolingPlugged','0',$cpu,'94d3a615-a899-4ac5-ae2b-e4d8f634367f'),@('power.coolingBattery','0',$cpu,'94d3a615-a899-4ac5-ae2b-e4d8f634367f'),
@('power.wakeSignInPlugged','false',$no,'0e796bdb-100d-47d6-a2d5-f7d2daa51f51'))
foreach($r in $rows){ $b=Cfg $r[2] $r[3]; $w=Deck set $r[0] $r[1] --apply; $c1=$code; $note=''; if($c1 -ne 0){$note=Err $w}; $n=Cfg $r[2] $r[3]; if($c1 -eq 0){ $u=Deck undo (RunId) --apply; $c2=$code } else { $c2='-' }; "$($r[0]) = $($r[1]): $b | $n | $(Cfg $r[2] $r[3]) exit $c1/$c2 $note" }
"--- refused before writing"
function Refuse($id,$v,$g,$p){ $b=Cfg $g $p; $w=Deck set $id $v --apply; "$id = ${v}: exit $code, $b -> $(Cfg $g $p): $(Err $w)" }
Refuse power.criticalLevelBattery 15 $bat '9a66d8d7-4ff7-4ef9-b5a2-5a326ca2a469'
Refuse power.lowLevelBattery 4 $bat '8183ba9a-e910-48da-8769-14ae6dc1170a'
Refuse power.cpuMaxPlugged 50 $cpu 'bc5038f7-23e0-4960-96da-33abaf5935ec'
Refuse power.criticalActionBattery 'Do nothing' $bat '637ea02f-bbcb-4015-8e2c-a1c7b9c0b546'
powercfg /setdcvalueindex SCHEME_CURRENT $bat 637ea02f-bbcb-4015-8e2c-a1c7b9c0b546 0; $g=Deck get power.criticalActionBattery; "do nothing set elsewhere: exit $code $(Err $g)"
Refuse power.criticalActionBattery Hibernate $bat '637ea02f-bbcb-4015-8e2c-a1c7b9c0b546'
powercfg /setdcvalueindex SCHEME_CURRENT $bat 637ea02f-bbcb-4015-8e2c-a1c7b9c0b546 3
powercfg /setacvalueindex SCHEME_CURRENT $cpu bc5038f7-23e0-4960-96da-33abaf5935ec 99; "99% tweak below a minimum of 100%:"; Refuse power.cpuMaxPlugged 100 $cpu 'bc5038f7-23e0-4960-96da-33abaf5935ec'
powercfg /setacvalueindex SCHEME_CURRENT $cpu bc5038f7-23e0-4960-96da-33abaf5935ec 100; powercfg /setactive SCHEME_CURRENT
"--- plan and the scope of other settings"
function Plan { ((powercfg /getactivescheme) -replace '.*\((.*)\).*','$1') }
$epp='36687f9e-e3a5-4dbf-b1dc-15eb381c6863'
"start $(Plan), get $((Deck get power.plan) | ConvertTo-Json -Compress -Depth 5)"
[void](Deck set power.cpuEnergyPlugged 40 --apply); $e=RunId; "A energy 40 in $(Plan): $(Cfg $cpu $epp) exit $code"
[void](Deck set power.plan Balanced --apply); $p=RunId; "B plan -> $(Plan) exit $code, energy here $(Cfg $cpu $epp)"
$x=Deck undo $e --apply; "undo A in the other plan: exit $code $(Err $x), energy here $(Cfg $cpu $epp)"
[void](Deck undo $p --apply); "undo B -> $(Plan) exit $code"
[void](Deck undo $e --apply); "undo A -> $(Cfg $cpu $epp) exit $code"
$new=((powercfg /duplicatescheme 381b4222-f694-41f0-9685-ff5bb260df2e) -replace '.*GUID: (\S+).*','$1'); powercfg /setactive $new
$g=Deck get power.plan; "custom plan: get exit $code $(Err $g)"; $g=Deck set power.plan Balanced --apply; "custom plan: set exit $code $(Err $g) -> active is custom $((powercfg /getactivescheme) -match $new)"
[void](Deck set power.lowLevelBattery 20 --apply); "a policy of the custom plan: exit $code $(Cfg $bat '8183ba9a-e910-48da-8769-14ae6dc1170a')"; [void](Deck undo (RunId) --apply); "undone: exit $code $(Cfg $bat '8183ba9a-e910-48da-8769-14ae6dc1170a')"
powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e; powercfg /delete $new
powercfg /delete a1841308-3541-4fab-bc81-f71556f20b4a; $g=Deck set power.plan 'Power saver' --apply; "removed plan: exit $code $(Err $g) -> $(Plan)"
powercfg /delete 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c; $g=Deck get power.plan; "Balanced only: exit $code $(Err $g)"
powercfg /restoredefaultschemes; "restored: $((powercfg /list | Select-String GUID).Count) plans, $(Plan)"
"--- mode, read by another process"
Add-Type -TypeDefinition 'using System;using System.Runtime.InteropServices;public static class M{[DllImport("powrprof.dll")]static extern uint PowerGetUserConfiguredACPowerMode(out Guid g);[DllImport("powrprof.dll")]static extern uint PowerGetUserConfiguredDCPowerMode(out Guid g);[DllImport("powrprof.dll")]public static extern uint PowerReadDescription(IntPtr k,IntPtr s,ref Guid g,ref Guid p,byte[] b,ref uint n);public static string Now(){Guid a,d;PowerGetUserConfiguredACPowerMode(out a);PowerGetUserConfiguredDCPowerMode(out d);return a.ToString().Substring(0,8)+"/"+d.ToString().Substring(0,8);}public static string Desc(string g,string p){Guid x=new Guid(g),y=new Guid(p);byte[] b=new byte[4096];uint n=4096;return PowerReadDescription(IntPtr.Zero,IntPtr.Zero,ref x,ref y,b,ref n)==0?System.Text.Encoding.Unicode.GetString(b,0,(int)n).TrimEnd((char)0):"?";}}'
foreach($r in @('power.modePlugged','Best performance'),@('power.modeBattery','Best power efficiency')){ $b=[M]::Now(); [void](Deck set $r[0] $r[1] --apply); $c1=$code; $n=[M]::Now(); [void](Deck undo (RunId) --apply); "$($r[0]) = $($r[1]): $b | $n | $([M]::Now()) exit $c1/$code" }
"--- without administrator rights"
$dir=(New-Item -ItemType Directory -Force C:\deck).FullName; Copy-Item $exe $dir\d.exe; icacls $dir /grant 'Users:(OI)(CI)F' | Out-Null
'@echo off','set LOCALAPPDATA=C:\deck','net session >nul 2>&1 && echo admin || echo not admin','C:\deck\d.exe --json set power.modePlugged 0 --apply >nul && echo mode set','C:\deck\d.exe --json set power.criticalLevelBattery 6 --apply >nul && echo level set','C:\deck\d.exe --json set power.plan 0 --apply >nul && echo plan set','powercfg /getactivescheme','echo done' | Set-Content -Encoding ascii $dir\t.cmd
foreach($a in @('/machine:amd64','/trustlevel:0x20000'),@('/trustlevel:0x20000')){ Remove-Item $dir\o.txt -ErrorAction SilentlyContinue; runas @a "cmd /c C:\deck\t.cmd > C:\deck\o.txt 2>&1" 2>&1 | Out-String | Out-Null; for($i=0;$i -lt 20 -and -not ((Test-Path $dir\o.txt) -and ((Get-Content $dir\o.txt) -contains 'done'));$i++){Start-Sleep -Milliseconds 500}; if(Test-Path $dir\o.txt){ (Get-Content $dir\o.txt) -join ' | '; "mode $([M]::Now()) critical $(Cfg $bat '9a66d8d7-4ff7-4ef9-b5a2-5a326ca2a469')"; break } else {"runas $a gave nothing"} }
"--- what Windows says about each setting"
foreach($r in $rows){ if($r[0] -notmatch 'Battery$' -or $r[2] -eq $bat){ "$($r[0]): $([M]::Desc($r[2],$r[3]))" } }
powercfg /aliases | Select-String 'BATLEVELLOW|BATACTIONLOW|BATFLAGSLOW|BATLEVELCRIT|BATACTIONCRIT|HYBRIDSLEEP|UNATTENDSLEEP|AWAYMODE|CONSOLELOCK|SYSCOOLPOL' | ForEach-Object { $_.Line.Trim() }
