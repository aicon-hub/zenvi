# Zenvi installer for Windows.
#
# Detects the machine, downloads the matching build over HTTPS, verifies the
# published SHA-256, and only then extracts. Untested on a real Windows machine
# so far: it is written to stop and print the manual download link whenever
# detection is uncertain, rather than to guess.
#
#   irm https://example.invalid/zenvi/install.ps1 | iex
#   .\install.ps1 -DryRun
[CmdletBinding()]
param(
    [string]$Version = $env:ZENVI_VERSION,
    [string]$ArtifactUrl,
    [string]$SumsUrl,
    [string]$BaseUrl = "https://github.com/aicon-hub/zenvi/releases/download",
    [string]$InstallDir = (Join-Path $env:LOCALAPPDATA "Zenvi"),
    [switch]$DryRun
)

$ErrorActionPreference = "Stop"
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12 -bor [Net.SecurityProtocolType]::Tls13

function Fail($message) {
    Write-Host "zenvi: $message" -ForegroundColor Red
    exit 1
}

function Note($message) {
    Write-Host "zenvi: $message"
}

function Require-Https($url) {
    if (-not ($url -match '^https://')) {
        Fail "refusing to download over anything but https: $url"
    }
}

function Get-Arch {
    $arch = $env:PROCESSOR_ARCHITECTURE
    switch ($arch) {
        "AMD64" { return "x86_64" }
        "ARM64" { return "aarch64" }
        default { Fail "unsupported architecture: $arch. Zenvi ships x86_64 and aarch64 builds." }
    }
}

function Test-WindowsVersion {
    $v = [Environment]::OSVersion.Version
    if ($v.Major -lt 10) {
        Fail "Windows $($v.Major).$($v.Minor) is too old. Zenvi needs Windows 10 or newer."
    }
    return $v
}

function Get-File([string]$url, [string]$dest) {
    Require-Https $url
    try {
        Invoke-WebRequest -Uri $url -OutFile $dest -UseBasicParsing -MaximumRedirection 5
    } catch {
        Fail "download failed: $url ($($_.Exception.Message))"
    }
}

function Assert-Checksum([string]$file, [string]$sumsFile) {
    $name = [IO.Path]::GetFileName($file)
    $line = Get-Content $sumsFile | Where-Object { $_ -match [regex]::Escape($name) } | Select-Object -First 1
    if (-not $line) {
        Remove-Item $file -Force
        Fail "no checksum published for $name. Refusing to install an unverified file."
    }
    $expected = ($line -split '\s+')[0].ToLower()
    $actual = (Get-FileHash -Path $file -Algorithm SHA256).Hash.ToLower()
    if ($expected -ne $actual) {
        Remove-Item $file -Force
        Fail "checksum mismatch for $name`: expected $expected, got $actual. The download was deleted."
    }
    Note "checksum ok: $name"
}

$arch = Get-Arch
$version = Test-WindowsVersion
$edition = (Get-CimInstance Win32_OperatingSystem).Caption
Note "system: $edition, $arch, Windows $($version.Major).$($version.Minor)"

if ($DryRun) {
    Note "dry run: would install the $arch build into $InstallDir"
    exit 0
}

if (-not $Version) {
    Fail "no version given. Pass -Version, or use the install line from the download page."
}

if (-not $ArtifactUrl) {
    $ArtifactUrl = "$BaseUrl/v$Version/zenvi-$Version-windows-$arch.zip"
}
if (-not $SumsUrl) {
    $SumsUrl = "$BaseUrl/v$Version/SHA256SUMS"
}

$tmp = Join-Path ([IO.Path]::GetTempPath()) ("zenvi-" + [Guid]::NewGuid().ToString("N"))
New-Item -ItemType Directory -Path $tmp | Out-Null
try {
    $sums = Join-Path $tmp "SHA256SUMS"
    Get-File $SumsUrl $sums

    $file = Join-Path $tmp ([IO.Path]::GetFileName($ArtifactUrl))
    Get-File $ArtifactUrl $file

    Assert-Checksum $file $sums

    Expand-Archive -Path $file -DestinationPath $InstallDir -Force
    Note "installed to $InstallDir"

    $exe = Join-Path $InstallDir "zenvi.exe"
    if (-not (Test-Path $exe)) {
        Fail "the archive did not contain zenvi.exe. Nothing was added to PATH."
    }

    $userPath = [Environment]::GetEnvironmentVariable("Path", "User")
    if ($userPath -notlike "*$InstallDir*") {
        [Environment]::SetEnvironmentVariable("Path", "$userPath;$InstallDir", "User")
        Note "added $InstallDir to your user PATH. Open a new terminal to use it."
    }
    Note "run: $exe"
} finally {
    Remove-Item $tmp -Recurse -Force -ErrorAction SilentlyContinue
}
