# Compiles and runs the offline tests of the network pages with the compiler the desktop view uses.
# Each test names the view sources it needs in its first line, "// sources: NetMeter.cs, NetOther.cs".
# No test here contacts another computer. Fixtures listen on the loopback interface only.
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $PSScriptRoot).Parent.Parent.FullName
$clr = Join-Path $env:WINDIR 'Microsoft.NET/Framework64/v4.0.30319'
$failed = 0
foreach ($test in Get-ChildItem -LiteralPath $PSScriptRoot -Filter '*Tests.cs' | Sort-Object Name) {
    $head = Get-Content -LiteralPath $test.FullName -TotalCount 1 -Encoding UTF8
    if ($head -notmatch '^// sources:\s*(.+)$') { throw "$($test.Name) does not name its sources." }
    # The array keeps a single file from being splatted character by character.
    $code = @($Matches[1].Split(',') | ForEach-Object { Join-Path "$root\crates\desktop\view" $_.Trim() })
    $exe = Join-Path ([IO.Path]::GetTempPath()) "RustDeck $($test.BaseName) $([guid]::NewGuid().ToString('N')).exe"
    try {
        & "$clr/csc.exe" /nologo /target:exe /platform:x64 /codepage:65001 /warnaserror /r:System.Web.Extensions.dll "/out:$exe" @code $test.FullName
        if ($LASTEXITCODE) { throw "$($test.Name) does not compile." }
        & $exe
        if ($LASTEXITCODE) { $failed++; Write-Output "$($test.Name) failed." } else { Write-Output "$($test.Name) passed." }
    } finally {
        if (Test-Path -LiteralPath $exe) { Remove-Item -LiteralPath $exe -Force }
    }
}
if ($failed) { throw "$failed network test programs failed." }
