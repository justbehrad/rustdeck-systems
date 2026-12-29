#requires -Version 7.0
# Regenerate after dependency or attribution changes. Inspect new licensing terms before adding them.
[CmdletBinding()]
param(
    [string] $Toolchain = 'stable-x86_64-pc-windows-gnu',
    [switch] $Check
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
Push-Location -LiteralPath (Get-Item -LiteralPath $PSScriptRoot).Parent.FullName
try {
    $metadata = rustup run $Toolchain cargo metadata --locked --format-version 1 --filter-platform x86_64-pc-windows-gnu | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cannot read the locked Windows dependency graph.' }
    $deps = $metadata.packages | Where-Object { $_.id -notin $metadata.workspace_members } | Sort-Object name, version -Culture en-US
    $notice = [Collections.Generic.List[string]]::new()
    $notice.Add(@'
# RustDeck Systems • Third-party notices

This document identifies the components used by the Windows x64 build. It grants no license for the RustDeck Systems application or its branding. The package is unsigned.

## Design and optional glass renderer

The visual reference is [RustyFiles at the pinned design revision](https://github.com/gelenmedya/rustyfiles/tree/114d3662dd76cd768027c03a94c6eaa40d3edea2). The RustDeck mark comes from the supplied product specification.

The optional HyperGlass renderer includes [rf-glass code and shaders](https://github.com/gelenmedya/rustyfiles/tree/c1ab2b20ab9bc84a605d16b66c42650d6d60124e/crates/rf-glass), copyright © 2026 Özer Güzel (gelenmedya). Its local Cargo manifest declares its dependencies without the upstream workspace. The original MIT terms are reproduced below and included in rf-glass-LICENSE.txt in the Windows packages.

## Fonts and platform components

[Vazirmatn](https://github.com/rastikerdar/vazirmatn) Regular and SemiBold are bundled under the SIL Open Font License 1.1. Copyright 2015 The Vazirmatn Project Authors. See fonts/OFL.txt in the Windows packages and assets/fonts/OFL.txt in the source.

Windows supplies the Segoe typefaces, system icon glyphs, .NET Framework presentation libraries and WinSQLite. These system components are loaded locally.

## Rust dependency inventory

Generated with packaging/notices.ps1 from locked Cargo metadata for x86_64-pc-windows-gnu. The list includes build and test dependencies for this target. Where a package offers MIT as an alternative, the MIT terms are selected. Additional notices and Unicode terms are reproduced where supplied by those packages. Duplicate license texts are grouped.

| Package | Version | Declared license |
|---|---|---|
'@)
    $texts = [ordered]@{}
    foreach ($dep in $deps) {
        if ($dep.license -notin @('MIT', 'MIT OR Apache-2.0', 'Apache-2.0 OR MIT', 'Unlicense OR MIT', '(MIT OR Apache-2.0) AND Unicode-3.0')) {
            throw "Review license for $($dep.name) $($dep.version) before packaging."
        }
        $url = if ($dep.source) { "https://crates.io/crates/$($dep.name)/$($dep.version)" } else { $dep.repository }
        $notice.Add("| [$($dep.name)]($url) | $($dep.version) | $($dep.license) |")
        $licenses = @(Get-ChildItem -LiteralPath (Split-Path -Parent $dep.manifest_path) -File |
            Where-Object Name -Match '^(license(-mit|-third-party|-unicode|\.txt)?|notice(\.txt)?)$' | Sort-Object Name)
        if (-not ($licenses.Name -match '^license(-mit|\.txt)?$')) { throw "MIT text missing for $($dep.name)." }
        if ($dep.license -match 'Unicode' -and -not ($licenses.Name -contains 'LICENSE-UNICODE')) { throw "Unicode text missing for $($dep.name)." }
        foreach ($license in $licenses) {
            $text = [IO.File]::ReadAllText($license.FullName).Replace("`r`n", "`n").TrimEnd()
            $key = [Convert]::ToHexString([Security.Cryptography.SHA256]::HashData([Text.Encoding]::UTF8.GetBytes($text)))
            if (-not $texts.Contains($key)) { $texts[$key] = @{ text = $text; packages = @() } }
            $texts[$key].packages += "$($dep.name) $($dep.version) ($($license.Name))"
        }
    }
    $notice.Add("`n## License texts")
    foreach ($block in $texts.Values) {
        $notice.Add("`n### " + ($block.packages -join ', '))
        $notice.Add('')
        $notice.Add('````text')
        $notice.Add($block.text)
        $notice.Add('````')
    }
    $output = (($notice -join "`n") + "`n").Replace("`r`n", "`n")
    $file = Join-Path (Get-Location) 'NOTICE.md'
    if ($Check) {
        if ([IO.File]::ReadAllText($file).Replace("`r`n", "`n") -cne $output) { throw 'Regenerate NOTICE.md with packaging/notices.ps1.' }
    } else {
        [IO.File]::WriteAllText($file, $output, [Text.UTF8Encoding]::new($false))
    }
    Write-Output "Checked $($deps.Count) Windows dependencies and $($texts.Count) distinct license texts."
} finally { Pop-Location }
