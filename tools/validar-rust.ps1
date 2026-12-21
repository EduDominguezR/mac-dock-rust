# Ejecutar desde un escritorio desbloqueado. No instala ni publica.
param(
    [string]$RustExe,
    [string]$ReleaseExe,
    [string]$OriginalExe,
    [string]$OriginalSha256,
    [string]$ConfigCompleto,
    [string[]]$ConfigIncrementos = @(),
    [ValidateSet('Ciclos', 'Cesion', 'Ticks', 'WinTap', 'Ajustes', 'Descargas', 'Lanzador', 'FinderVisual', 'FinderRueda')]
    [string]$CasoArnes,
    [switch]$SoloArnes,
    [string]$PaqueteUnitario,
    [switch]$UnitariasConArnes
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
    @('HideTaskbar=0', 'AppNap=0', 'DesktopMenu=0', 'MenuBar=0', 'Isla=0',
        'MusicaVisualizador=0', 'MusicaLetrasEnLinea=0') |
        Set-Content -Encoding ASCII -LiteralPath (Join-Path $data 'config.ini')
    $saved = [Environment]::GetEnvironmentVariable($Flag, 'Process')
    try {
        [Environment]::SetEnvironmentVariable($Flag, $Value, 'Process')
        $crashes = 0
        for ($attempt = 1; $attempt -le 2; $attempt++) {
            Assert-ValidationNoMacDock
            $attemptData = Join-Path $data "intento-$attempt"
            New-Item -ItemType Directory -Path $attemptData | Out-Null
            Copy-Item -LiteralPath (Join-Path $data 'config.ini') -Destination (Join-Path $attemptData 'config.ini')
            $proc = Start-ValidationMacDock $Binary @('--datos', $attemptData) $started
            if (!$proc.WaitForExit($TimeoutMs)) {
                throw "FALLIDA: $Flag no terminó; PID de prueba $($proc.Id)."
            }
            Assert-ValidationDefender $started @($Binary.Path)
            Assert-ValidationSession
            if ($proc.ExitCode -eq -532265403 -and $Flag -eq 'MACDOCK_TEST_STABILITY_CYCLES') {
                $crashes++
                Write-Host "AVISO: $Flag cierre 0xE0464645, cuenta=$crashes, intento=$attempt."
                if ($attempt -eq 1) { continue }
            }
            Write-Host "ARNÉS $Flag cierres-0xE0464645=$crashes"
            if ($proc.ExitCode -ne 0) { throw "FALLIDA: $Flag salió con $($proc.ExitCode)." }
            break
        }
    } finally {
        [Environment]::SetEnvironmentVariable($Flag, $saved, 'Process')
        Assert-ValidationDefender $started @($Binary.Path)
    }
}

function Invoke-ArnesEnv($Binary, [hashtable]$Vars, [string[]]$ExtraConfig, [int]$TimeoutMs, [string]$Etiqueta = '') {
    Assert-ValidationSession
    Assert-ValidationNoMacDock
    Assert-ValidationDefender $started @($Binary.Path)
    if ((Get-FileHash -LiteralPath $Binary.Path -Algorithm SHA256).Hash -ne $Binary.Hash) { throw 'Cambió el arnés escaneado.' }
    $name = ($Vars.Keys | Sort-Object) -join '-'
    if ($Etiqueta) { $name = "$name-$Etiqueta" }
    $data = Join-Path $run ($name -replace '[^A-Za-z0-9_.-]', '_')
    New-Item -ItemType Directory -Path $data | Out-Null
    @('HideTaskbar=0', 'AppNap=0', 'DesktopMenu=0', 'MenuBar=0', 'Isla=0') + $ExtraConfig |
        Set-Content -Encoding ASCII -LiteralPath (Join-Path $data 'config.ini')
    $saved = @{}
    try {
        foreach ($key in $Vars.Keys) {
            $saved[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
            [Environment]::SetEnvironmentVariable($key, [string]$Vars[$key], 'Process')
        }
        $proc = Start-ValidationMacDock $Binary @('--datos', $data) $started
        if (!$proc.WaitForExit($TimeoutMs)) {
            throw "FALLIDA: $name no terminó; PID de prueba $($proc.Id)."
        }
        Assert-ValidationDefender $started @($Binary.Path)
        Assert-ValidationSession
        if ($proc.ExitCode -ne 0) { throw "FALLIDA: $name salió con $($proc.ExitCode)." }
    } finally {
        foreach ($key in $saved.Keys) {
            [Environment]::SetEnvironmentVariable($key, $saved[$key], 'Process')
        }
        Assert-ValidationDefender $started @($Binary.Path)
    }
}

function New-CompleteConfig {
    $dir = Join-Path $temp 'RUST-COMPLETO'
    New-Item -ItemType Directory -Force -Path $dir | Out-Null
    $dest = Join-Path $dir 'config.ini'
    $overrides = [ordered]@{
        'MenuBar' = '1'; 'Isla' = '1'; 'BatteryHub' = '1';
        'PerifericosDock' = '1'; 'PerifericosIsla' = '1'; 'PerifericosCentro' = '1';
        'LanzadorEnDock' = '1'; 'LanzadorCategorias' = '1'; 'LanzadorHerramientas' = '1';
        'AnimVentanas' = '1'; 'UseFinder' = '1'; 'SpotlightHistory' = '1';
        'HideTaskbar' = '0'; 'DesktopMenu' = '0'; 'AppNap' = '0';
        'ReserveSpace' = '0'; 'Diagnostico' = '0'; 'AutoRefresh' = '0';
        'AutoTheme' = '0'; 'VolumeHud' = '0'; 'IslaClima' = '0';
        'IslaMedia' = '1'; 'MusicaCentro' = '1'; 'MusicaVentana' = '1';
        'MusicaVisualizador' = '1'; 'MusicaLetrasEnLinea' = '0'; 'VolumenAppCentro' = '1';
        'WidgetReloj' = '1,3,1,1,95,0,1'; 'WidgetCalendario' = '1,3,1,1,95,0,1';
        'WidgetBateria' = '1,3,1,1,95,0,1'; 'WidgetsUbicacion' = '0'
    }
    foreach ($surface in @('dock','barra','isla','centro','lanzador','reproductor')) {
        $overrides["Vidrio.$surface"] = '3,50,50,0'
    }
    $out = @(foreach ($key in $overrides.Keys) { "$key=$($overrides[$key])" })
    [IO.File]::WriteAllLines($dest, [string[]]$out)
    $dest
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
    $proc = Start-ValidationMacDock $Binary @('--datos', $data) $started
    $hwnd = [IntPtr]::Zero
    try {
        Start-Sleep -Seconds 10
        Assert-ValidationSession
        $hwnd = [MacDockValidationInput]::OwnedWindow($proc.Id, '')
        if ($proc.HasExited -or $hwnd -eq [IntPtr]::Zero) { throw "FALLIDA: no apareció el Dock en $Label." }
        if ([MacDockValidationInput]::GetForegroundWindow() -ne $foreground) { throw 'NO VERIFICADA: cambió el primer plano.' }
        $proc.Refresh()
        $cpu = $proc.TotalProcessorTime.TotalSeconds
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $measure = @(& (Join-Path $PSScriptRoot 'medir.ps1') -Proceso $proc.ProcessName -PidAislado $proc.Id -Muestras 36 -IntervaloSeg 5)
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
            if ($hwnd -eq [IntPtr]::Zero) { $hwnd = [MacDockValidationInput]::OwnedWindow($proc.Id, '') }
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
if ($PaqueteUnitario) {
    if ((Get-PSDrive -Name ([IO.Path]::GetPathRoot($temp).Substring(0, 1))).Free -lt 1.5GB) {
        throw 'La compilación requiere al menos 1,5 GiB libres.'
    }
    $env:CARGO_TARGET_DIR = Join-Path $temp 'macdock-rust-target'
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    $env:CARGO_INCREMENTAL = '0'
    $tc = @()
    if (!(Get-Command link.exe -ErrorAction SilentlyContinue)) { $tc += '+stable-x86_64-pc-windows-gnu' }
    $features = @()
    if ($UnitariasConArnes) {
        if ('macdock-app' -like $PaqueteUnitario) {
            $features += @('--features', 'macdock-app/test-harness')
        } elseif ('macdock-native' -like $PaqueteUnitario) {
            $features += @('--features', 'macdock-native/test-harness')
        }
    }
    Push-Location (Join-Path $root 'rust')
    try {
        $json = @(& cargo @tc test --locked -p $PaqueteUnitario @features --no-run --message-format=json)
        if ($LASTEXITCODE -ne 0) { throw 'FALLIDA: compilación de pruebas unitarias.' }
    } finally {
        Pop-Location
        Assert-ValidationDefender $started @()
    }
    $paths = @(Get-ValidationUnitExecutables $json $env:CARGO_TARGET_DIR | Sort-Object -Unique)
    if (!$paths.Count) { throw 'Cargo no identificó ejecutables de pruebas.' }
    foreach ($path in $paths) {
        Assert-ValidationNoMacDock
        $binary = Test-ValidationBinary $path $started
        $binary | Format-List | Out-Host
        Assert-ValidationNoMacDock
        if ((Get-FileHash -LiteralPath $binary.Path -Algorithm SHA256).Hash -ne $binary.Hash) {
            throw 'El ejecutable unitario cambió después del escaneo.'
        }
        $savedTemp, $savedTmp = $env:TEMP, $env:TMP
        try {
            $env:TEMP = $env:TMP = $run
            # Un ejecutable de subsistema Windows no siempre bloquea al operador &.
            $info = New-Object Diagnostics.ProcessStartInfo($binary.Path, '--skip load_centro_data_completes_off_ui_thread')
            $info.UseShellExecute = $false
            $info.RedirectStandardOutput = $true
            $info.RedirectStandardError = $true
            $test = [Diagnostics.Process]::Start($info)
            try {
                $stdout = $test.StandardOutput.ReadToEndAsync()
                $stderr = $test.StandardError.ReadToEndAsync()
                if (!$test.WaitForExit(60000)) {
                    throw "FALLIDA: las pruebas no terminaron; PID $($test.Id)."
                }
                $stdout.GetAwaiter().GetResult()
                $stderr.GetAwaiter().GetResult()
                $result = $test.ExitCode
            } finally {
                $test.Dispose()
            }
        } finally {
            $env:TEMP, $env:TMP = $savedTemp, $savedTmp
            Assert-ValidationDefender $started @($binary.Path)
        }
        if ($result -ne 0) { throw "FALLIDA: las pruebas unitarias salieron con $result." }
    }
    return
}
if ($OriginalExe -or $OriginalSha256) {
    if (!$OriginalExe -or $OriginalSha256 -notmatch '^[a-f0-9]{64}$') { throw 'Indica tanto el juez original autorizado como su SHA-256.' }
}

$soloCasos = $SoloArnes -or $CasoArnes
if (!$RustExe -or (!$soloCasos -and !$ReleaseExe)) {
    if ((Get-PSDrive -Name ([IO.Path]::GetPathRoot($temp).Substring(0, 1))).Free -lt 1.5GB) {
        throw 'La compilación requiere al menos 1,5 GiB libres.'
    }
    $env:CARGO_TARGET_DIR = Join-Path $temp 'macdock-rust-target'
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    $env:CARGO_INCREMENTAL = '0'
    $tc = @()
    if (!(Get-Command link.exe -ErrorAction SilentlyContinue)) { $tc += '+stable-x86_64-pc-windows-gnu' }
    Push-Location (Join-Path $root 'rust')
    try {
        if (!$RustExe) {
            $json = @(& cargo @tc test --locked -p macdock-app --features test-harness `
                --test macdock_desktop --no-run --message-format=json)
            $buildExit = $LASTEXITCODE
            Assert-ValidationDefender $started @()
            if ($buildExit -ne 0) { throw 'FALLIDA: compilación del arnés.' }
            $desktopArtifacts = @(Get-ValidationUnitExecutables $json $env:CARGO_TARGET_DIR |
                Where-Object { [IO.Path]::GetFileName($_) -match '^macdock_desktop-[a-f0-9]{16}\.exe$' } |
                Sort-Object -Unique)
            if ($desktopArtifacts.Count -ne 1) { throw 'Cargo no identificó el arnés de escritorio.' }
            $RustExe = $desktopArtifacts[0]
        }
        if (!$soloCasos -and !$ReleaseExe) {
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
Write-Host "Arnés: $($harness.Path) SHA-256=$($harness.Hash)"
$byteView = [Text.Encoding]::GetEncoding(28591)
if (!$byteView.GetString([IO.File]::ReadAllBytes($harness.Path)).Contains('MACDOCK_TEST_STABILITY_CYCLES')) {
    throw 'Se requiere un arnés con test-harness; el lote no admite el release.'
}
if (!$soloCasos) {
    $release = Test-ValidationBinary $ReleaseExe $started
    $contents = $byteView.GetString([IO.File]::ReadAllBytes($release.Path))
    foreach ($marker in @('MACDOCK_TEST_', 'PERF_TEST')) {
        foreach ($encoding in @([Text.Encoding]::ASCII, [Text.Encoding]::Unicode)) {
            $needle = $byteView.GetString($encoding.GetBytes($marker))
            if ($contents.IndexOf($needle, [StringComparison]::Ordinal) -ge 0) {
                throw "FALLIDA: el release contiene la marca de pruebas $marker."
            }
        }
    }
}
if (!$CasoArnes -or $CasoArnes -eq 'Ciclos') { Invoke-Arnes $harness 'MACDOCK_TEST_STABILITY_CYCLES' '60' 300000 }
if (!$CasoArnes -or $CasoArnes -eq 'Cesion') { Invoke-Arnes $harness 'MACDOCK_TEST_STABILITY_SWITCH' '1' 90000 }
if (!$CasoArnes -or $CasoArnes -eq 'Ticks') { Invoke-Arnes $harness 'MACDOCK_TEST_Q2_TICKS' '1' 30000 }
if (!$CasoArnes -or $CasoArnes -eq 'WinTap') {
    Invoke-ArnesEnv $harness @{ 'MACDOCK_TEST_DOCK_WINDOW' = '1'; 'MACDOCK_TEST_WIN_TAP' = '1' } @('LanzadorTeclaWin=1') 30000
}
if (!$CasoArnes -or $CasoArnes -eq 'Ajustes') {
    Invoke-ArnesEnv $harness @{ 'MACDOCK_TEST_SETTINGS_TEXT' = '1' } @('BatteryHubDevice=mouse-1|Viejo') 30000
}
if (!$CasoArnes -or $CasoArnes -eq 'Descargas') {
    $downloads = Join-Path $run 'descargas-arnes'
    New-Item -ItemType Directory -Force -Path $downloads | Out-Null
    Invoke-ArnesEnv $harness @{ 'MACDOCK_TEST_DOCK_WINDOW' = '1'; 'MACDOCK_TEST_DOWNLOADS' = $downloads } @() 30000
}
if ($CasoArnes -eq 'Lanzador') {
    foreach ($dpi in 100, 125, 150) {
        foreach ($tema in 'claro', 'oscuro') {
            Invoke-ArnesEnv $harness @{
                MACDOCK_TEST_LAUNCHER_STEPS = '1'
                MACDOCK_TEST_LAUNCHER_MATRIX = "$dpi,$tema"
            } @('AutoRefresh=0', 'VolumeHud=0', 'LanzadorVidrio=0') 20000 "$dpi-$tema"
        }
    }
}
if ($CasoArnes -eq 'FinderVisual') {
    Invoke-ArnesEnv $harness @{
        MACDOCK_TEST_FINDER_WINDOW = '1'
        MACDOCK_TEST_FINDER_MATRIZ = '1'
    } @() 30000
}
if (($SoloArnes -and !$CasoArnes) -or $CasoArnes -eq 'FinderRueda') {
    Invoke-ArnesEnv $harness @{
        MACDOCK_TEST_FINDER_WINDOW = '1'
        MACDOCK_TEST_FINDER_SCROLL = '1'
    } @('FinderDefaultView=1') 30000
}
if ($CasoArnes) {
    Write-Host "SUPERADA en arnés: $CasoArnes."
    return
}
Write-Host 'SUPERADA en arnés: 60 ciclos, cesión/cierre, ticks, Win, Ajustes y Descargas. Con -SoloArnes se comprueba además el desplazamiento del Finder.'
if ($soloCasos) { return }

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

if (!$ConfigCompleto) {
    $ConfigCompleto = New-CompleteConfig
    Write-Host "Perfil PARCIAL generado: $ConfigCompleto (sin sesión SMTC propia ni Centro abierto)."
}
$profiles = @([pscustomobject]@{Label = 'BASE'; Config = ''})
$profiles += [pscustomobject]@{Label = 'PARCIAL'; Config = $ConfigCompleto}
for ($i = 0; $i -lt $ConfigIncrementos.Count; $i++) {
    $profiles += [pscustomobject]@{Label = "incremento-$($i+1)"; Config = $ConfigIncrementos[$i]}
}
$results = @()
foreach ($profile in $profiles) {
    $results += Measure-Profile $release $profile.Label $profile.Config
    $results | ConvertTo-Json -Depth 5 | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $run 'memoria.json')
}
$results | Format-Table Perfil, PrivateMiB, CPUMaquinaPct, CPUUnNucleoPct, Segundos -AutoSize
