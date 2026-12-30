# Opens the network pages of the real app off screen and saves a picture of each one.
# Run from the repository root after cargo build --workspace --release --locked.
# The app uses an empty data folder of its own. No connection test runs and Windows is not changed.
param([string]$Pictures='.cache/network-pages')
$ErrorActionPreference='Stop'
$root=(Get-Location).Path
$test=Join-Path $root ('.cache/qa-'+[guid]::NewGuid().ToString('N'))
[void](New-Item $test -ItemType Directory)
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
$code=(Get-ChildItem crates/desktop/view/*.cs).FullName
& "$clr/csc.exe" /nologo /target:library /platform:x64 /codepage:65001 /define:ACCEPTANCE /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs "/out:$test\RustDeck.View.dll" @code (Get-Item 'tests/network/pages/Pages.cs').FullName
if($LASTEXITCODE){throw 'The view does not compile with the page test.'}
Copy-Item target/release/rustdeck.exe $test
Copy-Item assets/fonts $test -Recurse
$old=$env:LOCALAPPDATA
$env:LOCALAPPDATA=$test
try{
 $p=Start-Process -FilePath "$test/rustdeck.exe" -WorkingDirectory $test -WindowStyle Hidden -PassThru
 if(!$p.WaitForExit(120000)){$p.Kill();throw 'The page test did not finish in two minutes.'}
}finally{$env:LOCALAPPDATA=$old}
[void](New-Item $Pictures -ItemType Directory -Force)
Get-ChildItem $test -Filter *.png|Copy-Item -Destination $Pictures
if(Test-Path "$test/failure.txt"){throw (Get-Content "$test/failure.txt" -Raw)}
if(!(Test-Path "$test/passed.txt")){throw "The page test ended with $($p.ExitCode)."}
Get-Content "$test/passed.txt"
Remove-Item -LiteralPath $test -Recurse -Force
