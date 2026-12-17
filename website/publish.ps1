# Publishes website/site to the repository root so GitHub Pages (legacy build from master /)
# serves the landing site at https://berliandro.github.io/Sembery/.
# Edit files in website/site/, then run:  ./website/publish.ps1
$ErrorActionPreference = 'Stop'
$site = Join-Path $PSScriptRoot 'site'
$root = Split-Path -Parent $PSScriptRoot
$files = @('index.html', 'styles.css', 'script.js', 'favicon.svg', '404.html')

foreach ($file in $files) {
    $source = Join-Path $site $file
    if (-not (Test-Path -LiteralPath $source)) { throw "Missing $file in $site" }
}
foreach ($file in $files) {
    Copy-Item -LiteralPath (Join-Path $site $file) -Destination (Join-Path $root $file) -Force
}
$fontsSource = Join-Path $site 'fonts'
$fontsDestination = Join-Path $root 'fonts'
if (Test-Path -LiteralPath $fontsSource) {
    if (Test-Path -LiteralPath $fontsDestination) { Remove-Item -Recurse -Force -LiteralPath $fontsDestination }
    New-Item -ItemType Directory -Force -Path $fontsDestination | Out-Null
    Copy-Item -Path (Join-Path $fontsSource '*') -Destination $fontsDestination -Force
}
$assetsSource = Join-Path $site 'assets'
$assetsDestination = Join-Path $root 'assets'
if (Test-Path -LiteralPath $assetsSource) {
    if (Test-Path -LiteralPath $assetsDestination) { Remove-Item -Recurse -Force -LiteralPath $assetsDestination }
    New-Item -ItemType Directory -Force -Path $assetsDestination | Out-Null
    Copy-Item -Path (Join-Path $assetsSource '*') -Destination $assetsDestination -Force
}
if (-not (Test-Path -LiteralPath (Join-Path $root '.nojekyll'))) {
    New-Item -ItemType File -Path (Join-Path $root '.nojekyll') | Out-Null
}
Write-Host 'Published website/site -> repository root (index.html, styles.css, script.js, favicon.svg, 404.html, assets/, fonts/, .nojekyll).'
