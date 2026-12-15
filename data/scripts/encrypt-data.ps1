<#
.SYNOPSIS
Encrypts every plaintext working file under data/plaintext/ into data/clients/**/*.age.

.DESCRIPTION
Each file data/plaintext/<relative path> becomes data/clients/<relative path>.age,
encrypted with age (keypair mode) to EVERY public key (*.pub) in data/keys/.
Public keys are committed; private keys never enter the repository.
Plaintext stays local and is ignored by git; only the .age files are meant to be committed.

Non-technical users can just double-click encrypt.bat in the repository root.

.EXAMPLE
./data/scripts/encrypt-data.ps1
#>
[CmdletBinding()]
param(
    [string]$PlaintextDir,
    [string]$EncryptedDir,
    [string]$KeysDir,
    [string]$AgePath
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '_common.ps1')

$roots = Get-SemberyDataRoots
if (-not $PlaintextDir) { $PlaintextDir = $roots.Plaintext }
if (-not $EncryptedDir) { $EncryptedDir = $roots.Encrypted }
if (-not $KeysDir) { $KeysDir = $roots.Keys }

if (-not (Test-Path -LiteralPath $PlaintextDir)) { throw "Plaintext folder not found: $PlaintextDir" }
$plainRoot = (Resolve-Path -LiteralPath $PlaintextDir).Path
$PlaintextDir = $plainRoot
if (-not (Test-Path -LiteralPath $EncryptedDir)) { New-Item -ItemType Directory -Force -Path $EncryptedDir | Out-Null }
$encRoot = (Resolve-Path -LiteralPath $EncryptedDir).Path

$age = Get-SemberyAgeExe -AgePath $AgePath
$version = Assert-SemberyAgeVersion -AgeExe $age
$recipients = @(Get-SemberyRecipients -KeysDir $KeysDir)
$recipientArgs = @()
foreach ($recipient in $recipients) { $recipientArgs += @('-r', $recipient) }

$files = @(Get-ChildItem -LiteralPath $plainRoot -Recurse -File -Force | Where-Object { $_.Name -ne '.gitkeep' })
if ($files.Count -eq 0) {
    Write-Host "No plaintext files found in $plainRoot. Nothing to encrypt."
    return
}

$count = 0
foreach ($file in $files) {
    $relative = $file.FullName.Substring($plainRoot.Length).TrimStart('\', '/')
    $destination = Join-Path $encRoot ($relative + '.age')
    $destinationDir = Split-Path -Parent $destination
    if (-not (Test-Path -LiteralPath $destinationDir)) { New-Item -ItemType Directory -Force -Path $destinationDir | Out-Null }

    $tempOut = New-SemberyTempFile -Extension '.age'
    try {
        & $age @recipientArgs -o $tempOut $file.FullName
        if ($LASTEXITCODE -ne 0) { throw "age failed to encrypt $relative (exit code $LASTEXITCODE)." }
        if (-not (Test-Path -LiteralPath $tempOut) -or (Get-Item -LiteralPath $tempOut).Length -eq 0) { throw "age produced no output for $relative." }
        Move-Item -LiteralPath $tempOut -Destination $destination -Force
    }
    finally {
        if (Test-Path -LiteralPath $tempOut) { Remove-Item -LiteralPath $tempOut -Force -ErrorAction SilentlyContinue }
    }
    $count++
    $display = $destination.Substring($encRoot.Length).TrimStart('\', '/')
    Write-Host ("encrypted  {0}  ->  clients/{1}" -f $relative, $display)
}

Write-Host ""
Write-Host ("Done: {0} file(s) encrypted with age {1} to {2} recipient(s)." -f $count, $version, $recipients.Count)
Write-Host "Next: git add data/clients/  (only .age files are committed; data/plaintext/ stays ignored)."
