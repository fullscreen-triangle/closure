<#
.SYNOPSIS
  Build, stage and package a Closure release for Windows, and write its update manifest.

.DESCRIPTION
  Builds closure.exe and closure-server.exe (release), the web client, and the finance
  extension's wheel; stages them with uv.exe and the examples; compiles closure.iss with
  Inno Setup; and writes latest.json (version, url, sha256, size, notes) beside the installer.
  Upload the two files to the server's downloads/closure/ folder; `closure update` reads
  https://groupbench.com/download/closure/latest.json.

.EXAMPLE
  ./packaging/windows/release.ps1 -Finance ..\..\systems\fourth-stomach\dcat-ap-plus-finance
#>
param(
  [Parameter(Mandatory = $true)][string]$Finance,
  [string]$Out = "dist\release",
  [string]$BaseUrl = "https://groupbench.com/download/closure",
  [string]$Iscc = "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe",
  [string]$Notes = "",
  [int]$Jobs = 2
)
$ErrorActionPreference = "Stop"
$root = (Resolve-Path "$PSScriptRoot\..\..").Path
Set-Location $root
$version = (Select-String -Path Cargo.toml -Pattern '^version = "(.+)"' | Select-Object -First 1).Matches[0].Groups[1].Value
Write-Host "closure $version"

cargo build --release -j $Jobs -p closure-cli -p closure-server
if ($LASTEXITCODE) { throw "cargo build failed" }
Push-Location web; npm ci --no-audit --no-fund; npm run build; if ($LASTEXITCODE) { throw "web build failed" }; Pop-Location

$stage = Join-Path $root "$Out\stage"
if (Test-Path $stage) { Remove-Item -Recurse -Force $stage }
New-Item -ItemType Directory -Force "$stage\bin", "$stage\web", "$stage\examples", "$stage\wheels" | Out-Null
Copy-Item target\release\closure.exe, target\release\closure-server.exe "$stage\bin\"
Copy-Item (Get-Command uv).Source "$stage\bin\uv.exe"
Copy-Item packaging\windows\install-finance.cmd, packaging\windows\uninstall-finance.cmd, packaging\windows\welcome.cmd "$stage\bin\"
Copy-Item -Recurse web\dist\* "$stage\web\"
Get-ChildItem "$stage\web" -Recurse -Filter *.map | Remove-Item -Force
Copy-Item -Recurse examples\hinde "$stage\examples\hinde"
Get-ChildItem "$stage\examples" -Recurse -Directory -Filter __pycache__ | Remove-Item -Recurse -Force
Push-Location $Finance; uv build --wheel --out-dir "$stage\wheels"; if ($LASTEXITCODE) { throw "finance wheel failed" }; Pop-Location
Copy-Item packaging\windows\README.txt "$stage\README.txt"
Copy-Item LICENSE "$stage\LICENSE.txt"
Copy-Item CHANGELOG.md "$stage\CHANGELOG.md"

& $Iscc "/DAppVersion=$version" "/DSourceDir=$stage" "/DOutputDir=$root\$Out" packaging\windows\closure.iss
if ($LASTEXITCODE) { throw "iscc failed" }

$name = "closure-$version-windows-x64-setup.exe"
$file = Get-Item "$root\$Out\$name"
$sha = (Get-FileHash $file -Algorithm SHA256).Hash.ToLower()
$json = [ordered]@{
  product  = "Closure"
  version  = $version
  released = (Get-Date -Format "yyyy-MM-dd")
  url      = "$BaseUrl/$name"
  sha256   = $sha
  size     = $file.Length
  notes    = $Notes
} | ConvertTo-Json
# UTF-8 without a byte-order mark, which Windows PowerShell 5.1 cannot ask Set-Content for.
[System.IO.File]::WriteAllText("$root\$Out\latest.json", $json, (New-Object System.Text.UTF8Encoding $false))
Write-Host "installer: $($file.FullName)"
Write-Host "sha256:    $sha"
