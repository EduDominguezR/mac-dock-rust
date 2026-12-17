# Ejecutar desde un escritorio desbloqueado. No instala ni publica.
param(
    [string]$RustExe,
    [string]$ReleaseExe,
    [string]$OriginalExe,
    [string]$OriginalSha256,
    [string]$ConfigCompleto,
    [string[]]$ConfigIncrementos = @()
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$started = Get-Date
$root = Split-Path -Parent $PSScriptRoot
$temp = Join-Path $env:TEMP 'opencode'
$run = Join-Path $temp ('validar-rust-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
. (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')

function Invoke-Arnes($Binary, [string]$Flag, [string]$Value, [int]$TimeoutMs) {
    Assert-ValidationSession
    Assert-ValidationNoMacDock
    Assert-ValidationDefender $started @($Binary.Path)
    if ((Get-FileHash -LiteralPath $Binary.Path -Algorithm SHA256).Hash -ne $Binary.Hash) { throw 'Cambió el arnés escaneado.' }
    $data = Join-Path $run $Flag
    New-Item -ItemType Directory -Path $data | Out-Null
    @('HideTaskbar=0', 'AppNap=0', 'DesktopMenu=0', 'MenuBar=0', 'Isla=0') |
        Set-Content -Encoding ASCII -LiteralPath (Join-Path $data 'config.ini')
    $saved = [Environment]::GetEnvironmentVariable($Flag, 'Process')
    try {
        [Environment]::SetEnvironmentVariable($Flag, $Value, 'Process')
        $proc = Start-Process -FilePath $Binary.Path -ArgumentList @('--datos', ('"' + $data + '"')) -PassThru
        if (!$proc.WaitForExit($TimeoutMs)) {
            throw "FALLIDA: $Flag no terminó; PID de prueba $($proc.Id)."
        }
        Assert-ValidationDefender $started @($Binary.Path)
        Assert-ValidationSession
        if ($proc.ExitCode -ne 0) { throw "FALLIDA: $Flag salió con $($proc.ExitCode)." }
    } finally {
        [Environment]::SetEnvironmentVariable($Flag, $saved, 'Process')
        Assert-ValidationDefender $started @($Binary.Path)
    }
}

function Measure-Profile($Binary, [string]$Label, [string]$ConfigPath) {
    Assert-ValidationSession
    Assert-ValidationNoMacDock
    Assert-ValidationDefender $started @($Binary.Path)
    if ((Get-FileHash -LiteralPath $Binary.Path -Algorithm SHA256).Hash -ne $Binary.Hash) { throw 'Cambió el release escaneado.' }
    $data = Join-Path $run ('memoria-' + $Label)
    New-Item -ItemType Directory -Path $data | Out-Null
    $config = if ($ConfigPath) { @(Get-Content -LiteralPath $ConfigPath) } else { @('MenuBar=1','Isla=1','IslaMedia=0') }
    $config = @($config | Where-Object { $_ -notmatch '^\s*(HideTaskbar|DesktopMenu|AppNap|ReserveSpace|Diagnostico)\s*=' })
    $config += @('HideTaskbar=0', 'DesktopMenu=0', 'AppNap=0', 'ReserveSpace=0', 'Diagnostico=0')
    [IO.File]::WriteAllLines((Join-Path $data 'config.ini'), [string[]]$config)
    $foreground = [MacDockValidationInput]::GetForegroundWindow()
    $proc = Start-Process -FilePath $Binary.Path -ArgumentList @('--datos', ('"' + $data + '"')) -PassThru
    $hwnd = [IntPtr]::Zero
    try {
        Start-Sleep -Seconds 10
        Assert-ValidationSession
        $hwnd = [MacDockValidationInput]::OwnedWindow($proc.Id, 'MacDockDock')
        if ($proc.HasExited -or $hwnd -eq [IntPtr]::Zero) { throw "FALLIDA: no apareció el Dock en $Label." }
        if ([MacDockValidationInput]::GetForegroundWindow() -ne $foreground) { throw 'NO VERIFICADA: cambió el primer plano.' }
        $proc.Refresh()
        $cpu = $proc.TotalProcessorTime.TotalSeconds
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $measure = @(& (Join-Path $PSScriptRoot 'medir.ps1') -Proceso $proc.ProcessName -Muestras 36 -IntervaloSeg 5)
        $seconds = $clock.Elapsed.TotalSeconds
        $proc.Refresh()
        $cpuPct = 100 * ($proc.TotalProcessorTime.TotalSeconds - $cpu) / $seconds
        $measure | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $data 'medir.txt')
        Assert-ValidationSession
        if ([MacDockValidationInput]::GetForegroundWindow() -ne $foreground) { throw 'NO VERIFICADA: cambió el primer plano durante la medición.' }
        if ($seconds -lt 180 -or ($measure | Where-Object { $_ -match '^\d+: procesos=(?!1 )' })) {
            throw 'NO VERIFICADA: la ventana de CPU fue demasiado corta o incluyó otro proceso.'
        }
        $proc.Modules | Sort-Object ModuleName | Select-Object -ExpandProperty ModuleName |
            Set-Content -Encoding UTF8 -LiteralPath (Join-Path $data 'modulos.txt')
        $samples = @($measure | Where-Object { $_ -match '^\d+: procesos=1 ' })
        if ($samples.Count -ne 36) { throw "FALLIDA: se esperaban 36 muestras y llegaron $($samples.Count)." }
        $windowMedians = @(for ($minute = 0; $minute -lt 3; $minute++) {
            $sorted = @($samples | Select-Object -Skip ($minute * 12) -First 12 | ForEach-Object {
                if ($_ -notmatch 'Private=(\d+(?:[.,]\d+)?) MiB') { throw 'Muestra de Private no reconocida.' }
                [double]::Parse($Matches[1].Replace(',', '.'), [Globalization.CultureInfo]::InvariantCulture)
            } | Sort-Object)
            ($sorted[5] + $sorted[6]) / 2
        })
        [pscustomobject]@{
            Perfil = $Label; PrivateMiB = ($windowMedians | Sort-Object)[1]
            PrivateMedianas60s = $windowMedians; CPUUnNucleoPct = $cpuPct
            CPUMaquinaPct = $cpuPct / [Environment]::ProcessorCount; Segundos = $seconds
            SHA256 = $Binary.Hash; Detalle = @($measure | Select-Object -Last 8)
        }
    } finally {
        Assert-ValidationDefender $started @($Binary.Path)
        if (!$proc.HasExited) {
            if ($hwnd -eq [IntPtr]::Zero) { $hwnd = [MacDockValidationInput]::OwnedWindow($proc.Id, 'MacDockDock') }
            if ($hwnd -eq [IntPtr]::Zero -or
                ![MacDockValidationInput]::PostMessageW($hwnd, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) -or
                !$proc.WaitForExit(10000)) { throw "No se confirmó el cierre normal del PID de prueba $($proc.Id)." }
        }
        Assert-ValidationDefender $started @($Binary.Path)
    }
    if ($proc.ExitCode -ne 0) { throw "FALLIDA: código $($proc.ExitCode) en $Label." }
}

Assert-ValidationDefender $started @()
Assert-ValidationSession
Assert-ValidationNoMacDock
New-Item -ItemType Directory -Path $run | Out-Null
Write-Host "Resultados: $run"
if ($OriginalExe -or $OriginalSha256) {
    if (!$OriginalExe -or $OriginalSha256 -notmatch '^[a-f0-9]{64}$') { throw 'Indica tanto el juez original autorizado como su SHA-256.' }
}

if (!$RustExe -or !$ReleaseExe) {
    $env:CARGO_TARGET_DIR = Join-Path $temp 'validar-rust-target'
    $tc = if (Get-Command link.exe -ErrorAction SilentlyContinue) { @() } else { @('+stable-x86_64-pc-windows-gnu') }
    Push-Location (Join-Path $root 'rust')
    try {
        if (!$RustExe) {
            & cargo @tc build --locked -p macdock-app --features test-harness
            Assert-ValidationDefender $started @()
            if ($LASTEXITCODE -ne 0) { throw 'FALLIDA: compilación del arnés.' }
            $RustExe = Join-Path $env:CARGO_TARGET_DIR 'debug\MacDock.exe'
        }
        if (!$ReleaseExe) {
            $windres = Get-Command x86_64-w64-mingw32-windres,windres -ErrorAction SilentlyContinue | Select-Object -First 1
            if (!$windres) { throw 'Se necesita windres para el manifiesto del release de medición.' }
            $assets = (Join-Path $root 'src').Replace('\', '/')
            $rc = Join-Path $run 'macdock.rc'
            $res = Join-Path $run 'macdock.res.o'
            @("1 RT_MANIFEST `"$assets/MacDock.manifest`"", "1 ICON `"$assets/dock.ico`"") | Set-Content -Encoding ASCII -LiteralPath $rc
            & $windres.Source -O coff -i $rc -o $res
            if ($LASTEXITCODE -ne 0) { throw 'FALLIDA: recursos PE.' }
            & cargo @tc rustc --locked --release -p macdock-app -- '-C' "link-arg=$res"
            Assert-ValidationDefender $started @()
            if ($LASTEXITCODE -ne 0) { throw 'FALLIDA: compilación del release de medición.' }
            $ReleaseExe = Join-Path $env:CARGO_TARGET_DIR 'release\MacDock.exe'
        }
    } finally { Pop-Location }
}

Assert-ValidationSession
$harness = Test-ValidationBinary $RustExe $started
$release = Test-ValidationBinary $ReleaseExe $started
Invoke-Arnes $harness 'MACDOCK_TEST_STABILITY_CYCLES' '60' 300000
Invoke-Arnes $harness 'MACDOCK_TEST_STABILITY_SWITCH' '1' 90000
Invoke-Arnes $harness 'MACDOCK_TEST_Q2_TICKS' '1' 30000
Write-Host 'SUPERADA en arnés de escritorio solo si los tres arneses anteriores terminan con salida 0 (60 ciclos por modal, cesión/cierre y ticks de reloj/hover).'

if ($OriginalExe) {
    Assert-ValidationSession
    $dock = Join-Path $run 'puerta-dock'
    & (Join-Path $PSScriptRoot 'visual-diff.ps1') -OriginalExe $OriginalExe -OriginalSha256 $OriginalSha256 `
        -RustExePath $harness.Path -WorkDir $dock -OutDir (Join-Path $dock 'capturas') -ScanSince $started
    $dockExit = $LASTEXITCODE
    Assert-ValidationDefender $started @($OriginalExe, $harness.Path)
    if ($dockExit -ne 0) { throw "FALLIDA: puerta visual del Dock ($dockExit)." }
    Write-Host 'SUPERADA: puerta visual del Dock.'
} else {
    Write-Host 'NO VERIFICADA (Dock): no se indicó un juez original autorizado.'
}

$profiles = @([pscustomobject]@{Label = 'BASE'; Config = ''})
if ($ConfigCompleto) {
    $profiles += [pscustomobject]@{Label = 'COMPLETO'; Config = $ConfigCompleto}
} else {
    Write-Host 'NO VERIFICADA (COMPLETO): no se indicó config.ini con las funciones completas.'
}
for ($i = 0; $i -lt $ConfigIncrementos.Count; $i++) {
    $profiles += [pscustomobject]@{Label = "incremento-$($i+1)"; Config = $ConfigIncrementos[$i]}
}
$results = @()
foreach ($profile in $profiles) {
    $results += Measure-Profile $release $profile.Label $profile.Config
    $results | ConvertTo-Json -Depth 5 | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $run 'memoria.json')
}
$results | Format-Table Perfil, PrivateMiB, CPUMaquinaPct, CPUUnNucleoPct, Segundos -AutoSize
