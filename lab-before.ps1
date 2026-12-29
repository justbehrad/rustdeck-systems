Set-Culture fa-IR
$p = Get-ItemProperty 'HKCU:\Control Panel\International'
($p.PSObject.Properties | ? { $_.Name -notlike 'PS*' } | Sort-Object Name | % { "$($_.Name)=$($_.Value)" }) | Set-Content "$env:TEMP\intl.txt" -Encoding utf8
