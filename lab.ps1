Get-CimInstance Win32_OperatingSystem | Select-Object Caption, Version, BuildNumber | Format-List
"explorer: " + (Get-Process explorer -ErrorAction SilentlyContinue | Measure-Object).Count
"session: " + (Get-Process -Id $PID).SessionId + " interactive: " + [Environment]::UserInteractive
Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize' | Out-String
Get-ItemProperty 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced' | Out-String
