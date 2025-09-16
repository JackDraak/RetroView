# RetroView Windows Installation Script
# PowerShell script for installing RetroView on Windows

param(
    [string]$Version = "",
    [string]$InstallDir = "$env:LOCALAPPDATA\Programs\RetroView",
    [switch]$AddToPath,
    [switch]$CreateShortcut,
    [switch]$Help
)

$ErrorActionPreference = "Stop"

# Configuration
$GitHubRepo = "RetroView/RetroView"
$BinaryName = "retroview.exe"
$TempDir = "$env:TEMP\retroview-install"

function Write-ColorOutput {
    param(
        [string]$Message,
        [string]$Color = "White"
    )
    Write-Host $Message -ForegroundColor $Color
}

function Write-Info {
    param([string]$Message)
    Write-ColorOutput "[INFO] $Message" -Color "Blue"
}

function Write-Success {
    param([string]$Message)
    Write-ColorOutput "[SUCCESS] $Message" -Color "Green"
}

function Write-Warning {
    param([string]$Message)
    Write-ColorOutput "[WARNING] $Message" -Color "Yellow"
}

function Write-Error {
    param([string]$Message)
    Write-ColorOutput "[ERROR] $Message" -Color "Red"
}

function Show-Usage {
    @"
RetroView Windows Installation Script

Usage: .\install.ps1 [OPTIONS]

OPTIONS:
    -Version <VER>      Install specific version
    -InstallDir <DIR>   Install to custom directory (default: $env:LOCALAPPDATA\Programs\RetroView)
    -AddToPath          Add installation directory to system PATH
    -CreateShortcut     Create desktop shortcut
    -Help               Show this help message

EXAMPLES:
    .\install.ps1                          Install latest version
    .\install.ps1 -Version 1.0.0          Install version 1.0.0
    .\install.ps1 -InstallDir C:\Tools     Install to C:\Tools
    .\install.ps1 -AddToPath -CreateShortcut    Install with PATH and shortcut

For more information, visit: https://github.com/$GitHubRepo
"@
}

function Get-LatestVersion {
    try {
        $apiUrl = "https://api.github.com/repos/$GitHubRepo/releases/latest"
        $release = Invoke-RestMethod -Uri $apiUrl -Method Get
        return $release.tag_name -replace '^v', ''
    } catch {
        Write-Error "Failed to get latest version information: $_"
        exit 1
    }
}

function Get-SystemArchitecture {
    $arch = $env:PROCESSOR_ARCHITECTURE
    switch ($arch) {
        "AMD64" { return "x86_64" }
        "ARM64" { return "aarch64" }
        "x86" { return "i686" }
        default {
            Write-Error "Unsupported architecture: $arch"
            exit 1
        }
    }
}

function Install-RetroView {
    param(
        [string]$Version,
        [string]$InstallDirectory
    )

    $arch = Get-SystemArchitecture
    $target = "windows-$arch"
    $archiveName = "retroview-$Version-$target.zip"
    $downloadUrl = "https://github.com/$GitHubRepo/releases/download/v$Version/$archiveName"

    Write-Info "Downloading RetroView v$Version for $target..."
    Write-Info "URL: $downloadUrl"

    # Create temporary directory
    if (Test-Path $TempDir) {
        Remove-Item -Path $TempDir -Recurse -Force
    }
    New-Item -ItemType Directory -Path $TempDir -Force | Out-Null

    # Download archive
    $archivePath = Join-Path $TempDir $archiveName
    try {
        Invoke-WebRequest -Uri $downloadUrl -OutFile $archivePath -UseBasicParsing
    } catch {
        Write-Error "Failed to download RetroView binary: $_"
        exit 1
    }

    # Extract archive
    Write-Info "Extracting archive..."
    try {
        Expand-Archive -Path $archivePath -DestinationPath $TempDir -Force
    } catch {
        Write-Error "Failed to extract archive: $_"
        exit 1
    }

    # Find binary
    $binaryPath = Join-Path $TempDir $BinaryName
    if (-not (Test-Path $binaryPath)) {
        Write-Error "Binary not found in archive"
        exit 1
    }

    # Create install directory
    Write-Info "Installing binary to $InstallDirectory..."
    if (-not (Test-Path $InstallDirectory)) {
        New-Item -ItemType Directory -Path $InstallDirectory -Force | Out-Null
    }

    # Copy binary
    $targetBinary = Join-Path $InstallDirectory $BinaryName
    Copy-Item -Path $binaryPath -Destination $targetBinary -Force

    # Cleanup
    Remove-Item -Path $TempDir -Recurse -Force

    Write-Success "RetroView v$Version installed successfully!"
    return $targetBinary
}

function Add-ToPath {
    param([string]$Directory)

    $currentPath = [Environment]::GetEnvironmentVariable("PATH", "User")
    if ($currentPath -split ";" -notcontains $Directory) {
        Write-Info "Adding $Directory to user PATH..."
        $newPath = if ($currentPath) { "$currentPath;$Directory" } else { $Directory }
        [Environment]::SetEnvironmentVariable("PATH", $newPath, "User")
        Write-Success "Added to PATH. Please restart your terminal."
    } else {
        Write-Info "$Directory is already in PATH."
    }
}

function Create-DesktopShortcut {
    param(
        [string]$TargetPath,
        [string]$InstallDirectory
    )

    $desktopPath = [System.Environment]::GetFolderPath("Desktop")
    $shortcutPath = Join-Path $desktopPath "RetroView.lnk"

    Write-Info "Creating desktop shortcut..."

    $shell = New-Object -ComObject WScript.Shell
    $shortcut = $shell.CreateShortcut($shortcutPath)
    $shortcut.TargetPath = $TargetPath
    $shortcut.Arguments = "--graphics gpu --mode kaleidoscope"
    $shortcut.WorkingDirectory = $InstallDirectory
    $shortcut.Description = "RetroView Audio Visualizer"
    $shortcut.Save()

    Write-Success "Desktop shortcut created: $shortcutPath"
}

function Test-Installation {
    param([string]$BinaryPath)

    Write-Info "Verifying installation..."
    try {
        $versionOutput = & $BinaryPath --version 2>&1
        Write-Success "Installation verified successfully!"
        Write-Info "RetroView version: $versionOutput"
        Write-Info "Run '$BinaryPath --help' to see usage information"
    } catch {
        Write-Warning "Binary installed but version check failed: $_"
        Write-Info "Try running: $BinaryPath --help"
    }
}

# Main script execution
if ($Help) {
    Show-Usage
    exit 0
}

Write-Info "RetroView Windows Installation Script"
Write-Info "====================================="

# Get version
if (-not $Version) {
    Write-Info "Fetching latest release information..."
    $Version = Get-LatestVersion
    if (-not $Version) {
        Write-Error "Could not determine latest version"
        exit 1
    }
}

Write-Info "Installing RetroView v$Version"

# Install binary
$installedBinary = Install-RetroView -Version $Version -InstallDirectory $InstallDir

# Add to PATH if requested
if ($AddToPath) {
    Add-ToPath -Directory $InstallDir
}

# Create desktop shortcut if requested
if ($CreateShortcut) {
    Create-DesktopShortcut -TargetPath $installedBinary -InstallDirectory $InstallDir
}

# Verify installation
Test-Installation -BinaryPath $installedBinary

Write-Success "Installation complete!"
Write-Info ""
Write-Info "Quick start:"
Write-Info "  $installedBinary --input demo --mode kaleidoscope    # Demo mode with GUI"
Write-Info "  $installedBinary --input demo --mode spectrum        # Demo mode console"
Write-Info "  $installedBinary --help                              # Show all options"

if (-not $AddToPath) {
    Write-Info ""
    Write-Warning "RetroView is not in your PATH. Run with full path or use -AddToPath option."
}