param([switch]$NoPath, [switch]$InstallRust)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'Infinite'
$marker = Join-Path $root '.infinite-managed'
$payload = Join-Path $PSScriptRoot 'payload\inf.exe'
if (!(Test-Path -LiteralPath $payload -PathType Leaf)) { throw 'Missing installer payload' }
if (Test-Path -LiteralPath $root) {
    if ((Get-Item -LiteralPath $root -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Refusing reparse point' }
    if (!(Test-Path -LiteralPath $marker -PathType Leaf) -or (Get-Content -LiteralPath $marker -Raw).Trim() -ne 'INFINITE user installation v1') { throw 'Refusing unmanaged installation directory' }
}
New-Item -ItemType Directory -Path $root -Force | Out-Null
foreach ($name in @('inf.exe','uninstall.ps1','uninstall.cmd','.infinite-managed','path-added')) {
    $file = Join-Path $root $name
    if ((Test-Path -LiteralPath $file) -and ((Get-Item -LiteralPath $file -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw "Refusing reparse point: $file" }
}
Set-Content -LiteralPath $marker -Value 'INFINITE user installation v1' -Encoding ASCII
Copy-Item -LiteralPath $payload -Destination (Join-Path $root 'inf.exe') -Force
foreach ($name in @('uninstall.ps1','uninstall.cmd')) {
    Copy-Item -LiteralPath (Join-Path $PSScriptRoot $name) -Destination (Join-Path $root $name) -Force
}
if (!$NoPath) {
    $old = [Environment]::GetEnvironmentVariable('Path','User')
    $entries = @($old -split ';' | Where-Object { $_ })
    if ($entries -notcontains $root) {
        [Environment]::SetEnvironmentVariable('Path', (($entries + $root) -join ';'), 'User')
        Set-Content -LiteralPath (Join-Path $root 'path-added') -Value 'yes' -Encoding ASCII
    }
}
if ($InstallRust) {
    if (!(Get-Command rustc -ErrorAction SilentlyContinue)) {
        if (!(Get-Command winget -ErrorAction SilentlyContinue)) { throw 'Install Rust from https://rustup.rs/ (winget unavailable)' }
        & winget install --id Rustlang.Rustup --exact --source winget
        if ($LASTEXITCODE -ne 0) { throw 'Rustup installation failed' }
    } elseif (Get-Command rustup -ErrorAction SilentlyContinue) {
        & rustup toolchain install stable
        if ($LASTEXITCODE -ne 0) { throw 'Rust toolchain installation failed' }
    }
}
& (Join-Path $root 'inf.exe') doctor
if ($LASTEXITCODE -ne 0) { throw 'Installed CLI health check failed' }
Write-Host "Installed in $root. Reopen terminal to refresh PATH. Run uninstall.cmd to remove."
