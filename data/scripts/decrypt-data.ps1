<#
.SYNOPSIS
Decrypts encrypted client files from data/clients/**/*.age into the local-only data/plaintext/ folder.

.DESCRIPTION
Needs YOUR private age key (default: ~/.config/sembery/age.key, override with -IdentityFile or the
SEMBERY_AGE_KEY environment variable). Any recipient's private key can decrypt files that were
encrypted to both public keys in data/keys/. Plaintext is written under data/plaintext/, which git ignores.

Non-technical users can just double-click decrypt.bat in the repository root; it supplies the key path.

.EXAMPLE
./data/scripts/decrypt-data.ps1
#>
[CmdletBinding()]
param(
    [string]$EncryptedDir,
    [string]$PlaintextDir,
    [string]$IdentityFile,
    [string]$AgePath,
    [switch]$SkipExisting
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot '_common.ps1')

$roots = Get-SemberyDataRoots
if (-not $EncryptedDir) { $EncryptedDir = $roots.Encrypted }
if (-not $PlaintextDir) { $PlaintextDir = $roots.Plaintext }

if (-not (Test-Path -LiteralPath $EncryptedDir)) { throw "Encrypted folder not found: $EncryptedDir" }
$encRoot = (Resolve-Path -LiteralPath $EncryptedDir).Path
$EncryptedDir = $encRoot
if (-not (Test-Path -LiteralPath $PlaintextDir)) { New-Item -ItemType Directory -Force -Path $PlaintextDir | Out-Null }
$plainRoot = (Resolve-Path -LiteralPath $PlaintextDir).Path

$age = Get-SemberyAgeExe -AgePath $AgePath
$version = Assert-SemberyAgeVersion -AgeExe $age
$identity = Get-SemberyIdentityFile -IdentityFile $IdentityFile

$files = @(Get-ChildItem -LiteralPath $encRoot -Recurse -File -Force -Filter '*.age')
if ($files.Count -eq 0) {
    Write-Host "No .age files found in $encRoot. Nothing to decrypt."
    return
}

$count = 0
$skipped = 0
foreach ($file in $files) {
    $relative = $file.FullName.Substring($encRoot.Length).TrimStart('\', '/')
    $relativePlain = $relative.Substring(0, $relative.Length - 4)
    if (-not $relativePlain) { continue }
    $destination = Join-Path $plainRoot $relativePlain
    if ($SkipExisting -and (Test-Path -LiteralPath $destination)) {
        $skipped++
        Write-Host ("skipped    {0} (already exists)" -f $relativePlain)
        continue
    }
    $destinationDir = Split-Path -Parent $destination
    if (-not (Test-Path -LiteralPath $destinationDir)) { New-Item -ItemType Directory -Force -Path $destinationDir | Out-Null }

    $tempOut = New-SemberyTempFile
    try {
        & $age -d -i $identity -o $tempOut $file.FullName
        if ($LASTEXITCODE -ne 0) { throw "age failed to decrypt clients/$relative (exit code $LASTEXITCODE). Is this the right private key for a public key in data/keys/?" }
        Move-Item -LiteralPath $tempOut -Destination $destination -Force
    }
    finally {
        if (Test-Path -LiteralPath $tempOut) { Remove-Item -LiteralPath $tempOut -Force -ErrorAction SilentlyContinue }
    }
    $count++
    Write-Host ("decrypted  clients/{0}  ->  {1}" -f $relative, $relativePlain)
}

Write-Host ""
Write-Host ("Done with age {0}: {1} file(s) decrypted, {2} skipped. Plaintext lives in {3} (ignored by git)." -f $version, $count, $skipped, $plainRoot)
