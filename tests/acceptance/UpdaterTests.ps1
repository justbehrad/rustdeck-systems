# Compile only the updater and its offline tests with the compiler used by the desktop view.
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $PSScriptRoot).Parent.Parent.FullName
$clr = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$exe = Join-Path ([IO.Path]::GetTempPath()) "RustDeck updater tests $([guid]::NewGuid().ToString('N')).exe"
try {
    & "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 /warnaserror /r:System.Web.Extensions.dll "/out:$exe" "$root\crates\desktop\view\Updater.cs" "$PSScriptRoot\UpdaterTests.cs"
    if ($LASTEXITCODE) { throw 'Updater test compilation failed.' }
    & $exe
    if ($LASTEXITCODE) { throw 'Updater tests failed.' }
} finally {
    if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe -Force }
}
