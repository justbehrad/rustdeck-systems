# Everything the network slices need on real Windows: view with the app's compiler, offline tests, pages, acceptance.
$global:ErrorActionPreference='Continue';$ErrorActionPreference='Continue'
$clr=Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$refs='PresentationCore','PresentationFramework','WindowsBase','UIAutomationTypes','UIAutomationProvider'|ForEach-Object{"/r:$clr/WPF/$_.dll"}
& "$clr/csc.exe" /nologo /optimize+ /warnaserror- /target:library /platform:x64 /codepage:65001 /r:System.Xaml.dll /r:System.Web.Extensions.dll /r:Accessibility.dll /r:System.Drawing.dll @refs "/out:$env:RUNNER_TEMP\V.dll" (Get-ChildItem crates/desktop/view/*.cs).FullName
"view compiler exit $LASTEXITCODE"
"--- offline network tests"; try{./tests/network/run.ps1}catch{"FAILED: $_"}
"--- pages"; try{./tests/network/pages.ps1 -Pictures lab-out}catch{"FAILED: $_"}
"--- acceptance"; try{./tests/acceptance/capture.ps1}catch{"FAILED: $_"}
"pictures: $((Get-ChildItem lab-out -Filter *.png -ErrorAction SilentlyContinue).Count)"
