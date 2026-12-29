#requires -Version 7.0
# Verify only packages built in this checkout. Never write a real installed.json.
[CmdletBinding()]
param(
    [string] $Manifest = (Join-Path $PSScriptRoot '../dist/local-addons.json'),
    [switch] $OpenStore,
    [string] $RustyFiles = (Join-Path $env:LOCALAPPDATA 'rustyfiles/current/rustyfiles.exe')
)
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
if (-not $IsWindows -or [Runtime.InteropServices.RuntimeInformation]::OSArchitecture -ne 'X64') {
    throw 'Run this test on Windows x64.'
}
$repo = (Get-Item -LiteralPath $PSScriptRoot).Parent.FullName
$catalog = Get-Item -LiteralPath $Manifest
$dist = $catalog.DirectoryName
$themes = Join-Path $dist 'local-themes.json'
$entries = (Get-Content -LiteralPath $catalog.FullName -Raw | ConvertFrom-Json).addons
$entry = $entries[0]
if ($entries.Count -ne 1 -or $entry.id -cne 'rustdeck' -or $entry.name -cne 'RustDeck Systems' -or
    $entry.version -notmatch '^[0-9]+\.[0-9]+\.[0-9]+$' -or $entry.by -cne 'community' -or
    !$entry.author -or !$entry.license -or $entry.source -ne 'https://github.com/justbehrad/rustdeck-systems' -or $entry.experimental -ne $true) {
    throw 'Expected a single local RustDeck community entry.'
}
$version = $entry.version
$themeList = (Get-Content -LiteralPath $themes -Raw | ConvertFrom-Json).themes
if ($themeList.Count -ne 1 -or $themeList[0].id -cne 'rustdeck' -or $themeList[0].version -ne $version) {
    throw 'Expected the matching local RustDeck theme.'
}
function Test-LocalPackage($file, [string]$name, [hashtable]$expected) {
    $path = Join-Path $dist $name
    if ($file.url -ne $path -or $file.sha256 -notmatch '^[0-9a-f]{64}$' -or
        (Get-Item -LiteralPath $path).Length -ne $file.size -or
        (Get-FileHash -LiteralPath $path -Algorithm SHA256).Hash -ne $file.sha256) {
        throw "Local path, byte count or digest mismatch for $name. Rebuild the packages."
    }
    $archive = [IO.Compression.ZipFile]::OpenRead($path)
    try {
        if ($archive.Entries.Count -ne $expected.Count) { throw "Unexpected ZIP layout for $name." }
        foreach ($key in $expected.Keys) {
            $member = $archive.GetEntry($key)
            $original = Get-Item -LiteralPath (Join-Path $repo $expected[$key])
            if ($null -eq $member -or $member.Length -ne $original.Length -or $member.Length -le 0) {
                throw "Incorrect package member $key."
            }
            $stream = $member.Open()
            try { $actual = (Get-FileHash -InputStream $stream -Algorithm SHA256).Hash }
            finally { $stream.Dispose() }
            if ($actual -ne (Get-FileHash -LiteralPath $original.FullName -Algorithm SHA256).Hash) {
                throw "Archive member $key differs from this build."
            }
        }
    } finally { $archive.Dispose() }
    Write-Output "Verified $name, $($file.size) bytes, $($expected.Count) files"
}
Test-LocalPackage $entry.files.x64 "rustdeck-$version-x64.zip" @{
    'rustdeck.exe' = 'target/release/rustdeck.exe'
    'RustDeck.View.dll' = 'target/release/RustDeck.View.dll'
    'LICENSE' = 'LICENSE'
    'NOTICE.md' = 'NOTICE.md'
    'rf-glass-LICENSE.txt' = 'vendor/rf-glass/LICENSE'
    'fonts/OFL.txt' = 'assets/fonts/OFL.txt'
    'fonts/Vazirmatn-Regular.ttf' = 'assets/fonts/Vazirmatn-Regular.ttf'
    'fonts/Vazirmatn-SemiBold.ttf' = 'assets/fonts/Vazirmatn-SemiBold.ttf'
}
Test-LocalPackage $themeList[0].file "RustDeck-Theme-$version.zip" @{ 'theme.toml' = 'packaging/RustDeck/theme.toml' }

$tag = [guid]::NewGuid().ToString('N')
$tempBase = (Get-Item -LiteralPath ([IO.Path]::GetTempPath())).FullName
$scratch = Join-Path $tempBase "RustDeck test $tag"
$cfg = Join-Path $scratch 'settings'
$addons = Join-Path $cfg 'addons'
$lookPath = Join-Path $addons 'look.json'
$launchStore = $false
[void](New-Item -ItemType Directory -Path $scratch)
try {
    $local = Join-Path $scratch 'local'
    $roaming = Join-Path $scratch 'roaming'
    [void](New-Item -ItemType Directory -Path $local,$roaming,$cfg)
    function New-IsolatedStart([string]$filePath) {
        $start = [Diagnostics.ProcessStartInfo]::new($filePath)
        $start.UseShellExecute = $false
        $start.WorkingDirectory = $scratch
        $start.Environment['LOCALAPPDATA'] = $local
        $start.Environment['APPDATA'] = $roaming
        $start.Environment['RUSTYFILES_CONFIG_DIR'] = $cfg
        $start.Environment['RUSTYFILES_LOOK_INSTANCE'] = $tag
        $start.Environment['RUSTYFILES_MULTI_INSTANCE'] = '1'
        $start.Environment['RUSTYFILES_NO_DOCK'] = '1'
        $start.Environment['RUSTYFILES_NO_INDEX'] = '1'
        $start.Environment['RUSTYFILES_MUTE'] = '1'
        $start.Environment['RUSTYFILES_ADDONS_MANIFEST'] = $catalog.FullName
        $start.Environment['RUSTYFILES_THEMES_MANIFEST'] = $themes
        [void]$start.Environment.Remove('RUSTYFILES_LOOK')
        return $start
    }
    if ($OpenStore) {
        $hostApp = Get-Item -LiteralPath $RustyFiles
        $start = New-IsolatedStart $hostApp.FullName
        $start.ArgumentList.Add('--settings=addons')
        $process = [Diagnostics.Process]::Start($start)
        $launchStore = $true
        Write-Output "Started test RustyFiles PID $($process.Id). Close this copy and all test add-ons before deleting $scratch"
        $process.Dispose()
        return
    }

    $versionDir = Join-Path $addons "rustdeck/$version"
    [IO.Compression.ZipFile]::ExtractToDirectory($entry.files.x64.url, $versionDir)
    $program = Join-Path $versionDir 'rustdeck.exe'
    $palette = (Get-Content -LiteralPath (Join-Path $repo 'assets/tokens.json') -Raw | ConvertFrom-Json).dark
    $look = @{
        version = 1; theme = 'dark'; theme_setting = 'system'; language = 'en'
        font = 'Segoe UI'; text_percent = 100; material = 'solid'; glass = $null; accent = $palette.accent
        colors = @{
            window = $palette.frame; sidebar = $palette.frame; content = $palette.pane; card = $palette.group
            text = $palette.ink; text_secondary = $palette.muted; text_tertiary = $palette.quiet
            border = $palette.controlEdge; divider = $palette.line; accent = $palette.accent
            accent_text = $palette.onAccent; hover = $palette.hover; pressed = $palette.pressed
            selection = $palette.selected; danger = $palette.error
        }
    }
    $look | ConvertTo-Json -Depth 4 | Set-Content -LiteralPath $lookPath -Encoding utf8NoBOM
    foreach ($mode in 'host','shortcut','uninstall') {
        $start = New-IsolatedStart $program
        $start.WindowStyle = [Diagnostics.ProcessWindowStyle]::Hidden
        if ($mode -eq 'host') {
            $start.Environment['RUSTYFILES_LOOK'] = $lookPath
            foreach ($arg in '--theme','system','--lang','system') { $start.ArgumentList.Add($arg) }
        } elseif ($mode -eq 'uninstall') {
            $start.ArgumentList.Add('--uninstall')
        }
        $process = [Diagnostics.Process]::Start($start)
        try {
            if ($mode -ne 'uninstall') {
                $limit = [DateTime]::UtcNow.AddSeconds(15)
                $db = Join-Path $local 'ControlSurface/v1/data.sqlite3'
                do {
                    Start-Sleep -Milliseconds 150
                    $process.Refresh()
                    if ($process.HasExited) { throw "Early process exit during $mode." }
                } until (($process.MainWindowTitle -eq $entry.name -and (Test-Path -LiteralPath $db)) -or [DateTime]::UtcNow -gt $limit)
                if ($process.MainWindowTitle -ne $entry.name -or !(Test-Path -LiteralPath $db)) {
                    throw "Window or isolated database did not initialize during $mode."
                }
                Start-Sleep -Milliseconds 1200
                $process.Refresh()
                if (-not $process.Responding -or !$process.CloseMainWindow()) { throw "No responsive RustDeck window during $mode." }
            }
            if (!$process.WaitForExit(9000) -or $process.ExitCode -ne 0) { throw "Unclean shutdown during $mode." }
            Write-Output "Passed $mode launch and exit."
        } finally {
            # The only process eligible for cleanup is our newly launched disposable copy.
            if (!$process.HasExited) { $process.Kill(); [void]$process.WaitForExit(5000) }
            $process.Dispose()
        }
    }
} finally {
    # Never traverse the user's host configuration, or the interactive test copy.
    if (!$launchStore) {
        $dir = Get-Item -LiteralPath $scratch
        if ($dir.Parent.FullName.TrimEnd('\') -ne $tempBase.TrimEnd('\') -or
            $dir.Name -ne "RustDeck test $tag" -or ($dir.Attributes -band [IO.FileAttributes]::ReparsePoint)) {
            throw 'Unexpected scratch path. Leaving it in place.'
        }
        Remove-Item -LiteralPath $dir.FullName -Recurse -Force
    }
}
