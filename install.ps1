<#
.SYNOPSIS
    Hawk Hub Unofficial: Windows installer.

.DESCRIPTION
    Builds Hawk Hub from source and installs or updates it for the current user:
      - installs Git, Rust (rustup) and the Visual Studio C++ build tools with winget when they are missing
      - builds hawk-hub.exe and the hawk-hm220.exe command line tool
      - copies them to %LOCALAPPDATA%\Programs\HawkHub
      - adds Start menu and desktop shortcuts and puts the CLI on your PATH

.EXAMPLE
    irm https://raw.githubusercontent.com/WinTone01/hawk-hub-unofficial/main/install.ps1 | iex

.EXAMPLE
    & ([scriptblock]::Create((irm https://raw.githubusercontent.com/WinTone01/hawk-hub-unofficial/main/install.ps1))) -Update

.EXAMPLE
    .\install.ps1 -Update
    .\install.ps1 -NoDesktopShortcut
    .\install.ps1 -Uninstall
#>
[CmdletBinding()]
param(
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA 'Programs\HawkHub'),
    [string]$Branch = 'main',
    [switch]$NoDesktopShortcut,
    [switch]$NoPath,
    [switch]$Update,
    [switch]$Force,
    [switch]$Uninstall
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'

$RepoUrl = 'https://github.com/WinTone01/hawk-hub-unofficial.git'
$StartMenu = Join-Path $env:APPDATA 'Microsoft\Windows\Start Menu\Programs\Hawk Hub.lnk'
$Desktop = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Hawk Hub.lnk'

function Step($msg) { Write-Host '==> ' -ForegroundColor Magenta -NoNewline; Write-Host $msg -ForegroundColor White }
function Info($msg) { Write-Host "    $msg" -ForegroundColor DarkGray }
function Ok($msg) { Write-Host '  OK ' -ForegroundColor Green -NoNewline; Write-Host $msg }
# `throw` instead of `exit`: under `irm | iex`, exit would close the user's PowerShell window.
function Fail($msg) { throw "Hawk Hub installer: $msg" }

function Refresh-Path {
    $machine = [Environment]::GetEnvironmentVariable('Path', 'Machine')
    $user = [Environment]::GetEnvironmentVariable('Path', 'User')
    $env:Path = "$machine;$user;$env:USERPROFILE\.cargo\bin"
}

function Set-UserPath([string]$dir, [bool]$add) {
    $parts = @(([Environment]::GetEnvironmentVariable('Path', 'User') -split ';') | Where-Object { $_ -and ($_ -ne $dir) })
    if ($add) { $parts += $dir }
    [Environment]::SetEnvironmentVariable('Path', ($parts -join ';'), 'User')
}

function Winget-Install([string]$id, [string[]]$extra = @()) {
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        Fail "winget is not available. Install '$id' yourself, or get App Installer from the Microsoft Store, then run this again."
    }
    Info "winget install $id"
    & winget install --id $id -e --source winget --accept-package-agreements --accept-source-agreements @extra
    if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne -1978335189) {
        # -1978335189: already installed
        Fail "winget could not install $id (exit code $LASTEXITCODE)"
    }
    Refresh-Path
}

function Has-MsvcTools {
    $vswhere = Join-Path ${env:ProgramFiles(x86)} 'Microsoft Visual Studio\Installer\vswhere.exe'
    if (-not (Test-Path $vswhere)) { return $false }
    $path = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
    return [bool]$path
}

function New-Shortcut([string]$path, [string]$target, [string]$icon) {
    $shell = New-Object -ComObject WScript.Shell
    $lnk = $shell.CreateShortcut($path)
    $lnk.TargetPath = $target
    $lnk.WorkingDirectory = Split-Path $target
    $lnk.IconLocation = $icon
    $lnk.Description = 'Configure the Hawk HM220 mouse'
    $lnk.Save()
}

function Install-HawkHub {
    # -- Uninstall ---------------------------------------------------------
    if ($Uninstall) {
        Step 'Removing Hawk Hub'
        Get-Process hawk-hub -ErrorAction SilentlyContinue | Stop-Process -Force
        Remove-Item $StartMenu, $Desktop -ErrorAction SilentlyContinue
        if (Test-Path $InstallDir) { Remove-Item $InstallDir -Recurse -Force }
        Set-UserPath $InstallDir $false
        Ok "removed $InstallDir and the shortcuts"
        Info 'Your settings and profiles (%APPDATA%\hawk-hub-unofficial) and the model cache (%LOCALAPPDATA%\hawk-hub) were kept.'
        return
    }

    Write-Host ''
    Write-Host '  Hawk Hub Unofficial' -ForegroundColor Magenta -NoNewline
    Write-Host $(if ($Update) { '  updater' } else { '  installer' }) -ForegroundColor DarkGray
    Write-Host ''

    $versionFile = Join-Path $InstallDir 'version.txt'
    if ($Update -and -not (Test-Path (Join-Path $InstallDir 'hawk-hub.exe'))) {
        Fail "Hawk Hub is not installed in $InstallDir; run without -Update to install it"
    }

    # -- 1. Tools ----------------------------------------------------------
    Step 'Checking build tools'
    Refresh-Path
    if (-not (Get-Command git -ErrorAction SilentlyContinue)) { Winget-Install 'Git.Git' }
    Ok (git --version)

    if (-not (Has-MsvcTools)) {
        Info 'The Rust compiler needs the Visual Studio C++ build tools (a large download, about 2 GB).'
        Winget-Install 'Microsoft.VisualStudio.2022.BuildTools' @('--override', '--wait --passive --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended')
        if (-not (Has-MsvcTools)) { Fail 'the C++ build tools are still missing; install "Desktop development with C++" from the Visual Studio Installer.' }
    }
    Ok 'Visual Studio C++ build tools'

    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        Winget-Install 'Rustlang.Rustup'
        & rustup default stable-msvc | Out-Null
    }
    Ok (cargo --version)

    # -- 2. Source ---------------------------------------------------------
    Step 'Getting the source'
    $here = if ($PSScriptRoot) { $PSScriptRoot } else { '' }
    # Updates always use the installer's own clone, so a checkout you work in is never touched.
    if (-not $Update -and $here -and (Test-Path (Join-Path $here 'hub\Cargo.toml'))) {
        $Src = $here
        Info "using this checkout: $Src"
    } else {
        $Src = Join-Path $env:LOCALAPPDATA 'hawk-hub\src'
        if (Test-Path (Join-Path $Src '.git')) {
            git -C $Src fetch --depth 1 origin $Branch
            if ($LASTEXITCODE -ne 0) { Fail 'could not download the source' }
            git -C $Src checkout -q -f -B $Branch FETCH_HEAD
        } else {
            if (Test-Path $Src) { Remove-Item $Src -Recurse -Force }
            git clone --depth 1 --branch $Branch $RepoUrl $Src
        }
        if ($LASTEXITCODE -ne 0) { Fail 'could not download the source' }
        Info "source in $Src"
    }
    $newVersion = (git -C $Src rev-parse --short HEAD).Trim()
    $oldVersion = if (Test-Path $versionFile) { (Get-Content $versionFile -Raw).Trim() } else { 'none' }
    Ok "source ready ($newVersion)"

    if ($Update -and -not $Force -and $newVersion -eq $oldVersion) {
        Ok "already up to date ($newVersion)"
        return
    }

    # -- 3. Build ----------------------------------------------------------
    Step 'Building (the first build takes a few minutes)'
    $manifest = Join-Path $Src 'Cargo.toml'
    cargo build --release --locked --manifest-path $manifest -p hawk-hub
    if ($LASTEXITCODE -ne 0) { Fail 'building hawk-hub failed' }
    cargo build --release --locked --manifest-path $manifest -p hm220 --features cli
    if ($LASTEXITCODE -ne 0) { Fail 'building hawk-hm220 failed' }
    Ok 'built hawk-hub.exe and hawk-hm220.exe'

    # -- 4. Install --------------------------------------------------------
    Step "Installing to $InstallDir"
    Get-Process hawk-hub -ErrorAction SilentlyContinue | Stop-Process -Force
    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    $release = Join-Path $Src 'target\release'
    Copy-Item (Join-Path $release 'hawk-hub.exe') $InstallDir -Force
    Copy-Item (Join-Path $release 'hawk-hm220.exe') $InstallDir -Force
    Copy-Item (Join-Path $Src 'packaging\hawk-hub.ico') $InstallDir -Force
    $exe = Join-Path $InstallDir 'hawk-hub.exe'
    $ico = Join-Path $InstallDir 'hawk-hub.ico'

    New-Shortcut $StartMenu $exe $ico
    if (-not $NoDesktopShortcut) { New-Shortcut $Desktop $exe $ico }
    if (-not $NoPath) { Set-UserPath $InstallDir $true }
    Set-Content -Path $versionFile -Value $newVersion
    if ($Update) { Ok "updated $oldVersion -> $newVersion" } else { Ok 'shortcuts added' }

    Write-Host ''
    Write-Host 'Done. ' -ForegroundColor Green -NoNewline
    Write-Host 'Start Hawk Hub from the Start menu.'
    if (-not $NoPath) { Info 'Open a new terminal to use hawk-hm220 from the command line.' }
    Info 'Update later with:  .\install.ps1 -Update'
    Info 'Remove with:        .\install.ps1 -Uninstall'
}

Install-HawkHub
