<#
.SYNOPSIS
  Run the API and the web surface together on Windows.

.DESCRIPTION
  The Makefile's `dev` target assumes a POSIX shell: it sets
  SHELL := /bin/bash and relies on `trap 'kill 0' EXIT` to bring both
  processes down together. Neither works from PowerShell, and `make`
  is not part of a default Windows install, so this script is the
  supported way to run the instrument here.

  The API binds 127.0.0.1:8080, which is what web/vite.config.ts
  proxies /v1 to. Nothing needs configuring for the two to meet.

  Ctrl+C stops both: the API is started as a child job and the finally
  block stops it however this script exits.

.EXAMPLE
  ./scripts/dev.ps1
  ./scripts/dev.ps1 -ApiPort 8090
#>
[CmdletBinding()]
param(
  [int]$ApiPort = 8080,
  [int]$WebPort = 5173,
  # Skip `npm install` when node_modules is already present and current.
  [switch]$SkipInstall
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
  throw 'cargo not found. Install Rust from https://rustup.rs and reopen the terminal.'
}
if (-not (Get-Command npm -ErrorAction SilentlyContinue)) {
  throw 'npm not found. Install Node 20.11 or newer from https://nodejs.org.'
}

if (-not $SkipInstall -and -not (Test-Path (Join-Path $root 'web/node_modules'))) {
  Write-Host 'installing web dependencies...' -ForegroundColor DarkGray
  Push-Location (Join-Path $root 'web')
  try { npm install } finally { Pop-Location }
}

# Build before starting so a compile error is reported here rather than
# appearing as a web surface whose every request fails.
Write-Host 'building the api...' -ForegroundColor DarkGray
Push-Location $root
try { cargo build -p closure-server } finally { Pop-Location }

$api = $null
try {
  $api = Start-Job -Name closure-api -ScriptBlock {
    param($root, $port)
    Set-Location $root
    $env:CLOSURE_BIND = "127.0.0.1:$port"
    cargo run -p closure-server
  } -ArgumentList $root, $ApiPort

  # Wait for the port to answer rather than sleeping a guessed interval.
  $ready = $false
  foreach ($i in 1..40) {
    Start-Sleep -Milliseconds 250
    try {
      Invoke-RestMethod "http://127.0.0.1:$ApiPort/health" -TimeoutSec 2 | Out-Null
      $ready = $true
      break
    } catch { }
  }
  if (-not $ready) {
    Receive-Job $api
    throw "the api did not come up on 127.0.0.1:$ApiPort"
  }

  Write-Host ''
  Write-Host "  open this -> http://localhost:$WebPort" -ForegroundColor Green
  Write-Host "  api        -> http://127.0.0.1:$ApiPort" -ForegroundColor DarkGray
  Write-Host ''
  Write-Host '  You do not need the CLI. The page opens the session itself:' -ForegroundColor DarkGray
  Write-Host '  write any token you like and any city name, then enter.' -ForegroundColor DarkGray
  Write-Host ''

  # --strictPort so a stale socket fails loudly here instead of moving Vite to
  # 5174. A silent move sends the player to a port these lines do not name,
  # which is indistinguishable from the app being broken.
  Push-Location (Join-Path $root 'web')
  try { npm run dev -- --port $WebPort --strictPort } finally { Pop-Location }
}
finally {
  if ($api) {
    Stop-Job $api -ErrorAction SilentlyContinue
    Remove-Job $api -Force -ErrorAction SilentlyContinue
  }
}
