# Baut Setup (cargo-packager) und eine ZIP mit exe, README und LICENSE nach dist\windows\.
# Aufruf im Projektordner:
#   powershell -ExecutionPolicy Bypass -File packaging\make-dist.ps1
 
$ErrorActionPreference = "Stop"
 
Set-Location (Join-Path $PSScriptRoot "..")
 
$match = Select-String -Path Cargo.toml -Pattern '^version\s*=\s*"(.+)"' | Select-Object -First 1
if (-not $match) { throw "Keine Version in Cargo.toml gefunden" }
$version = $match.Matches[0].Groups[1].Value
$name = "ferrisdesk-$version-windows"
$out = "dist\windows"
Write-Host "Baue $name nach $out\" -ForegroundColor Cyan
 
if (Test-Path $out) {
    Remove-Item $out -Recurse -Force
}
 
Write-Host "cargo packager --release --formats nsis,wix --out-dir $out" -ForegroundColor Cyan
cargo packager --release --formats nsis,wix --out-dir $out
if ($LASTEXITCODE -ne 0) { throw "cargo packager ist fehlgeschlagen" }
 
$exe = "target\release\ferrisdesk.exe"
if (-not (Test-Path $exe)) { throw "$exe nicht gefunden" }
 
$folder = Join-Path $out $name
$zip = Join-Path $out "$name.zip"
 
New-Item -ItemType Directory -Path $folder -Force | Out-Null
Copy-Item $exe, "README.md", "LICENSE" -Destination $folder
Compress-Archive -Path $folder -DestinationPath $zip -Force
Remove-Item $folder -Recurse -Force
 
Remove-Item (Join-Path $out ".cargo-packager") -Recurse -Force -ErrorAction SilentlyContinue
 
Write-Host ""
Write-Host "Fertig. Inhalt von $out\:" -ForegroundColor Green
Get-ChildItem $out | Format-Table Name, Length -AutoSize
 