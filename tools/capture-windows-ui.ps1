# Capture the actual built HWNDs; no browser mockups or simulated layout.
param(
    [string]$Cli = "target/debug/inf.exe",
    [string]$Output = "review-windows"
)
$ErrorActionPreference = "Stop"
Add-Type -AssemblyName System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class InfiniteCapture {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
}
'@
[void][InfiniteCapture]::SetProcessDPIAware()
$cliPath = (Resolve-Path $Cli).Path
$folder = New-Item -ItemType Directory -Force $Output
$catalog = Get-Content -Raw uilibs/native-samples/catalog.json | ConvertFrom-Json
function Save-NativeWindow([System.Diagnostics.Process]$Process, [string]$Name) {
    $handle = [IntPtr]::Zero
    for ($attempt = 0; $attempt -lt 100; $attempt++) {
        $Process.Refresh()
        if ($Process.HasExited) { throw "Window exited before capture: $Name" }
        $handle = $Process.MainWindowHandle
        if ($handle -ne [IntPtr]::Zero) { break }
        Start-Sleep -Milliseconds 100
    }
    if ($handle -eq [IntPtr]::Zero) { throw "No HWND: $Name" }
    [void][InfiniteCapture]::SetForegroundWindow($handle)
    Start-Sleep -Milliseconds 450
    $rect = New-Object InfiniteCapture+RECT
    if (-not [InfiniteCapture]::GetWindowRect($handle, [ref]$rect)) { throw "No window rectangle: $Name" }
    $w = $rect.Right - $rect.Left
    $h = $rect.Bottom - $rect.Top
    if ($w -le 0 -or $h -le 0 -or ($w*$h -gt 16000000)) { throw "Invalid capture size: $Name" }
    $bitmap = New-Object System.Drawing.Bitmap($w, $h)
    $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
    try {
        # Prefer the visible window. On a noninteractive Windows runner this may fail.
        try {
            if ([InfiniteCapture]::GetForegroundWindow() -ne $handle) { throw "Window is not foreground" }
            $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bitmap.Size)
        } catch {
            $dc = $graphics.GetHdc()
            try {
                if (-not [InfiniteCapture]::PrintWindow($handle, $dc, 2)) { throw "Cannot capture HWND: $Name" }
            } finally { $graphics.ReleaseHdc($dc) }
        }
        $colors = [System.Collections.Generic.HashSet[int]]::new()
        for ($y = 0; $y -lt $h; $y += 8) {
            for ($x = 0; $x -lt $w; $x += 8) {
                [void]$colors.Add($bitmap.GetPixel($x, $y).ToArgb())
            }
        }
        if ($colors.Count -lt 4) { throw "Blank native screenshot: $Name" }
        $bitmap.Save((Join-Path $folder.FullName "$Name.png"), [System.Drawing.Imaging.ImageFormat]::Png)
    } finally { $graphics.Dispose(); $bitmap.Dispose() }
}
foreach ($entry in $catalog.PSObject.Properties) {
    $key = $entry.Name
    $app = Join-Path $folder.FullName "$key.exe"
    & $cliPath build "uilibs/native-samples/$($entry.Value.path)/main.infy" -o $app --engine infinite --ui native
    if ($LASTEXITCODE -ne 0) { throw "Build failed: $key" }
    $smoke = Start-Process -FilePath $app -ArgumentList "--smoke" -PassThru -Wait
    if ($smoke.ExitCode -ne 0) { throw "Native widget smoke failed: $key" }
    $smoke.Dispose()
    $process = Start-Process -FilePath $app -PassThru
    try { Save-NativeWindow $process $key }
    finally {
        if (-not $process.HasExited) { Stop-Process -Id $process.Id -Force }
        if (-not $process.WaitForExit(10000)) { throw "Native review app did not exit: $key" }
        $process.Dispose()
    }
}
Write-Host "Captured $($catalog.PSObject.Properties.Count) actual native windows"

# Capture the real setup wizard, including review/back and progress/finish.
# The debug native-smoke path never writes to the installation directory.
$setup = (Resolve-Path "target/debug/inf-setup.exe").Path
$handshake = New-Item -ItemType Directory -Path (Join-Path $env:RUNNER_TEMP "installer-capture") -Force
$env:INFINITE_NATIVE_SMOKE_CAPTURE = $handshake.FullName
$wizard = Start-Process -FilePath $setup -ArgumentList @("--gui", "--native-smoke", "--lang", "uz") -PassThru
try {
    $names = @("setup-01-selection", "setup-02-review", "setup-03-back", "setup-04-confirm", "setup-05-progress", "setup-06-finish")
    for ($step = 0; $step -lt $names.Count; $step++) {
        $ready = Join-Path $handshake.FullName "step-$step.ready"
        $deadline = [DateTime]::UtcNow.AddSeconds(60)
        while (-not (Test-Path $ready)) {
            $wizard.Refresh()
            if ($wizard.HasExited -or [DateTime]::UtcNow -gt $deadline) { throw "Setup did not present stage $step" }
            Start-Sleep -Milliseconds 100
        }
        Save-NativeWindow $wizard $names[$step]
        [System.IO.File]::WriteAllText((Join-Path $handshake.FullName "step-$step.captured"), "captured")
    }
    if (-not $wizard.WaitForExit(30000) -or $wizard.ExitCode -ne 0) { throw "Native setup smoke failed" }
} finally {
    Remove-Item Env:INFINITE_NATIVE_SMOKE_CAPTURE
    if (-not $wizard.HasExited) { Stop-Process -Id $wizard.Id -Force }
    $wizard.Dispose()
}
Write-Host "Captured six native setup stages"
