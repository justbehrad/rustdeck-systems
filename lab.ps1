# Disposable lab only. Drives the real console and watches with powercfg.
$exe=(Get-ChildItem target\release\*.exe | Where-Object { $_.Name -match 'console' } | Select-Object -First 1).FullName
$cpu='54533251-82be-4824-96c1-47b60b740d00';$max='bc5038f7-23e0-4960-96da-33abaf5935ec'
function Deck { $o=(& $exe --json @args 2>&1 | Out-String).Trim(); $script:code=$LASTEXITCODE; try { $j=$o | ConvertFrom-Json; if($j.run){ $script:rid=$j.run.id }; $j } catch { $o } }
function Err($r){ if($r -is [string]){$r}elseif($r.error){$r.error}elseif($r.run){ ($r.run.items | ForEach-Object { "$($_.status) $($_.error)" }) -join '; ' } }
function Cfg($g,$p){ $t=(powercfg /qh SCHEME_CURRENT $g $p) -join "`n"; [Convert]::ToInt64([regex]::Match($t,'Current AC Power Setting Index: 0x([0-9a-f]+)').Groups[1].Value,16) }
powercfg /setactive 8c5e7fda-e8bf-4a96-9a85-a6e23a8c635c; "plan: $((powercfg /getactivescheme) -replace '.*\((.*)\).*','$1'), maximum $(Cfg $cpu $max), minimum $(Cfg $cpu '893dee8e-2bef-41e0-89c6-b55d0929964c')"
$w=Deck set power.cpuMaxPlugged 99 --apply; "99% below a minimum of 100%: exit $code, maximum $(Cfg $cpu $max) $(Err $w)"; $r=$rid
$w=Deck undo $r --apply; "undone: exit $code, maximum $(Cfg $cpu $max) $(Err $w)"
$w=Deck set power.criticalLevelBattery 15 --apply; "critical 15: exit $code $(Err $w)"
powercfg /setactive 381b4222-f694-41f0-9685-ff5bb260df2e
'{"name":"both levels","settings":[]}' | Out-Null
