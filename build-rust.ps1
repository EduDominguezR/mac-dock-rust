# Compila EDRIONYX y deja el paquete en dist-rust\ y Releases-rust\ con SHA-256 verificado
# (smoke test Ola 0 previo a publicar: escaneo Defender, arranque real con --datos, ventana y --exit).
# Uso:  .\build-rust.ps1
# -SoloCompilar deja el ejecutable en el target, sin ejecutar ni empaquetar.
# Toolchain: usa MSVC si existe link.exe; si no, el GNU instalado
# (+stable-x86_64-pc-windows-gnu), igual que el resto de este puerto.
# El destino de compilación va a %TEMP%\opencode\macdock-rust-target
# (CARGO_TARGET_DIR) para no dejar target/ en el proyecto.
# Si hay windres, incrusta MacDock.manifest y dock.ico como recursos;
# si no, copia ambos junto al exe y avisa. No genera instalador: la
# instalación/desinstalación Rust está pendiente (solo en seco).

param([switch]$SoloCompilar, [switch]$DiagnosticoCpu)

$ErrorActionPreference = "Stop"
if ($DiagnosticoCpu -and !$SoloCompilar) { throw 'El diagnóstico de CPU solo se compila para pruebas.' }
$features = if ($DiagnosticoCpu) { @('--features', 'macdock-app/cpu-diagnostics') } else { @() }
$ProgressPreference = "SilentlyContinue"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$rust = Join-Path $root "rust"
$dist = Join-Path $root "dist-rust"
$releases = Join-Path $root "Releases-rust"
$srcDir = Join-Path $root "src"

if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $env:TEMP "opencode\macdock-rust-target"
}
New-Item -ItemType Directory -Force $env:CARGO_TARGET_DIR | Out-Null

$toolchainArgs = @()
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $toolchainArgs = @("+stable-x86_64-pc-windows-gnu")
    Write-Host "Sin link.exe (MSVC): compilando con el toolchain GNU." -ForegroundColor Yellow
}

# Recursos Windows (manifiesto + icono) con windres si está disponible.
$windres = Get-Command x86_64-w64-mingw32-windres -ErrorAction SilentlyContinue
if (-not $windres) { $windres = Get-Command windres -ErrorAction SilentlyContinue }
$resObj = $null
if ($windres) {
    $resDir = Join-Path $env:CARGO_TARGET_DIR "resources"
    New-Item -ItemType Directory -Force $resDir | Out-Null
    $rc = Join-Path $resDir "macdock.rc"
    $manifest = (Join-Path $srcDir "MacDock.manifest") -replace '\\', '/'
    $icon = (Join-Path $srcDir "dock.ico") -replace '\\', '/'
    Set-Content -Encoding ASCII -LiteralPath $rc -Value @(
        "1 RT_MANIFEST `"$manifest`"",
        "1 ICON `"$icon`"",
        '1 VERSIONINFO',
        'FILEVERSION 3,7,0,0',
        'PRODUCTVERSION 3,7,0,0',
        'FILEOS 0x40004',
        'FILETYPE 1',
        'BEGIN',
        '  BLOCK "StringFileInfo"',
        '  BEGIN',
        '    BLOCK "0C0A04B0"',
        '    BEGIN',
        '      VALUE "CompanyName", ""',
        '      VALUE "FileDescription", L"EDRIONYX \x2014 A modern desktop experience for Windows."',
        '      VALUE "FileVersion", "3.7.0.0"',
        '      VALUE "OriginalFilename", "Edrionyx.exe"',
        '      VALUE "InternalName", "Edrionyx.exe"',
        '      VALUE "ProductName", "EDRIONYX"',
        '      VALUE "ProductVersion", "3.7.0.0"',
        '    END',
        '  END',
        '  BLOCK "VarFileInfo"',
        '  BEGIN',
        '    VALUE "Translation", 0x0c0a, 1200',
        '  END',
        'END'
    )
    $resObj = Join-Path $resDir "macdock.res.o"
    & $windres.Source -O coff -i $rc -o $resObj
    if ($LASTEXITCODE -ne 0) { throw "windres fallo." }
    Write-Host "Recursos incrustados: manifiesto PerMonitorV2, dock.ico y VERSIONINFO."
} else {
    Write-Warning "windres no encontrado: el exe no llevara manifiesto/icono incrustados (se copian junto al exe)."
}

Push-Location $rust
try {
    if ($resObj) {
        # link-arg solo para el binario final (cargo rustc), no para el resto.
        & cargo @toolchainArgs rustc --locked --release -p macdock-app @features -- "-C" "link-arg=$resObj"
    } else {
        & cargo @toolchainArgs build --locked --release -p macdock-app @features
    }
    if ($LASTEXITCODE -ne 0) { throw "cargo build/rustc --release fallo." }
} finally { Pop-Location }

$exe = Join-Path $env:CARGO_TARGET_DIR "release\Edrionyx.exe"
if (-not (Test-Path $exe)) { throw "No se encontro el exe compilado: $exe" }
$hashExe = (Get-FileHash -Algorithm SHA256 -LiteralPath $exe).Hash
if ($SoloCompilar) {
    Get-Item -LiteralPath $exe | Select-Object FullName, Length
    Write-Host "SHA-256 Edrionyx.exe = $hashExe"
    return
}
New-Item -ItemType Directory -Force $dist, $releases | Out-Null

# Rollback: conservar el paquete anterior en Releases-rust\anteriores antes de sobrescribir.
$prevExe = Join-Path $dist "Edrionyx.exe"
if (Test-Path $prevExe) {
    $prevHash = (Get-FileHash -Algorithm SHA256 -LiteralPath $prevExe).Hash.Substring(0, 8)
    $anteriores = Join-Path $releases "anteriores"
    New-Item -ItemType Directory -Force $anteriores | Out-Null
    Copy-Item -LiteralPath $prevExe (Join-Path $anteriores ("Edrionyx-" + $prevHash + ".exe")) -Force
    $prevZip = Join-Path $releases "Edrionyx-Portable.zip"
    if (Test-Path $prevZip) { Copy-Item -LiteralPath $prevZip (Join-Path $anteriores ("Edrionyx-Portable-" + $prevHash + ".zip")) -Force }
}

# Smoke test Ola 0: Defender, copia temporal, arranque real, ventana y --exit.
$smokeRoot = Join-Path $env:TEMP "opencode\ola0-smoke"
if (Test-Path $smokeRoot) { Remove-Item $smokeRoot -Recurse -Force }
New-Item -ItemType Directory -Force (Join-Path $smokeRoot "datos") | Out-Null
$smokeExe = Join-Path $smokeRoot "Edrionyx.exe"
Copy-Item -LiteralPath $exe $smokeExe -Force
try {
    Start-MpScan -ScanPath $smokeExe -ScanType CustomScan
    Start-Sleep -Seconds 20
    $det = Get-MpThreatDetection -ErrorAction SilentlyContinue | Where-Object { $_.InitialDetectionTime -gt (Get-Date).AddMinutes(-10) }
    if ($det) { throw ("Defender detecto algo en el exe temporal: " + ($det | Out-String)) }
    Write-Host "Smoke: Defender sin detecciones nuevas."
} catch {
    if ($_.Exception.Message -like "Defender detecto*") { throw }
    Write-Warning ("Smoke: escaneo Defender no disponible (" + $_.Exception.Message + "); NO VERIFICADO.")
}
Add-Type @'
using System;
using System.Runtime.InteropServices;
using System.Text;
public static class SmokeGui {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool EnumWindows(EnumProc cb, IntPtr lp);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetWindowTextW(IntPtr h, StringBuilder sb, int max);
    public delegate bool EnumProc(IntPtr h, IntPtr lp);
    public static bool HasTitle(uint wantPid, string wantTitle) {
        bool found = false;
        EnumWindows((h, lp) => {
            uint pid; GetWindowThreadProcessId(h, out pid);
            if (pid == wantPid) {
                var t = new StringBuilder(256); GetWindowTextW(h, t, 256);
                if (t.ToString() == wantTitle) found = true;
            }
            return true;
        }, IntPtr.Zero);
        return found;
    }
}
'@
[SmokeGui]::SetCursorPos(10, 10) | Out-Null
$smokeDatos = Join-Path $smokeRoot "datos"
$smokeProc = Start-Process -FilePath $smokeExe -ArgumentList "--datos", $smokeDatos -PassThru
Start-Sleep -Seconds 10
if ($smokeProc.HasExited) { throw ("Smoke: el proceso salio antes de 10 s (codigo " + $smokeProc.ExitCode + ").") }
# EnumWindows por pid: FindWindow desde PowerShell (virtualizado a 96 DPI)
# no ve ventanas de procesos PerMonitorV2.
if (-not [SmokeGui]::HasTitle([uint32]$smokeProc.Id, "EDRIONYX")) {
    Stop-Process -Id $smokeProc.Id -Force -ErrorAction SilentlyContinue
    throw "Smoke: no se encontro la ventana EDRIONYX."
}
Write-Host "Smoke: ventana EDRIONYX presente."
$exitProc = Start-Process -FilePath $smokeExe -ArgumentList "--datos", $smokeDatos, "--exit" -PassThru
if (-not $exitProc.WaitForExit(10000)) { throw "Smoke: --exit no termino en 10 s." }
if (-not $smokeProc.WaitForExit(10000)) { throw "Smoke: el proceso principal no salio tras --exit." }
if ($smokeProc.ExitCode -ne 0) { throw ("Smoke: codigo de salida " + $smokeProc.ExitCode + " (esperado 0).") }
Write-Host "Smoke: --exit correcto (salida 0)."
[SmokeGui]::SetCursorPos(10, 10) | Out-Null
Remove-Item $smokeRoot -Recurse -Force

# dist-rust\
Copy-Item -LiteralPath $exe (Join-Path $dist "Edrionyx.exe") -Force
Copy-Item -LiteralPath (Join-Path $srcDir "MacDock.manifest") (Join-Path $dist "Edrionyx.manifest") -Force
Copy-Item -LiteralPath (Join-Path $srcDir "dock.ico") $dist -Force
Copy-Item -LiteralPath (Join-Path $srcDir "fonts\OFL.txt") (Join-Path $dist "Inter-licencia-OFL.txt") -Force
$leeme = Join-Path $root "tools\README-usuario.txt"
Copy-Item -LiteralPath $leeme -Destination (Join-Path $dist "LEEME.txt") -Force

# Verificación SHA-256 archivo a archivo
$hashDist = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $dist "Edrionyx.exe")).Hash
if ($hashExe -ne $hashDist) { throw "SHA-256 de dist-rust\Edrionyx.exe no coincide con el compilado." }
Write-Host "SHA-256 Edrionyx.exe = $hashExe"

# Releases-rust\Edrionyx-Portable.zip
$stage = Join-Path $env:CARGO_TARGET_DIR "portable-stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item -LiteralPath $exe (Join-Path $stage "Edrionyx.exe") -Force
Copy-Item -LiteralPath (Join-Path $srcDir "MacDock.manifest") (Join-Path $stage "Edrionyx.manifest") -Force
Copy-Item -LiteralPath (Join-Path $srcDir "dock.ico") $stage -Force
Copy-Item -LiteralPath (Join-Path $srcDir "fonts\OFL.txt") (Join-Path $stage "Inter-licencia-OFL.txt") -Force
Copy-Item -LiteralPath $leeme -Destination (Join-Path $stage "LEEME.txt") -Force
$portableZip = Join-Path $releases "Edrionyx-Portable.zip"
Remove-Item $portableZip -ErrorAction SilentlyContinue
$package = "Edrionyx.exe", "LEEME.txt", "Inter-licencia-OFL.txt", "Edrionyx.manifest", "dock.ico" |
    ForEach-Object { Join-Path $stage $_ }
Compress-Archive -LiteralPath $package -DestinationPath $portableZip
$hashZip = (Get-FileHash -Algorithm SHA256 -LiteralPath $portableZip).Hash
Write-Host "Listo: $dist\Edrionyx.exe"
Write-Host "Listo: $portableZip (SHA-256 $hashZip)"
