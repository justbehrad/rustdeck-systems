# Compiles the desktop view exactly like the build script does, then runs tests/network if it exists.
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
$code=(Get-ChildItem crates/desktop/view/*.cs).FullName
$res=(Get-ChildItem crates/desktop/view/*.xaml -ErrorAction SilentlyContinue)|ForEach-Object{"/resource:$($_.FullName),$($_.Name)"}
& "$clr/csc.exe" /nologo /optimize+ /target:library /platform:x64 /codepage:65001 /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs @res "/out:$env:RUNNER_TEMP\RustDeck.View.dll" @code
"view compiler exit $LASTEXITCODE"
if(Test-Path tests/network/run.ps1){ ./tests/network/run.ps1; "tests/network exit $LASTEXITCODE" }
