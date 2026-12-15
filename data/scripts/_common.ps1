# Shared helpers for Sembery client-data scripts.
# Works in Windows PowerShell 5.1 and PowerShell 7+.
Set-StrictMode -Version Latest

function Get-SemberyAgeExe {
    param([string]$AgePath)
    if ($AgePath) {
        if (Test-Path -LiteralPath $AgePath) { return (Resolve-Path -LiteralPath $AgePath).Path }
        $cmd = Get-Command $AgePath -ErrorAction SilentlyContinue
        if ($cmd) { return $cmd.Source }
        throw "age executable not found at '$AgePath'."
    }
    $cmd = Get-Command age -ErrorAction SilentlyContinue
    if ($cmd) { return $cmd.Source }
    # winget installs age but an already-open shell may not see the new PATH yet.
    $candidates = @(
        (Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Links\age.exe'),
        (Join-Path $env:LOCALAPPDATA 'Microsoft\WinGet\Packages\FiloSottile.age_Microsoft.Winget.Source_8wekyb3d8bbwe\age\age.exe')
    )
    foreach ($candidate in $candidates) {
        if (Test-Path -LiteralPath $candidate) { return $candidate }
    }
    throw 'age was not found. Install age v1.4.0 or newer: winget install FiloSottile.age'
}

function Assert-SemberyAgeVersion {
    param(
        [Parameter(Mandatory = $true)][string]$AgeExe,
        [version]$Minimum = [version]'1.4.0'
    )
    $raw = (& $AgeExe --version 2>&1 | Select-Object -First 1).ToString().Trim()
    if ($raw -notmatch 'v?(\d+\.\d+\.\d+)') { throw "Could not read the age version from '$raw'." }
    $version = [version]$Matches[1]
    if ($version -lt $Minimum) {
        throw "age $version found at $AgeExe, but Sembery data uses post-quantum age keys (age1pq1...) that need age $Minimum or newer. Upgrade with: winget upgrade FiloSottile.age"
    }
    return $version
}

function Get-SemberyRecipients {
    param([Parameter(Mandatory = $true)][string]$KeysDir)
    if (-not (Test-Path -LiteralPath $KeysDir)) { throw "Public keys folder not found: $KeysDir" }
    $keyFiles = @(Get-ChildItem -LiteralPath $KeysDir -File -Filter '*.pub' | Sort-Object Name)
    if ($keyFiles.Count -eq 0) { throw "No public keys (*.pub) found in $KeysDir. Each recipient needs one age1... public key in a .pub file." }
    $keys = @()
    foreach ($file in $keyFiles) {
        $lines = @(Get-Content -LiteralPath $file.FullName | ForEach-Object { $_.Trim() } | Where-Object { $_ -and -not $_.StartsWith('#') })
        if ($lines.Count -ne 1 -or $lines[0] -notmatch '^age1[0-9a-z]+$') {
            throw "Public key file '$($file.Name)' must contain exactly one age1... public key and nothing else. Never put private keys (AGE-SECRET-KEY-...) in $KeysDir."
        }
        $keys += $lines[0]
    }
    $unique = @($keys | Select-Object -Unique)
    if ($unique.Count -ne $keys.Count) {
        Write-Warning "Duplicate public keys found in $KeysDir; encrypting to $($unique.Count) unique recipient(s)."
    }
    return $unique
}

function Get-SemberyIdentityFile {
    param([string]$IdentityFile)
    if (-not $IdentityFile) {
        $fromEnv = [Environment]::GetEnvironmentVariable('SEMBERY_AGE_KEY')
        if ($fromEnv) { $IdentityFile = $fromEnv }
        else { $IdentityFile = Join-Path $HOME '.config\sembery\age.key' }
    }
    if (-not (Test-Path -LiteralPath $IdentityFile)) {
        throw "Private age key not found at '$IdentityFile'. Put your age.key there (other people only need your public .pub key). Override with -IdentityFile <path> or the SEMBERY_AGE_KEY environment variable."
    }
    return (Resolve-Path -LiteralPath $IdentityFile).Path
}

function Get-SemberyDataRoots {
    param([string]$DataRoot)
    if (-not $DataRoot) { $DataRoot = Split-Path -Parent $PSScriptRoot }
    $DataRoot = (Resolve-Path -LiteralPath $DataRoot).Path
    return [pscustomobject]@{
        Root      = $DataRoot
        Plaintext = (Join-Path $DataRoot 'plaintext')
        Encrypted = (Join-Path $DataRoot 'clients')
        Keys      = (Join-Path $DataRoot 'keys')
    }
}

function New-SemberyTempFile {
    param([string]$Extension = '')
    return (Join-Path ([System.IO.Path]::GetTempPath()) ('sembery-' + [guid]::NewGuid().ToString('N') + $Extension))
}
