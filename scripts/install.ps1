# Taoh CLI Installer for Windows (PowerShell)
# Installs `taoh.exe` directly into $HOME\.cargo\taoh\bin without manual configuration.
#
# Usage:
#   irm https://raw.githubusercontent.com/barengs/taoh/main/scripts/install.ps1 | iex
#
# Optional environment variables:
#   $env:TAOH_REPO        GitHub repository in "owner/repo" format (default: barengs/taoh)
#   $env:TAOH_VERSION     Release tag to install, e.g. "v0.1.0" (default: latest)
#   $env:TAOH_INSTALL_DIR Installation root (default: "$HOME\.cargo\taoh")

$ErrorActionPreference = "Stop"

$Repo = if ($env:TAOH_REPO) { $env:TAOH_REPO } else { "barengs/taoh" }
$Version = if ($env:TAOH_VERSION) { $env:TAOH_VERSION } else { "latest" }
$InstallRoot = if ($env:TAOH_INSTALL_DIR) { $env:TAOH_INSTALL_DIR } else { Join-Path $HOME ".cargo\taoh" }
$BinDir = Join-Path $InstallRoot "bin"
$BinPath = Join-Path $BinDir "taoh.exe"
$Target = "x86_64-pc-windows-msvc"
$ArchiveName = "taoh-$Target.zip"

function Write-Info([string]$Message) {
    Write-Host "[taoh] $Message"
}

function Add-ToUserPath([string]$Dir) {
    $CurrentPath = [Environment]::GetEnvironmentVariable("Path", "User")
    $Segments = if ($CurrentPath) { $CurrentPath -split ";" } else { @() }
    if ($Segments -notcontains $Dir) {
        $NewPath = if ($CurrentPath) { "$Dir;$CurrentPath" } else { $Dir }
        [Environment]::SetEnvironmentVariable("Path", $NewPath, "User")
        $env:Path = "$Dir;$env:Path"
        Write-Info "Added $Dir to User PATH."
    }
}

$DownloadUrl = if ($Version -eq "latest") {
    "https://github.com/$Repo/releases/latest/download/$ArchiveName"
} else {
    "https://github.com/$Repo/releases/download/$Version/$ArchiveName"
}

$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("taoh-install-" + [System.Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

$Installed = $false
try {
    $ArchivePath = Join-Path $TempDir $ArchiveName
    Write-Info "Downloading Taoh CLI ($Target) from $DownloadUrl..."
    Invoke-WebRequest -Uri $DownloadUrl -OutFile $ArchivePath -UseBasicParsing
    Expand-Archive -Path $ArchivePath -DestinationPath $TempDir -Force

    $Extracted = Get-ChildItem -Path $TempDir -Filter "taoh.exe" -Recurse | Select-Object -First 1
    if (-not $Extracted) {
        throw "Archive did not contain taoh.exe."
    }

    New-Item -ItemType Directory -Path $BinDir -Force | Out-Null
    Copy-Item -Path $Extracted.FullName -Destination $BinPath -Force
    $Installed = $true
} catch {
    Write-Info "Prebuilt archive unavailable; falling back to Cargo build..."
} finally {
    Remove-Item -Path $TempDir -Recurse -Force -ErrorAction SilentlyContinue
}

if (-not $Installed) {
    if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
        throw "Prebuilt release download failed and 'cargo' is not installed. Install Rust from https://rustup.rs and retry."
    }

    New-Item -ItemType Directory -Path $InstallRoot -Force | Out-Null
    if (Test-Path ".\crates\taoh-cli\Cargo.toml") {
        Write-Info "Installing Taoh CLI from local workspace into $InstallRoot..."
        & cargo install --root $InstallRoot --path .\crates\taoh-cli --force
    } else {
        Write-Info "Installing Taoh CLI via Cargo into $InstallRoot..."
        & cargo install --root $InstallRoot --git "https://github.com/$Repo.git" taoh-cli --force
    }
}

Add-ToUserPath $BinDir
Write-Info "Installed successfully at $BinPath"
& $BinPath version
