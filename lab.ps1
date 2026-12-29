$p = Get-ItemProperty 'HKCU:\Control Panel\International'
$now = $p.PSObject.Properties | ? { $_.Name -notlike 'PS*' } | Sort-Object Name | % { "$($_.Name)=$($_.Value)" }
$d = @(Compare-Object @(Get-Content "$env:TEMP\intl.txt" -Encoding utf8) @($now) -CaseSensitive)
"culture $((Get-Culture).Name)"; if (!$d) {"registry identical"} else { $d | % { "DIFF $($_.SideIndicator) $($_.InputObject)" } }
Set-Culture en-US
