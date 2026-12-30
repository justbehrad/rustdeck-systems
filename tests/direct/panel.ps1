# Checks how RustDeck reads the brightness of a built-in panel on a computer that has none.
# It stores one made-up panel for the present monitor in a WMI namespace of its own, runs the
# read-only part of the adapter against it and removes the namespace. No display is changed.
# Run it as administrator on a disposable Windows machine, from the repository root.
$ErrorActionPreference='Stop'
if ($env:RUSTDECK_DISPOSABLE_ACCOUNT -ne 'yes') { throw 'Set RUSTDECK_DISPOSABLE_ACCOUNT=yes in an authorized disposable test VM only.' }
$name='RustDeckTest'+[guid]::NewGuid().ToString('N')
$monitor=(Get-PnpDevice -Class Monitor -PresentOnly|Select-Object -First 1).InstanceId+'_0'
$monitor=$monitor.Replace('\','\\')
$file=Join-Path ([IO.Path]::GetTempPath()) "$name.mof"
@"
#pragma namespace("\\\\.\\root")
instance of __Namespace { Name = "$name"; };
#pragma namespace("\\\\.\\root\\$name")
class WmiMonitorBrightness { [key] string InstanceName; boolean Active; uint8 CurrentBrightness; uint32 Levels; uint8 Level[]; };
class WmiMonitorBrightnessMethods { [key] string InstanceName; boolean Active; [Implemented] void WmiSetBrightness([in] uint32 Timeout, [in] uint8 Brightness); };
instance of WmiMonitorBrightness { InstanceName = "$monitor"; Active = TRUE; CurrentBrightness = 40; Levels = 11; Level = {0, 10, 20, 30, 40, 50, 60, 70, 80, 90, 100}; };
instance of WmiMonitorBrightnessMethods { InstanceName = "$monitor"; Active = TRUE; };
"@|Set-Content -LiteralPath $file -Encoding Unicode
$old=$env:RUSTDECK_PANEL
try{
 & "$env:WINDIR\System32\wbem\mofcomp.exe" $file
 if($LASTEXITCODE){throw 'The stand-in could not be stored.'}
 $env:RUSTDECK_PANEL="root\$name"
 cargo test -p deck-windows --locked -- --ignored --nocapture --test-threads=1 live_panel
 if($LASTEXITCODE){throw 'The panel test failed.'}
}finally{
 $env:RUSTDECK_PANEL=$old
 Remove-Item -LiteralPath $file -Force -ErrorAction SilentlyContinue
 Get-CimInstance -Namespace root -ClassName __Namespace -Filter "Name='$name'"|Remove-CimInstance
}
