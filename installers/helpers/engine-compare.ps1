param([Parameter(Mandatory=$true)][string]$Source)
$ErrorActionPreference = 'Stop'
$inf = Join-Path (Split-Path $PSScriptRoot) 'inf.exe'
$temp = Join-Path ([IO.Path]::GetTempPath()) ('inf-compare-' + [Guid]::NewGuid())
New-Item -ItemType Directory -Path $temp | Out-Null
try {
    $output = @{}
    foreach ($mode in @('run','run-ir','run-opt')) {
        $output[$mode] = (& $inf $mode $Source | Out-String)
        if ($LASTEXITCODE -ne 0) { throw "$mode failed" }
    }
    $native = Join-Path $temp 'native.exe'
    & $inf build-native $Source -o $native
    if ($LASTEXITCODE -ne 0) { throw 'Native build failed' }
    $actual = (& $native | Out-String)
    if ($LASTEXITCODE -ne 0 -or $actual -cne $output['run'] -or $actual -cne $output['run-ir'] -or $actual -cne $output['run-opt']) { throw 'Engine output mismatch' }
    Write-Host 'All four outputs match.'
} finally { Remove-Item -LiteralPath $temp -Recurse -Force }
