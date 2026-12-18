<#
  Makes a folder ready to play from a release build of this repository:

    <Out>\ViceForge Launcher.exe        target\release\clancy-launcher.exe (the launcher)
    <Out>\ViceForge.cmd                 opens it (launcher\)
    <Out>\nvidia-shader-heap.cmd        launcher\
    <Out>\bin\clancy.exe                target\release\clancy.exe
    <Out>\bin\shader-replace\           target\shader-replace (both heap sizes)
    <Out>\bin\D3D12\                    to fill: the Agility SDK (below)
    <Out>\bin\fsr\                      optional: AMD FidelityFX (below)
    <Out>\README.txt

  Nothing from the game is copied, and of third-party binaries only OptiScaler (below): the
  two folders to fill get a note of where their files come from.

  Usage:  cargo build --release -p clancy -p clancy-launcher
          powershell -ExecutionPolicy Bypass -File tools\package.ps1 -Out C:\Games\ViceForge
          powershell -ExecutionPolicy Bypass -File tools\package.ps1 -Out C:\Games\ViceForge -Zip

  -Zip: also creates, beside -Out, the two archives to upload to GitHub Releases (`luizIK/ViceForge`),
  each with its .sha256:
    ViceForge-<VERSION>-completo.zip   the first install: -Out and OptiScaler (frame generation,
                                       third_party\optiscaler\bin into bin\)
    ViceForge-<VERSION>.zip            the update the launcher's auto-updater downloads: -Out
                                       without OptiScaler, so an update neither downloads it again
                                       nor touches the player's OptiScaler.ini
  Their entries are named with '/' (the zip format's separator), not '\' as Compress-Archive of
  Windows PowerShell 5.1 names them.

  -OptiScaler: also puts OptiScaler into -Out\bin (an OptiScaler*.ini already there is kept).

  -Approved <folder>: a folder of launchers already shipped and found clean by antivirus
  programs, each named <key>.exe. The key is of the launcher's sources (apps\clancy-launcher,
  crates\clancy-net at HEAD) and of the versions of the libraries it is built with (Cargo.lock
  without Clancy's own crates), not of Clancy's version: while they do not change, the approved
  launcher is shipped as it was (the same file, the same SHA-256, nothing for an antivirus
  vendor to look at again), else the new build, and the key is printed to file it under once
  it is found clean. A build of the same sources is not the same file (the crates' version is
  in its symbols), hence the folder.
#>
param([Parameter(Mandatory = $true)][string]$Out, [string]$Approved, [switch]$Zip, [switch]$OptiScaler)

$ErrorActionPreference = 'Stop'
$repo = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$exe = Join-Path $repo 'target\release\clancy.exe'
$launcher = Join-Path $repo 'target\release\clancy-launcher.exe'
$replace = Join-Path $repo 'target\shader-replace'
# OptiScaler v10 + FixFel + MFG Unlocker, laid out as the game's bin\ (third_party\optiscaler\README.md).
$opti = Join-Path $repo 'third_party\optiscaler\bin'
if (-not (Test-Path -LiteralPath $exe)) { throw "no ${exe}: run 'cargo build --release -p clancy' first" }
if (-not (Test-Path -LiteralPath $launcher)) { throw "no ${launcher}: run 'cargo build --release -p clancy-launcher' first" }
if (-not (Test-Path -LiteralPath $replace)) { throw "no ${replace}: the release build makes it" }

# The files under $Root, each with its zip entry name: $Prefix and the path below $Root with '/'.
function Get-Entries([string]$Root, [string]$Prefix) {
    $rootFull = (Resolve-Path -LiteralPath $Root).ProviderPath.TrimEnd('\')
    Get-ChildItem -LiteralPath $rootFull -Recurse -File | ForEach-Object {
        [pscustomobject]@{ Path = $_.FullName; Name = $Prefix + $_.FullName.Substring($rootFull.Length + 1).Replace('\', '/') }
    }
}

# A zip of $Entries at $ZipPath, and its .sha256 beside it (the auto-updater checks it).
function New-ReleaseZip([string]$ZipPath, $Entries) {
    Add-Type -AssemblyName System.IO.Compression, System.IO.Compression.FileSystem
    if (Test-Path -LiteralPath $ZipPath) { Remove-Item -LiteralPath $ZipPath -Force }
    $archive = [IO.Compression.ZipFile]::Open($ZipPath, [IO.Compression.ZipArchiveMode]::Create)
    try {
        foreach ($e in $Entries) {
            [void][IO.Compression.ZipFileExtensions]::CreateEntryFromFile($archive, $e.Path, $e.Name, [IO.Compression.CompressionLevel]::Optimal)
        }
    } finally {
        $archive.Dispose()
    }
    $leaf = Split-Path -Leaf $ZipPath
    $hash = (Get-FileHash -LiteralPath $ZipPath -Algorithm SHA256).Hash.ToUpperInvariant()
    [IO.File]::WriteAllText("$ZipPath.sha256", "$hash  $leaf`n", [Text.UTF8Encoding]::new($false))
    "Release archive: $ZipPath ($hash)"
}

# The launcher's key (see -Approved).
function Get-LauncherKey {
    $trees = & git -C $repo rev-parse 'HEAD:apps/clancy-launcher' 'HEAD:crates/clancy-net'
    if ($LASTEXITCODE -ne 0) { throw 'git could not name the launcher sources' }
    $lock = [IO.File]::ReadAllText((Join-Path $repo 'Cargo.lock')) -replace "`r", ''
    $others = ($lock -split "`n`n" | Where-Object { $_ -notmatch '(?m)^name = "clancy' }) -join "`n`n"
    $bytes = [Text.Encoding]::UTF8.GetBytes(($trees -join "`n") + "`n" + $others)
    $sha = [Security.Cryptography.SHA256]::Create().ComputeHash($bytes)
    return (($sha | ForEach-Object { $_.ToString('x2') }) -join '').Substring(0, 16)
}
if ($Approved) {
    $key = Get-LauncherKey
    $pinned = Join-Path $Approved "$key.exe"
    if (Test-Path -LiteralPath $pinned) {
        $launcher = $pinned
        "launcher: the approved one ($key)"
    } else {
        "launcher: a new build; once it is found clean, copy it to $pinned"
    }
}

$bin = Join-Path $Out 'bin'
New-Item -ItemType Directory -Force $bin, (Join-Path $bin 'D3D12'), (Join-Path $bin 'fsr') | Out-Null
Copy-Item -LiteralPath $exe -Destination $bin -Force
$target = Join-Path $bin 'shader-replace'
if (Test-Path -LiteralPath $target) { Remove-Item -LiteralPath $target -Recurse -Force }
Copy-Item -LiteralPath $replace -Destination $target -Recurse
Copy-Item -LiteralPath $launcher -Destination (Join-Path $Out 'ViceForge Launcher.exe') -Force
$launcherFiles = 'ViceForge.cmd', 'nvidia-shader-heap.cmd' | ForEach-Object { Join-Path $repo "launcher\$_" }
Copy-Item -LiteralPath $launcherFiles -Destination $Out -Force
# The license (GPL-3.0-or-later) and where the code came from, with every copy.
Copy-Item -LiteralPath (Join-Path $repo 'LICENSE'), (Join-Path $repo 'NOTICE'), (Join-Path $repo 'VERSION') -Destination $Out -Force

$agility = @'
ViceForge Launcher.exe (in the folder above) puts them here: it downloads them
from nuget.org and checks their SHA-256 and Microsoft's signature. By hand:
D3D12Core.dll and d3d12SDKLayers.dll of Microsoft's Agility SDK
1.620.2: the NuGet package Microsoft.Direct3D.D3D12, version 1.620.2
(https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2), folder
build\native\bin\x64 inside the .nupkg (a zip). Without them no device is made.
'@
$fsr = @'
Optional. ViceForge Launcher.exe (in the folder above) puts them here: it
downloads them from AMD's GitHub and checks their SHA-256 and AMD's signature. By hand,
for FSR as anti-aliasing: amd_fidelityfx_loader_dx12.dll and
amd_fidelityfx_upscaler_dx12.dll (and amd_fidelityfx_framegeneration_dx12.dll
for its frame generation) from AMD's FidelityFX SDK, folder
Kits\FidelityFX\signedbin (https://github.com/GPUOpen-LibrariesAndSDKs/FidelityFX-SDK).
Without them the game's own anti-aliasing is used.
'@
[IO.File]::WriteAllText((Join-Path $bin 'D3D12\WHAT-GOES-HERE.txt'), $agility)
[IO.File]::WriteAllText((Join-Path $bin 'fsr\WHAT-GOES-HERE.txt'), $fsr)

$readme = @'
ViceForge - how to install and play   (em portugues: LEIA-ME.txt)
===================================

ViceForge is an optimized fork of Clancy (GPL-3.0-or-later; see NOTICE) that
runs an Xbox Series title natively on Windows (Direct3D 12), using YOUR copy
of the game (the folder with game_scarlett_master.exe). The game is not included.

1. Double-click  ViceForge Launcher.exe
   The first time it asks to download DirectX 12 Agility SDK (from Microsoft)
   and FSR (from AMD), and checks each file's SHA-256 and digital signature.
   Answer Yes. You only do this once.

2. NVIDIA cards only (GeForce GTX / RTX) - DO NOT SKIP:
   right-click  nvidia-shader-heap.cmd  > Run as administrator, once.
   It raises the driver's shader heap for clancy.exe to 2048 MB. Without it
   the game closes after a while with "Device Lost" (0x887A0005).
   AMD and Intel cards skip this step.

3. In the ViceForge Launcher window, on the "Home" page, press "Browse..."
   and pick the folder of your copy of the game. In the "Status" panel every
   required dot should turn green.

4. Press  PLAY

   The first time takes 10 to 30 minutes: the layer prepares the game's shaders
   for your graphics card (a counter shows at the top of the window). This
   happens only once; afterwards the game starts in seconds.

If Windows says "Windows protected your PC": click "More info", then
"Run anyway".

In the game: F10 opens the settings menu, F9 shows the performance panel.
Your saves stay in the data\ folder here.
'@
[IO.File]::WriteAllText((Join-Path $Out 'README.txt'), $readme)
# The same in Portuguese, UTF-8 with a byte-order mark so Notepad shows its accents.
$leia = [IO.File]::ReadAllText((Join-Path $repo 'launcher\LEIA-ME.txt'), [Text.Encoding]::UTF8)
[IO.File]::WriteAllText((Join-Path $Out 'LEIA-ME.txt'), $leia, [Text.UTF8Encoding]::new($true))
if ($OptiScaler) {
    if (-not (Test-Path -LiteralPath $opti)) { throw "no ${opti}: OptiScaler is in third_party\optiscaler of the repository" }
    foreach ($e in @(Get-Entries $opti '')) {
        $dest = Join-Path $bin $e.Name.Replace('/', '\')
        if ($e.Name -like 'OptiScaler*.ini' -and (Test-Path -LiteralPath $dest)) { continue }
        New-Item -ItemType Directory -Force (Split-Path -Parent $dest) | Out-Null
        Copy-Item -LiteralPath $e.Path -Destination $dest -Force
    }
    "OptiScaler: in $bin (an OptiScaler*.ini already there is kept)"
}
if ($Zip) {
    $ver = (Get-Content -LiteralPath (Join-Path $repo 'VERSION') -Raw).Trim()
    $parent = Split-Path -Parent (Resolve-Path -LiteralPath $Out)
    # OptiScaler's files never go into the update, even where -Out has them (-OptiScaler).
    $optiEntries = @()
    if (Test-Path -LiteralPath $opti) { $optiEntries = @(Get-Entries $opti 'bin/') }
    $optiNames = @{}
    foreach ($e in $optiEntries) { $optiNames[$e.Name.ToLowerInvariant()] = $true }
    $own = @(Get-Entries $Out '' | Where-Object { -not $optiNames.ContainsKey($_.Name.ToLowerInvariant()) -and $_.Name -notlike 'bin/OptiScaler/*' })
    New-ReleaseZip (Join-Path $parent "ViceForge-$ver.zip") $own
    if ($optiEntries.Count -gt 0) {
        New-ReleaseZip (Join-Path $parent "ViceForge-$ver-completo.zip") ($own + $optiEntries)
    } else {
        Write-Warning "no ${opti}: ViceForge-$ver-completo.zip (the first install, with OptiScaler) was not made"
    }
}
"Ready: $Out (ViceForge Launcher.exe there offers the DLLs at its first open)"
