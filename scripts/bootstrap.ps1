# One-time developer setup for Syndic Manager on Windows.
# Installs what is missing (Visual Studio C++ Build Tools, Rust, Node.js) with winget, then npm ci.
# Usage:  powershell -ExecutionPolicy Bypass -File scripts\bootstrap.ps1

$ErrorActionPreference = 'Stop'

function Test-Command($name) { $null -ne (Get-Command $name -ErrorAction SilentlyContinue) }

function Install-IfMissing($label, $test, $wingetId, $override) {
    if (& $test) { Write-Host "[ok]      $label"; return }
    Write-Host "[install] $label"
    $wingetArgs = @('install', '--id', $wingetId, '--exact', '--silent', '--accept-package-agreements', '--accept-source-agreements')
    if ($override) { $wingetArgs += @('--override', $override) }
    winget @wingetArgs
}

if (-not (Test-Command winget)) { throw 'winget est requis (Microsoft App Installer).' }

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
Install-IfMissing 'Visual Studio Build Tools (C++)' {
    (Test-Path $vswhere) -and (& $vswhere -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath)
} 'Microsoft.VisualStudio.2022.BuildTools' '--wait --passive --norestart --add Microsoft.VisualStudio.Workload.VCTools --includeRecommended'

Install-IfMissing 'Rust (rustup)' { (Test-Command rustup) -or (Test-Path "$env:USERPROFILE\.cargo\bin\rustup.exe") } 'Rustlang.Rustup' $null
Install-IfMissing 'Node.js LTS' { Test-Command node } 'OpenJS.NodeJS.LTS' $null

# Refresh PATH for this session so freshly installed tools are found.
$env:Path = [Environment]::GetEnvironmentVariable('Path', 'Machine') + ';' + [Environment]::GetEnvironmentVariable('Path', 'User') + ";$env:USERPROFILE\.cargo\bin"

rustup default stable-msvc
npm ci

Write-Host ''
Write-Host 'Prêt. Lancez l''application avec :  npm run dev'
