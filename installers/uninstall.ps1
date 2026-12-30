param([switch]$NoPath)
$ErrorActionPreference = 'Stop'
$root = Join-Path $env:LOCALAPPDATA 'Infinite'
$marker = Join-Path $root '.infinite-managed'
if (!(Test-Path -LiteralPath $root -PathType Container) -or ((Get-Item -LiteralPath $root -Force).Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'No managed INFINITE installation found' }
if (!(Test-Path -LiteralPath $marker -PathType Leaf) -or ((Get-Item -LiteralPath $marker -Force).Attributes -band [IO.FileAttributes]::ReparsePoint) -or (Get-Content -LiteralPath $marker -Raw).Trim() -ne 'INFINITE user installation v1') { throw 'No managed INFINITE installation found' }
if (!$NoPath -and (Test-Path -LiteralPath (Join-Path $root 'path-added'))) {
    $old = [Environment]::GetEnvironmentVariable('Path','User')
    $entries = @($old -split ';' | Where-Object { $_ -and $_ -ne $root })
    [Environment]::SetEnvironmentVariable('Path', ($entries -join ';'), 'User')
}
foreach ($name in @('inf.exe','uninstall.cmd','uninstall.ps1','path-added','.infinite-managed')) {
    $file = Join-Path $root $name
    if (Test-Path -LiteralPath $file -PathType Leaf) { Remove-Item -LiteralPath $file -Force }
}
if (!(Get-ChildItem -LiteralPath $root -Force)) { Remove-Item -LiteralPath $root }
Write-Host 'INFINITE removed. Projects and Rust remain untouched.'
