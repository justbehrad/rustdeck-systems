#requires -Version 7.0
[CmdletBinding()]
param(
    [string] $Toolchain = 'stable-x86_64-pc-windows-gnu',
    [switch] $SkipBuild,
    # Builds the ZIPs without NSIS. Tagged releases always include the installer.
    [switch] $SkipInstaller
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = (Get-Item -LiteralPath $PSScriptRoot).Parent.FullName
Push-Location -LiteralPath $root
try {
    if (-not $SkipBuild) {
        rustup run $Toolchain cargo build --workspace --release --locked
        if ($LASTEXITCODE -ne 0) { throw 'Release build failed.' }
    }
    $metadata = rustup run $Toolchain cargo metadata --locked --format-version 1 --no-deps | ConvertFrom-Json
    if ($LASTEXITCODE -ne 0) { throw 'Cargo metadata failed.' }
    $version = ($metadata.packages | Where-Object name -eq rustdeck).version
    if ($version -notmatch '^\d+\.\d+\.\d+$') { throw 'Invalid release version.' }
    & (Join-Path $PSScriptRoot 'notices.ps1') -Toolchain $Toolchain -Check
    $release = Join-Path $metadata.target_directory 'release'
    $dest = Join-Path $root 'dist'
    [void] [IO.Directory]::CreateDirectory($dest)

    function New-DeckArchive([string] $Name, [Collections.IDictionary] $Files) {
        $path = Join-Path $dest $Name
        # Zip entries use forward slashes even on Windows, with no wrapper folder.
        $stream = [IO.File]::Open($path, [IO.FileMode]::Create, [IO.FileAccess]::Write, [IO.FileShare]::None)
        try {
            $archive = [IO.Compression.ZipArchive]::new($stream, [IO.Compression.ZipArchiveMode]::Create, $true)
            try {
                foreach ($entry in $Files.GetEnumerator()) {
                    $file = Get-Item -LiteralPath $entry.Value
                    if ($file.Length -le 0) { throw "Empty package asset $file" }
                    [void] [IO.Compression.ZipFileExtensions]::CreateEntryFromFile(
                        $archive, $file.FullName, $entry.Key, [IO.Compression.CompressionLevel]::Optimal)
                }
            } finally { $archive.Dispose() }
        } finally { $stream.Dispose() }
        $check = [IO.Compression.ZipFile]::OpenRead($path)
        try {
            if ($check.Entries.Count -ne $Files.Count) { throw "Unexpected ZIP layout in $Name" }
            foreach ($key in $Files.Keys) {
                if ($null -eq $check.GetEntry($key)) { throw "$Name is missing $key" }
            }
        } finally { $check.Dispose() }
        $result = Get-Item -LiteralPath $path
        return [ordered]@{
            url = $result.FullName
            sha256 = (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash.ToLowerInvariant()
            size = $result.Length
        }
    }

    $files = [ordered]@{
        'rustdeck.exe' = Join-Path $release 'rustdeck.exe'
        'RustDeck.View.dll' = Join-Path $release 'RustDeck.View.dll'
        'LICENSE' = Join-Path $root 'LICENSE'
        'NOTICE.md' = Join-Path $root 'NOTICE.md'
        'rf-glass-LICENSE.txt' = Join-Path $root 'vendor/rf-glass/LICENSE'
        'fonts/OFL.txt' = Join-Path $root 'assets/fonts/OFL.txt'
        'fonts/Vazirmatn-Regular.ttf' = Join-Path $root 'assets/fonts/Vazirmatn-Regular.ttf'
        'fonts/Vazirmatn-SemiBold.ttf' = Join-Path $root 'assets/fonts/Vazirmatn-SemiBold.ttf'
    }
    $addon = New-DeckArchive "rustdeck-$version-x64.zip" $files
    $files['rustdeck.com'] = Join-Path $release 'rustdeck-console.exe'
    $files['README.md'] = Join-Path $root 'README.md'
    $portable = New-DeckArchive "RustDeck-Systems-$version-portable-x64.zip" $files
    $setup = $null
    if (-not $SkipInstaller) {
        $nsis = Get-Command makensis -ErrorAction SilentlyContinue
        $makensis = if ($nsis) { $nsis.Source } else { Join-Path ${env:ProgramFiles(x86)} 'NSIS/makensis.exe' }
        if (-not (Test-Path -LiteralPath $makensis)) { throw 'NSIS 3 is required for the installer. Install it or pass -SkipInstaller.' }
        # The installer holds exactly the portable files, copied to a fresh folder.
        $stage = Join-Path ([IO.Path]::GetTempPath()) "RustDeck setup $([guid]::NewGuid().ToString('N'))"
        try {
            foreach ($entry in $files.GetEnumerator()) {
                $target = Join-Path $stage $entry.Key
                [void] [IO.Directory]::CreateDirectory([IO.Path]::GetDirectoryName($target))
                Copy-Item -LiteralPath $entry.Value -Destination $target
            }
            Copy-Item -LiteralPath (Join-Path $root 'assets/brand/rustdeck.ico') -Destination $stage
            $output = Join-Path $dest "RustDeck-Systems-$version-setup-x64.exe"
            & $makensis /V2 /WX "/DVERSION=$version" "/DSOURCE=$stage" "/DOUTPUT=$output" (Join-Path $PSScriptRoot 'installer/setup.nsi')
            if ($LASTEXITCODE -ne 0) { throw 'Installer build failed.' }
            $setup = [ordered]@{ url = $output; sha256 = (Get-FileHash -LiteralPath $output -Algorithm SHA256).Hash.ToLowerInvariant() }
        } finally {
            if (Test-Path -LiteralPath $stage) { Remove-Item -LiteralPath $stage -Recurse -Force }
        }
    }
    $theme = New-DeckArchive "RustDeck-Theme-$version.zip" ([ordered]@{
        'theme.toml' = Join-Path $PSScriptRoot 'RustDeck/theme.toml'
    })

    # Local-only catalog for the RustyFiles test configuration. Regenerate after moving the ZIP.
    $entry = [ordered]@{
        id = 'rustdeck'
        name = 'RustDeck Systems'
        version = $version
        license = 'MIT'
        source = 'https://github.com/justbehrad/rustdeck-systems'
        by = 'community'
        author = 'justbehrad'
        experimental = $true
        files = @{ x64 = $addon }
        summary = 'Review, apply and selectively restore Windows settings.'
        description = 'Local by default. User-initiated internet tests expose the public IP address to the test service. Windows changes require approval. Glass processes the desktop locally and can hide this window in recordings.'
        usage = 'Open Preferences in the sidebar. Review undo in History. Removal retains Windows changes and local data under %LOCALAPPDATA%\ControlSurface\v1.'
    }
    @{ addons = @($entry) } | ConvertTo-Json -Depth 8 |
        Set-Content -LiteralPath (Join-Path $dest 'local-addons.json') -Encoding utf8NoBOM
    $themeEntry = [ordered]@{
        id = 'rustdeck'
        name = 'RustDeck'
        version = $version
        by = 'community'
        author = 'RustDeck Systems'
        colors = @('#161719', '#242629', '#FF8850')
        description = 'Warm orange controls on dark graphite or light surfaces. Uses the RustyFiles glass backdrop.'
        file = $theme
    }
    @{ themes = @($themeEntry) } | ConvertTo-Json -Depth 6 |
        Set-Content -LiteralPath (Join-Path $dest 'local-themes.json') -Encoding utf8NoBOM
    @($portable, $addon, $theme, $setup) | Where-Object { $_ } | ForEach-Object {
        '{0}  {1}' -f $_.sha256, [IO.Path]::GetFileName($_.url)
    } | Set-Content -LiteralPath (Join-Path $dest 'SHA256SUMS.txt') -Encoding ascii
    Get-Content -LiteralPath (Join-Path $dest 'SHA256SUMS.txt')
} finally { Pop-Location }
