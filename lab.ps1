# Compiles the desktop view exactly like the build script does, then runs tests/network if it exists.
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
$code=(Get-ChildItem crates/desktop/view/*.cs).FullName
$res=(Get-ChildItem crates/desktop/view/*.xaml -ErrorAction SilentlyContinue)|ForEach-Object{"/resource:$($_.FullName),$($_.Name)"}
& "$clr/csc.exe" /nologo /optimize+ /target:library /platform:x64 /codepage:65001 /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs @res "/out:$env:RUNNER_TEMP\RustDeck.View.dll" @code
"view compiler exit $LASTEXITCODE"

# run.ps1 splats a single source as characters, so this test is compiled directly with the same options.
$exe=Join-Path $env:RUNNER_TEMP 'MeterTests.exe'
& "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 /warnaserror /r:System.Web.Extensions.dll "/out:$exe" (Resolve-Path crates/desktop/view/NetMeter.cs).Path (Resolve-Path tests/network/MeterTests.cs).Path
"test compiler exit $LASTEXITCODE"
& $exe
"MeterTests exit $LASTEXITCODE"
