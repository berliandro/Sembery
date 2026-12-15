<#
.SYNOPSIS
Re-encrypts every file in data/clients/ to the recipients currently listed as data/keys/*.pub.

.DESCRIPTION
Run this after adding or removing a public key in data/keys/. It decrypts each .age file with your
own private key and encrypts it again to the current set of *.pub keys, replacing the file only
when re-encryption succeeds.

IMPORTANT: Removing a public key stops that person reading FUTURE versions, but they may still hold
old copies or old versions from git history. If a private key is compromised, generate a new key pair,
add its .pub file, run this script with a key that can still decrypt the old files, remove the old
.pub file and rotate again; treat exposed data as disclosed. See data/README.md.

.EXAMPLE
./data/scripts/rotate-recipients.ps1
#>
[CmdletBinding()]
param(
    [string]$EncryptedDir,
    [string]$KeysDir,
    [string]$IdentityFile,
    [string]$AgePath
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '_common.ps1')

$roots = Get-SemberyDataRoots
if (-not $EncryptedDir) { $EncryptedDir = $roots.Encrypted }
if (-not $KeysDir) { $KeysDir = $roots.Keys }

if (-not (Test-Path -LiteralPath $EncryptedDir)) { throw "Encrypted folder not found: $EncryptedDir" }
$encRoot = (Resolve-Path -LiteralPath $EncryptedDir).Path
$EncryptedDir = $encRoot

$age = Get-SemberyAgeExe -AgePath $AgePath
$version = Assert-SemberyAgeVersion -AgeExe $age
$identity = Get-SemberyIdentityFile -IdentityFile $IdentityFile
$recipients = @(Get-SemberyRecipients -KeysDir $KeysDir)
$recipientArgs = @()
foreach ($recipient in $recipients) { $recipientArgs += @('-r', $recipient) }

$files = @(Get-ChildItem -LiteralPath $encRoot -Recurse -File -Force -Filter '*.age')
if ($files.Count -eq 0) {
    Write-Host "No .age files found in $encRoot. Nothing to rotate."
    return
}

$count = 0
foreach ($file in $files) {
    $relative = $file.FullName.Substring($encRoot.Length).TrimStart('\', '/')
    $tempPlain = New-SemberyTempFile
    $tempEnc = New-SemberyTempFile -Extension '.age'
    try {
        & $age -d -i $identity -o $tempPlain $file.FullName
        if ($LASTEXITCODE -ne 0) { throw "Could not decrypt clients/$relative with the supplied key (exit code $LASTEXITCODE). File left unchanged." }
        & $age @recipientArgs -o $tempEnc $tempPlain
        if ($LASTEXITCODE -ne 0) { throw "Could not re-encrypt clients/$relative (exit code $LASTEXITCODE). File left unchanged." }
        if (-not (Test-Path -LiteralPath $tempEnc) -or (Get-Item -LiteralPath $tempEnc).Length -eq 0) { throw "Re-encryption produced no output for clients/$relative. File left unchanged." }
        Move-Item -LiteralPath $tempEnc -Destination $file.FullName -Force
    }
    finally {
        if (Test-Path -LiteralPath $tempPlain) { Remove-Item -LiteralPath $tempPlain -Force -ErrorAction SilentlyContinue }
        if (Test-Path -LiteralPath $tempEnc) { Remove-Item -LiteralPath $tempEnc -Force -ErrorAction SilentlyContinue }
    }
    $count++
    Write-Host ("re-encrypted  clients/{0}" -f $relative)
}

Write-Host ""
Write-Host ("Done with age {0}: {1} file(s) re-encrypted to {2} recipient(s). Commit the updated .age files." -f $version, $count, $recipients.Count)
