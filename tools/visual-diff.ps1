# Puerta visual del Dock: captura el ORIGINAL (portable de mac-os-main\Releases)
# y el RUST con el mismo --datos, mismo monitor/DPI y cursor en posiciones fijas,
# y compara píxel a píxel con tools/visual_diff.py (tolerancia ±3, umbral 1 %).
#
# Uso:  .\tools\visual-diff.ps1
# Requiere: build de Rust en %TEMP%\opencode\macdock-rust-target\debug\MacDock.exe
# (cargo build -p macdock-app) y el zip portable original en
# ..\mac-os-main\Releases\MacDock-Portable.zip (o -OriginalZip).
# Las capturas y el mapa de calor quedan en docs\img\rust-vs-original\.
# OJO: mueve el cursor real y lanza el MacDock original unos segundos; si
# Defender marca algo, el script se detiene (parada obligatoria).
param(
    [string]$OriginalZip = "",
    [string]$WorkDir = ""
)
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent $PSScriptRoot
if (-not $OriginalZip) { $OriginalZip = Join-Path (Split-Path $root -Parent) "mac-os-main\Releases\MacDock-Portable.zip" }
if (-not $WorkDir) { $WorkDir = Join-Path $env:TEMP "opencode\dock-gate" }
$datos = Join-Path $WorkDir "datos"
$rustExe = Join-Path $env:TEMP "opencode\macdock-rust-target\debug\MacDock.exe"
$outDir = Join-Path $root "docs\img\rust-vs-original"
New-Item -ItemType Directory -Force $datos, $outDir, $WorkDir | Out-Null
if (-not (Test-Path $rustExe)) { throw "Falta el exe Rust de debug: $rustExe (cargo build -p macdock-app)" }
if (-not (Test-Path $OriginalZip)) { throw "Falta el portable original: $OriginalZip" }
Add-Type -AssemblyName System.Windows.Forms
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class GateInput {
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern void mouse_event(uint f, int x, int y, uint d, UIntPtr e);
    [DllImport("user32.dll")] public static extern uint GetDpiForSystem();
    [DllImport("user32.dll", SetLastError=true)] public static extern IntPtr OpenInputDesktop(uint flags, bool inherit, uint desiredAccess);
    [DllImport("user32.dll")] public static extern bool CloseDesktop(IntPtr h);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr h, out uint pid);
}
'@

# Guarda de sesión (ajuste v5 §3): con la sesión bloqueada las capturas
# salen del escritorio pelado y la puerta no vale. Se aborta con código 2
# sin reintentar: la puerta queda registrada en docs/PUERTAS-PENDIENTES.md.
function Test-SessionActive {
    $h = [GateInput]::OpenInputDesktop(0, $false, 1)
    if ($h -eq [IntPtr]::Zero) { return $false }
    [void][GateInput]::CloseDesktop($h)
    # En Windows 11 la pantalla de bloqueo vive en el escritorio Default
    # (LockApp en primer plano): OpenInputDesktop no basta para detectarla.
    $fg = [GateInput]::GetForegroundWindow()
    if ($fg -eq [IntPtr]::Zero) { return $false }
    [uint32]$fgPid = 0
    [void][GateInput]::GetWindowThreadProcessId($fg, [ref]$fgPid)
    $proc = Get-Process -Id $fgPid -ErrorAction SilentlyContinue
    if ($proc -and ($proc.ProcessName -in @("LockApp", "LogonUI"))) { return $false }
    return $true
}
if (-not (Test-SessionActive)) {
    Write-Host "PUERTA NO VERIFICADA (sesión no activa): escritorio de entrada bloqueado. Ver docs/PUERTAS-PENDIENTES.md"
    exit 2
}

function Capture-Rect([int]$X, [int]$Y, [int]$W, [int]$H, [string]$Path) {
    $env:MACDOCK_TEST_CAPTURE_RECT = "$X,$Y,$W,$H,$Path"
    & $rustExe --datos $datos | Out-Null
    Remove-Item Env:MACDOCK_TEST_CAPTURE_RECT -ErrorAction SilentlyContinue
    if (-not (Test-Path $Path)) { throw "Captura falló: $Path" }
}

# La geometría física la calcula el propio Rust (PerMonitorV2) tras sembrar
# los datos y se lee de dock-geometry.txt; PowerShell está virtualizado a 96 DPI
# y sus valores no sirven para elrectángulo de captura.
$winX = 0; $winY = 0; $W = 0; $H = 0; $s = 1.0
$explorerCx = 0; $downloadsCx = 0; $iconY = 0
$capX = 0; $capY = 0; $capW = 0; $capH = 0

# --- 1) Rust: siembra datos y captura sus estados ---
Write-Host "Rust: sembrando datos y capturando estados..."
$gateConfig = @"
IconSize=48
Magnification=1.8
Magnify=1
AutoHide=0
HideTaskbar=0
MenuBar=0
Isla=0
AutoTheme=0
LanzadorEnDock=1
InicioEnDock=1
PerifericosDock=0
BarraMinima=0
"@
# La siembra (Apps/order) la hace la propia prueba del Dock, que lee esta
# misma config (load_or_create_config solo escribe si falta el archivo).
Set-Content -Encoding ASCII -LiteralPath (Join-Path $datos "config.ini") -Value $gateConfig
# Orden inicial también antes de la corrida: la fase 3 del arnés reordena
# y persiste order.txt; sin restaurar aquí, una corrida manual previa
# (hold/medición) contamina el orden de esta puerta.
Set-Content -Encoding ASCII -LiteralPath (Join-Path $datos "order.txt") -Value @("Explorador.lnk", "Bloc de notas.lnk", "Calculadora.lnk")
$env:MACDOCK_TEST_DOCK_WINDOW = "1"
$p = Start-Process -FilePath $rustExe -ArgumentList "--datos", $datos -Wait -PassThru -NoNewWindow
Remove-Item Env:MACDOCK_TEST_DOCK_WINDOW -ErrorAction SilentlyContinue
if ($p.ExitCode -ne 0) { throw "La prueba del Dock Rust salió con $($p.ExitCode)" }
# Restaurar el orden inicial (la prueba reordenó una app al tercer lugar).
Set-Content -Encoding ASCII -LiteralPath (Join-Path $datos "order.txt") -Value @("Explorador.lnk", "Bloc de notas.lnk", "Calculadora.lnk")
# Geometría física desde el Rust (x,y,w,h,escala,centroExplorador,centroDescargas).
$env:MACDOCK_TEST_DOCK_GEOMETRY = "1"
$pGeo = Start-Process -FilePath $rustExe -ArgumentList "--datos", $datos -Wait -PassThru -NoNewWindow
Remove-Item Env:MACDOCK_TEST_DOCK_GEOMETRY -ErrorAction SilentlyContinue
$geo = (Get-Content (Join-Path $datos "dock-geometry.txt") -Raw).Trim().Split(",")
$winX = [int]$geo[0]; $winY = [int]$geo[1]; $W = [int]$geo[2]; $H = [int]$geo[3]
$s = [double]::Parse($geo[4], [cultureinfo]::InvariantCulture)
$explorerCx = [int]$geo[5]; $downloadsCx = [int]$geo[6]
# PowerShell está virtualizado a 96 DPI: SetCursorPos usa coordenadas lógicas.
$explorerCxL = [int]($explorerCx / $s); $downloadsCxL = [int]($downloadsCx / $s)
$Ic = 48 * $s; $PadY = 5 * $s; $BarH = $Ic + $PadY * 2 + 3 * $s; $BottomM = 5 * $s
$iconY = $winY + [int]($H - $BottomM - $BarH + $PadY + $Ic / 2)
$capX = $winX - 12; $capY = $winY - 12; $capW = $W + 24; $capH = $H + 24
Write-Host "Geometría Dock: x=$winX y=$winY ${W}x${H} escala=$s exploradorCx=$explorerCx descargasCx=$downloadsCx iconY=$iconY"

# --- 2) Original portable ---
$origDir = Join-Path $WorkDir "orig"
if (Test-Path $origDir) { Remove-Item $origDir -Recurse -Force }
New-Item -ItemType Directory -Force $origDir | Out-Null
Expand-Archive -LiteralPath $OriginalZip -DestinationPath $origDir -Force
$origExe = Join-Path $origDir "MacDock.exe"
if (-not (Test-Path $origExe)) { throw "El portable no trae MacDock.exe" }
Write-Host "Original SHA-256: $((Get-FileHash -Algorithm SHA256 $origExe).Hash)"
$gateStart = Get-Date
$orig = Start-Process -FilePath $origExe -ArgumentList "--datos", $datos -PassThru
try {
    Start-Sleep 6
    $det = @(Get-MpThreatDetection -ErrorAction SilentlyContinue | Where-Object { $_.InitialDetectionTime -gt $gateStart })
    if ($det.Count -gt 0) { throw "Defender marcó algo nuevo: PARADA OBLIGATORIA (ver Get-MpThreatDetection)" }
    # Reposo
    [void][GateInput]::SetCursorPos(10, 10); Start-Sleep -Milliseconds 900
    Capture-Rect $capX $capY $capW $capH "$outDir\reposo-original.bmp"
    # Lupa (+indicador+tooltip) sobre Explorador (coords lógicas por virtualización).
    # 330 ms: la lupa ya asentó (snap a |target-mag|<0,01 en ~276 ms con tau
    # 0,060, Dock.cs:3735) y la vista previa aún no salta (retardo 400 ms,
    # Dock.cs:4393; es otra pieza, puerta propia en Ola A).
    [void][GateInput]::SetCursorPos($explorerCxL, [int]($iconY / $s)); Start-Sleep -Milliseconds 330
    Capture-Rect $capX $capY $capW $capH "$outDir\lupa-original.bmp"
    # Vista previa (hover mantenido)
    Start-Sleep -Milliseconds 1600
    Capture-Rect ($winX - 12) ($winY - 240) ($W + 24) ($H + 240 + 12) "$outDir\vista-original.bmp"
    # Pila de Descargas (clic)
    [void][GateInput]::SetCursorPos($downloadsCxL, [int]($iconY / $s)); Start-Sleep -Milliseconds 500
    [GateInput]::mouse_event(0x2, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 120
    [GateInput]::mouse_event(0x4, 0, 0, 0, [UIntPtr]::Zero); Start-Sleep -Milliseconds 900
    Capture-Rect ($winX - 12) ($winY - 330) ($W + 24) ($H + 330 + 12) "$outDir\pila-original.bmp"
    [void][GateInput]::SetCursorPos(10, 10)
}
finally {
    Stop-Process -Id $orig.Id -Force -ErrorAction SilentlyContinue
}

# --- 3) Copias Rust a la carpeta de la puerta ---
Copy-Item (Join-Path $datos "dock.bmp") (Join-Path $outDir "reposo-rust.bmp") -Force
Copy-Item (Join-Path $datos "dock-lupa.bmp") (Join-Path $outDir "lupa-rust.bmp") -Force
if (Test-Path (Join-Path $datos "dock-pila.bmp")) { Copy-Item (Join-Path $datos "dock-pila.bmp") (Join-Path $outDir "pila-rust.bmp") -Force }
if (Test-Path (Join-Path $datos "dock-vista.bmp")) { Copy-Item (Join-Path $datos "dock-vista.bmp") (Join-Path $outDir "vista-rust.bmp") -Force }

# --- 4) Diff ---
Write-Host "Dock rect: x=$winX y=$winY ${W}x${H} (escala $s)"
python (Join-Path $root "tools\visual_diff.py") --out $outDir --tol 3 `
    --pair "reposo|$outDir\reposo-original.bmp|$outDir\reposo-rust.bmp" `
    --pair "lupa|$outDir\lupa-original.bmp|$outDir\lupa-rust.bmp" `
    --pair "vista|$outDir\vista-original.bmp|$outDir\vista-rust.bmp" `
    --pair "pila|$outDir\pila-original.bmp|$outDir\pila-rust.bmp"
