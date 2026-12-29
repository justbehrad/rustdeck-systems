[Console]::OutputEncoding=[Text.Encoding]::UTF8
function Snap { $p=Get-ItemProperty 'HKCU:\Control Panel\International'; $p.PSObject.Properties | ? { $_.Name -notlike 'PS*' } | Sort-Object Name | % { "$($_.Name)=$($_.Value)" } }
function Cmp-Reg($a,$b) { $d=@(Compare-Object @($a) @($b) -CaseSensitive); if (!$d) {"registry identical"} else { $d | % { "DIFF $($_.SideIndicator) $($_.InputObject)" } } }
$env:RUSTDECK_DISPOSABLE_ACCOUNT='yes'; $env:RUSTDECK_ONLY='region.'
"--- en-US: registry after the test vs before"; Cmp-Reg (Get-Content "$env:TEMP\intl.txt") (Snap)
cargo build -q -p rustdeck --bin rustdeck-console 2>&1 | Select-String 'error'
function Set-Deck($id,$v) { $o = (& .\target\debug\rustdeck-console.exe set $id $v --apply 2>&1 | Out-String); $m=[regex]::Matches($o,'[2345]: [^"\r\n]+'); if ($LASTEXITCODE -ne 0 -or $m.Count) { "set $id $v -> exit $LASTEXITCODE $($m.Value -join ' | ')"; if (!$m.Count) { $o } } }
function Show { pwsh -NoProfile -Command '[Console]::OutputEncoding=[Text.Encoding]::UTF8; $c=[cultureinfo]::CurrentCulture; $n=$c.NumberFormat; "{0} dec=[{1}] grp=[{2}] sizes={3} neg=[{4}] | cur pos={5} neg={6} dec=[{7}] grp=[{8}] sizes={9} | list=[{10}] | time=[{11}] [{12}] cal={13}" -f $c.Name,$n.NumberDecimalSeparator,$n.NumberGroupSeparator,($n.NumberGroupSizes -join ","),$n.NegativeSign,$n.CurrencyPositivePattern,$n.CurrencyNegativePattern,$n.CurrencyDecimalSeparator,$n.CurrencyGroupSeparator,($n.CurrencyGroupSizes -join ","),$c.TextInfo.ListSeparator,$c.DateTimeFormat.ShortTimePattern,$c.DateTimeFormat.LongTimePattern,$c.DateTimeFormat.Calendar.GetType().Name; (12345678.5).ToString("N"); (-1234.5).ToString("C"); (Get-Date "2026-03-21 15:05").ToString("g")' }
$start = Snap
"--- arrival, before"; Show
$steps = @(('region.groupSymbol',4,1),('region.decimalSymbol',1,0),('region.numberGrouping',1,0),('region.listSeparator',1,0),('region.negativeSign',1,0),('region.currencyFormat',3,0),('region.negativeCurrency',8,0),('region.currencyGroupSymbol',6,1),('region.currencyDecimalSymbol',1,0),('region.currencyGrouping',1,0),('region.clock24','true','false'))
foreach ($s in $steps) { Set-Deck $s[0] $s[1] }
"--- arrival, after"; Show
Snap | ? { $_ -match '^(sDecimal|sThousand|sGrouping|sList|sNegativeSign|iCurrency|iNegCurr|sMon|sTimeFormat|sShortTime|iTime|iTLZero)' }
"--- refusal of equal symbols and unoffered calendar"; Set-Deck region.decimalSymbol 4; Set-Deck region.calendar 12
[array]::Reverse($steps); foreach ($s in $steps) { Set-Deck $s[0] $s[2] }
"--- after undoing by hand"; Cmp-Reg $start (Snap)
foreach ($c in 'en-GB','de-DE','fr-FR','fa-IR','ar-SA','ko-KR','hi-IN') {
  Set-Culture $c; "=== $c"; $b = Snap; Show
  Snap | ? { $_ -match '^(iCalendarType|sTimeFormat|sShortTime|sDecimal|sThousand|sGrouping|iNegCurr|sList)=' }
  cargo test -q -p deck-windows --locked -- --ignored --nocapture --test-threads=1 write_and_restore 2>&1 | % { "$_" } | ? { $_ -match 'FAILED|SKIPPED|changes restored|^region.calendar|^region.clock' -and $_ -notmatch 'does not offer|cannot be the same|^\["region' }
  Cmp-Reg $b (Snap)
  if ($c -eq 'fa-IR') { Set-Deck region.calendar 0; "fa-IR set Gregorian:"; Show; Set-Deck region.calendar 12; Set-Deck region.clock24 'false'; "fa-IR 12h:"; Show; Set-Deck region.clock24 'true'; Cmp-Reg $b (Snap) }
}
Set-Culture en-US
