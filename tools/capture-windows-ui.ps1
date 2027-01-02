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
using System.Text;
public static class InfiniteCapture {
    [StructLayout(LayoutKind.Sequential)]
    public struct RECT { public int Left, Top, Right, Bottom; }
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr h, IntPtr dc, uint flags);
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("dwmapi.dll")] public static extern int DwmGetWindowAttribute(IntPtr h, uint attr, out RECT r, int bytes);
    private delegate bool EnumProc(IntPtr h, IntPtr data);
    [DllImport("user32.dll")] private static extern bool EnumChildWindows(IntPtr h, EnumProc proc, IntPtr data);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern IntPtr SendMessageTimeoutW(IntPtr h, uint msg, IntPtr w, StringBuilder s, uint flags, uint timeout, out IntPtr result);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern int GetClassNameW(IntPtr h, StringBuilder s, int n);
    [DllImport("user32.dll")] public static extern bool PostMessageW(IntPtr h, uint msg, IntPtr w, IntPtr l);
    public static IntPtr FindButton(IntPtr window, string label) {
        IntPtr result = IntPtr.Zero;
        EnumChildWindows(window, (child, data) => {
            var text = new StringBuilder(256);
            var cls = new StringBuilder(64);
            GetClassNameW(child, cls, cls.Capacity);
            if (cls.ToString() != "Button") return true;
            IntPtr read;
            SendMessageTimeoutW(child, 0x000D, new IntPtr(text.Capacity), text, 2, 1000, out read);
            if (text.ToString() == label) {
                result = child;
                return false;
            }
            return true;
        }, IntPtr.Zero);
        return result;
    }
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
            # DWM bounds exclude transparent resizing margins and the desktop behind them.
            $visible = New-Object InfiniteCapture+RECT
            if ([InfiniteCapture]::DwmGetWindowAttribute($handle, 9, [ref]$visible, 16) -eq 0 -and
                $visible.Right -gt $visible.Left -and $visible.Bottom -gt $visible.Top) {
                $graphics.Dispose()
                $bitmap.Dispose()
                $w = $visible.Right - $visible.Left
                $h = $visible.Bottom - $visible.Top
                $bitmap = New-Object System.Drawing.Bitmap($w, $h)
                $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
                $rect = $visible
            }
            $graphics.CopyFromScreen($rect.Left, $rect.Top, 0, 0, $bitmap.Size)
        } catch {
            $graphics.Dispose()
            $bitmap.Dispose()
            if (-not [InfiniteCapture]::GetWindowRect($handle, [ref]$rect)) { throw "No fallback rectangle: $Name" }
            $w = $rect.Right - $rect.Left
            $h = $rect.Bottom - $rect.Top
            $bitmap = New-Object System.Drawing.Bitmap($w, $h)
            $graphics = [System.Drawing.Graphics]::FromImage($bitmap)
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

# Review the shipped shared launcher using actual native button messages.
$demoSource = New-Item -ItemType Directory -Force (Join-Path $env:RUNNER_TEMP "native-demo-review")
@'
from pathlib import Path
from tools.desktop_examples import suite_source
import sys
root = Path(sys.argv[1])
source, config = suite_source()
(root / "ui").mkdir(exist_ok=True)
(root / "main.infy").write_text(source, encoding="utf-8")
(root / "ui/native.conf").write_text(config, encoding="utf-8")
'@ | python - $demoSource.FullName
if ($LASTEXITCODE -ne 0) { throw "Cannot generate the shared launcher source" }
$launcher = Join-Path $demoSource.FullName "inf-examples.exe"
& $cliPath build (Join-Path $demoSource.FullName "main.infy") -o $launcher --engine infinite --ui native
if ($LASTEXITCODE -ne 0) { throw "Cannot build shared launcher for visual review" }
function Click-NativeButton([System.Diagnostics.Process]$Process, [string]$Label) {
    for ($retry = 0; $retry -lt 100; $retry++) {
        $Process.Refresh()
        if ($Process.HasExited) { throw "Launcher exited before finding $Label" }
        $child = [InfiniteCapture]::FindButton($Process.MainWindowHandle, $Label)
        if ($child -ne [IntPtr]::Zero) {
            if (-not [InfiniteCapture]::PostMessageW($child, 0x00F5, [IntPtr]::Zero, [IntPtr]::Zero)) { throw "Cannot click $Label" }
            return
        }
        Start-Sleep -Milliseconds 100
    }
    throw "Missing native button: $Label"
}
$demo = Start-Process -FilePath $launcher -PassThru
try {
    Save-NativeWindow $demo "examples-menu"
    foreach ($label in @("Calculator", "Block Shift", "Typing Practice")) {
        Click-NativeButton $demo $label
        Start-Sleep -Milliseconds 600
        Save-NativeWindow $demo ("examples-" + $label.ToLowerInvariant().Replace(" ", "-"))
        Click-NativeButton $demo "Back to examples"
        Start-Sleep -Milliseconds 600
    }
} finally {
    if (-not $demo.HasExited) { Stop-Process -Id $demo.Id -Force }
    [void]$demo.WaitForExit(10000)
    $demo.Dispose()
}
Write-Host "Captured four shared launcher windows"
