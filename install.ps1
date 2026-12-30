# Install prebuilt `adm` binary on Windows from GitHub Releases with SHA-256 verification.
#
# Usage:
#   irm https://raw.githubusercontent.com/agentdomainmodel/adm/main/install.ps1 | iex
#
# Optional environment variables:
#   ADM_VERSION      Tag to install (e.g. v0.3.7). Defaults to the latest GitHub Release.
#   ADM_INSTALL_DIR  Destination directory. Defaults to "$env:LOCALAPPDATA\Programs\adm\bin".
#   ADM_REPO         GitHub repository ("owner/repo"). Defaults to "agentdomainmodel/adm".

$ErrorActionPreference = "Stop"

$Repo = if ($env:ADM_REPO) { $env:ADM_REPO } else { "agentdomainmodel/adm" }
$InstallDir = if ($env:ADM_INSTALL_DIR) { $env:ADM_INSTALL_DIR } else { Join-Path $env:LOCALAPPDATA "Programs\adm\bin" }
$Target = "x86_64-pc-windows-msvc"

if ([Environment]::Is64BitOperatingSystem -eq $false) {
    throw "Unsupported Windows architecture: 64-bit Windows is required."
}

if ($env:ADM_VERSION) {
    $Tag = if ($env:ADM_VERSION.StartsWith("v")) { $env:ADM_VERSION } else { "v$($env:ADM_VERSION)" }
} else {
    $Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest" -Headers @{ "User-Agent" = "adm-installer" }
    $Tag = $Release.tag_name
    if (-not $Tag) {
        throw "Could not resolve latest release tag (set `$env:ADM_VERSION = 'vX.Y.Z')."
    }
}

$Archive = "adm-$Tag-$Target.zip"
$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
$TempDir = Join-Path ([System.IO.Path]::GetTempPath()) ("adm-install-" + [System.Guid]::NewGuid().ToString("N"))

New-Item -ItemType Directory -Force -Path $TempDir | Out-Null
try {
    $ArchivePath = Join-Path $TempDir $Archive
    $SumsPath = Join-Path $TempDir "SHA256SUMS.txt"

    Write-Host "Downloading $Archive ($Tag)..."
    Invoke-WebRequest -Uri "$BaseUrl/$Archive" -OutFile $ArchivePath
    Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -OutFile $SumsPath

    $Expected = $null
    foreach ($Line in Get-Content $SumsPath) {
        if ($Line -match '^([0-9a-fA-F]{64})\s+\*?(.+)$') {
            if ($Matches[2].Trim() -eq $Archive) {
                $Expected = $Matches[1].ToLower()
                break
            }
        }
    }
    if (-not $Expected) {
        throw "Checksum entry for $Archive not found in SHA256SUMS.txt."
    }

    $Actual = (Get-FileHash -Path $ArchivePath -Algorithm SHA256).Hash.ToLower()
    if ($Actual -ne $Expected) {
        throw "SHA-256 mismatch for ${Archive}: expected $Expected, got $Actual."
    }
    Write-Host "Verified SHA-256 checksum."

    $ExtractDir = Join-Path $TempDir "extracted"
    Expand-Archive -Path $ArchivePath -DestinationPath $ExtractDir -Force
    $BinSrc = Join-Path $ExtractDir "adm-$Tag-$Target\adm.exe"
    if (-not (Test-Path $BinSrc)) {
        throw "Extracted archive does not contain adm.exe."
    }

    New-Item -ItemType Directory -Force -Path $InstallDir | Out-Null
    Copy-Item -Path $BinSrc -Destination (Join-Path $InstallDir "adm.exe") -Force

    Write-Host "Installed adm $Tag to $(Join-Path $InstallDir 'adm.exe')"
    $PathEntries = ($env:PATH -split ';') | ForEach-Object { $_.TrimEnd('\') }
    if ($PathEntries -notcontains $InstallDir.TrimEnd('\')) {
        Write-Host ""
        Write-Host "Note: $InstallDir is not on your PATH. Add it to your User PATH:"
        Write-Host "  [Environment]::SetEnvironmentVariable('PATH', `"$InstallDir;`" + [Environment]::GetEnvironmentVariable('PATH', 'User'), 'User')"
    }
} finally {
    if (Test-Path $TempDir) {
        Remove-Item -Path $TempDir -Recurse -Force
    }
}
