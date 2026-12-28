# Ejecutar desde un escritorio desbloqueado. No instala ni publica.
param(
    [string]$Candidato,
    [string]$Datos,
    [ValidateSet('Ciclos', 'Cesion', 'Ticks', 'WinTap', 'Ajustes', 'AjustesIsla', 'Descargas', 'Lanzador', 'LanzadorTiempos', 'FinderVisual', 'FinderRueda', 'FinderOperaciones', 'Isla', 'IslaCiclos', 'AnimVentanas', 'AnimFueraPantalla', 'VistaPreviaDock', 'ReordenarDock', 'LupaDpi', 'CristalPaneles', 'CentroEsquinas', 'ReversionPaneles', 'AuditarLecturas', 'MedirBase', 'MedirCompleto', 'MedirSelector', 'ModulosCaptura', 'TaskbarCreated', 'ModoJuego', 'CiclosJuego', 'UtilidadesDock', 'BandejaReal')]
    [string]$CasoArnes,
    [switch]$SoloArnes,
    [string[]]$PaqueteUnitario,
    [switch]$UnitariasConArnes,
    [ValidatePattern('^[0-9a-fA-F]{64}$')][string]$SHA256,
    [switch]$RastrearModulos,
    [ValidateRange(1, 3)][int]$PasadasLupa = 3,
    [switch]$ActivarCandidato,
    [switch]$CandidatoAnterior,
    [switch]$LupaJuego,
    [switch]$Reentrada,
    [ValidateSet('BASE', 'COMPLETO', 'JUEGO')][string[]]$PerfilCandidato = @('BASE', 'COMPLETO'),
    [ValidateSet(60, 260, 320)][int]$CiclosPorVentana = 60,
    [string]$ReanudarCiclos,
    [ValidateSet(100, 125, 150)][int[]]$EscalaLanzador = @(100, 125, 150),
    [ValidateSet('claro', 'oscuro')][string[]]$TemaLanzador = @('claro', 'oscuro'),
    [ValidateRange(1, 30)][int]$ParejasLanzador = 30,
    [ValidateSet(100, 125, 150, 200)][int[]]$EscalaLupa = @(100, 125, 150, 200),
    [ValidateSet(1, 2, 3)][int[]]$PerfilLupa = @(1, 2, 3),
    [ValidateSet(0, 1, 2)][int[]]$CalidadLupa = @(0, 1, 2),
    [switch]$RequerirExacta
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$started = Get-Date
$root = Split-Path -Parent $PSScriptRoot
$temp = Join-Path $env:TEMP 'opencode'
$target = Join-Path $temp 'macdock-rust-target'
if ($env:CARGO_TARGET_DIR) {
    $target = [IO.Path]::GetFullPath($env:CARGO_TARGET_DIR)
    if (!$target.StartsWith($temp.TrimEnd('\') + '\', [StringComparison]::OrdinalIgnoreCase)) {
        throw 'CARGO_TARGET_DIR debe estar bajo %TEMP%\opencode.'
    }
}
$run = Join-Path $temp ('validar-rust-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
. (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')
$incidentCutoff = ([datetimeoffset]::Parse('2026-12-20T22:09:14-08:00')).LocalDateTime
Assert-ValidationDefender $incidentCutoff @()

function Wait-ScannedTest($Process, $Binary, [int]$TimeoutMs, [switch]$Interactive) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        $remaining = [math]::Max(0, $TimeoutMs - $clock.ElapsedMilliseconds)
        $done = $Process.WaitForExit([int][math]::Min(5000, $remaining))
        Assert-ValidationDefender $started @($Binary.Path)
        if ($Interactive) { Assert-ValidationSession $run }
    } until ($done -or $clock.ElapsedMilliseconds -ge $TimeoutMs)
    $done
}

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
            Assert-ValidationDefender $started @($Binary.Path)
            Copy-Item -LiteralPath (Join-Path $data 'config.ini') -Destination (Join-Path $attemptData 'config.ini')
            Assert-ValidationDefender $started @($Binary.Path)
            $proc = Start-ValidationMacDock $Binary @('--datos', $attemptData) $started
            if (!(Wait-ScannedTest $proc $Binary $TimeoutMs -Interactive)) {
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

function Invoke-ArnesEnv($Binary, [hashtable]$Vars, [string[]]$ExtraConfig, [int]$TimeoutMs, [string]$Etiqueta = '', [switch]$ReusarDatos, [string]$Reanudar) {
    Assert-ValidationSession
    Assert-ValidationNoMacDock
    Assert-ValidationDefender $started @($Binary.Path)
    if ((Get-FileHash -LiteralPath $Binary.Path -Algorithm SHA256).Hash -ne $Binary.Hash) { throw 'Cambió el arnés escaneado.' }
    $name = ($Vars.Keys | Sort-Object) -join '-'
    if ($Etiqueta) { $name = "$name-$Etiqueta" }
    $data = Join-Path $run ($name -replace '[^A-Za-z0-9_.-]', '_')
    if ($Reanudar) {
        $data = $Reanudar
        Assert-ValidationDataArguments @('--datos', $data)
        if ((Get-Content -LiteralPath (Join-Path $data 'arnes-ciclos.sha256') -Raw).Trim() -ne $Binary.Hash) {
            throw 'La reanudación requiere el mismo arnés que inició los ciclos.'
        }
    } else {
        New-Item -ItemType Directory -Path $data -Force:$ReusarDatos | Out-Null
        @('HideTaskbar=0', 'AppNap=0', 'DesktopMenu=0', 'MenuBar=0', 'Isla=0') + $ExtraConfig |
            Set-Content -Encoding ASCII -LiteralPath (Join-Path $data 'config.ini')
        if ($Vars.MACDOCK_TEST_STABILITY_CYCLES -eq '320') {
            Set-Content -Encoding ASCII -LiteralPath (Join-Path $data 'arnes-ciclos.sha256') -Value $Binary.Hash
        }
    }
    $saved = @{}
    try {
        foreach ($key in $Vars.Keys) {
            $saved[$key] = [Environment]::GetEnvironmentVariable($key, 'Process')
            [Environment]::SetEnvironmentVariable($key, [string]$Vars[$key], 'Process')
        }
        $proc = Start-ValidationMacDock $Binary @('--datos', $data) $started -GuardarError
        if (!(Wait-ScannedTest $proc $Binary $TimeoutMs -Interactive)) {
            throw "FALLIDA: $name no terminó; PID de prueba $($proc.Id)."
        }
        Assert-ValidationDefender $started @($Binary.Path)
        Assert-ValidationSession $run
        if ($proc.ExitCode -ne 0) { throw "FALLIDA: $name salió con $($proc.ExitCode)." }
    } finally {
        foreach ($key in $saved.Keys) {
            [Environment]::SetEnvironmentVariable($key, $saved[$key], 'Process')
        }
        Assert-ValidationDefender $started @($Binary.Path)
    }
}

function New-CompleteConfig {
    $dest = Join-Path $run 'completo.ini'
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

function Wait-StableForeground($Process, $Binary, [int]$TimeoutSec, [scriptblock]$CheckMedia) {
    $clock = [Diagnostics.Stopwatch]::StartNew()
    $bound = [IntPtr]::Zero
    $stableSince = 0.0
    $requested = $false
    while ($clock.Elapsed.TotalSeconds -lt $TimeoutSec) {
        Assert-ValidationDefender $started @($Binary.Path)
        Assert-ValidationSession
        & $CheckMedia
        if ($Process.HasExited) { throw 'NO VERIFICADA: MacDock se cerró durante la preparación.' }
        $dock = [MacDockValidationInput]::OwnedWindow($Process.Id, '')
        if (!$requested -and $dock -ne [IntPtr]::Zero) {
            $requested = [MacDockValidationInput]::TryFocusOwned($dock, $Process.Id)
        }
        $foreground = [MacDockValidationInput]::GetForegroundWindow()
        if ($dock -ne [IntPtr]::Zero -and $foreground -eq $dock) {
            if ($foreground -ne $bound) {
                $bound = $foreground
                $stableSince = $clock.Elapsed.TotalSeconds
            }
            if ($clock.Elapsed.TotalSeconds - $stableSince -ge 10) { return $bound }
        } else {
            $bound = [IntPtr]::Zero
        }
        Start-Sleep -Seconds 1
    }
    throw "NO VERIFICADA (sin foco en la ventana aislada): $(Get-Date -Format o). No conservó el primer plano durante 10 s en el plazo de $TimeoutSec s."
}

function Measure-Profile($Binary, [string]$Label, [string]$ConfigPath, [scriptblock]$CheckMedia) {
    Assert-ValidationSession
    Assert-ValidationNoMacDock
    Assert-ValidationDefender $started @($Binary.Path)
    if ((Get-FileHash -LiteralPath $Binary.Path -Algorithm SHA256).Hash -ne $Binary.Hash) { throw 'Cambió el candidato escaneado.' }
    $data = Join-Path $run ('memoria-' + $Label)
    New-Item -ItemType Directory -Path $data | Out-Null
    $config = if ($ConfigPath) { @(Get-Content -LiteralPath $ConfigPath) } else {
        @('MenuBar=0', 'Isla=0', 'BatteryHub=0', 'IslaMedia=0', 'MusicaVentana=0',
          'MusicaCentro=0', 'PerifericosDock=0', 'PerifericosIsla=0', 'PerifericosCentro=0',
          'AnimVentanas=0', 'WidgetReloj=0', 'WidgetCalendario=0', 'WidgetBateria=0')
    }
    $config = @($config | Where-Object { $_ -notmatch '^\s*(HideTaskbar|DesktopMenu|AppNap|ReserveSpace|Diagnostico|AutoRefresh|AutoTheme|VolumeHud|IslaClima|MusicaLetrasEnLinea|LanzadorTeclaWin|QuickLookExplorer)\s*=' })
    $config += @('HideTaskbar=0', 'DesktopMenu=0', 'AppNap=0', 'ReserveSpace=0', 'Diagnostico=0',
        'AutoRefresh=0', 'AutoTheme=0', 'VolumeHud=0', 'IslaClima=0', 'MusicaLetrasEnLinea=0',
        'LanzadorTeclaWin=0', 'QuickLookExplorer=0')
    if ($Label -eq 'JUEGO') { $config += 'ModoJuego=2' }
    [IO.File]::WriteAllLines((Join-Path $data 'config.ini'), [string[]]$config)
    $mediaLog = $null
    $foreignPlayback = $false
    if ($Candidato) {
        $mediaLog = Join-Path $data 'sesiones-gsmtc.jsonl'
        $snapshot = {
            param($Moment, $Sessions)
            [pscustomobject]@{ Momento = $Moment; Hora = (Get-Date -Format o); Sesiones = @($Sessions) } |
                ConvertTo-Json -Depth 4 -Compress | Add-Content -LiteralPath $mediaLog -Encoding UTF8
        }
        $sessions = @(& $CheckMedia)
        if ($Label -eq 'COMPLETO' -and ($sessions.Estado -contains 'Playing')) {
            $wait = [Diagnostics.Stopwatch]::StartNew()
            while ($sessions.Estado -contains 'Playing' -and $wait.Elapsed.TotalSeconds -lt 600) {
                Start-Sleep -Seconds 5
                Assert-ValidationSession $data
                Assert-ValidationDefender $started @($Binary.Path)
                $sessions = @(& $CheckMedia)
            }
        }
        $foreignPlayback = $sessions.Estado -contains 'Playing'
    } else {
        & $CheckMedia
    }
    $argsMedir = @('--datos', $data)
    if ($ActivarCandidato) { $argsMedir += '--primer-plano' }
    $proc = Start-ValidationMacDock $Binary $argsMedir $started
    $hwnd = [IntPtr]::Zero
    $originalCursor = New-Object 'MacDockValidationInput+Point'
    try {
        if ($env:MACDOCK_TEST_REPOSO -in 'medicion', 'medicion-selector') {
            Write-Host "${Label}: deja el Dock del arnés en primer plano."
        } else {
            Write-Host "${Label}: deja MacDock en primer plano."
        }
        $foreground = Wait-StableForeground $proc $Binary 60 $(if ($Candidato) { {} } else { $CheckMedia })
        $hwnd = [MacDockValidationInput]::OwnedWindow($proc.Id, '')
        if ($proc.HasExited -or $hwnd -eq [IntPtr]::Zero) { throw "FALLIDA: no apareció el Dock en $Label." }
        if ([MacDockValidationInput]::Owner([MacDockValidationInput]::GetForegroundWindow()) -ne $proc.Id) {
            throw 'NO VERIFICADA: Windows no concedió el primer plano al Dock aislado; no se inició la medición.'
        }
        $dockRect = New-Object 'MacDockValidationInput+Rect'
        if (![MacDockValidationInput]::GetWindowRect($hwnd, [ref]$dockRect) -or
            ![MacDockValidationInput]::GetCursorPos([ref]$originalCursor)) {
            throw 'NO VERIFICADA: no se pudo medir la posición del puntero respecto al Dock.'
        }
        $overDock = {
            param($point)
            $point.X -ge $dockRect.Left - 100 -and $point.X -le $dockRect.Right + 100 -and
                $point.Y -ge $dockRect.Top -and $point.Y -le $dockRect.Bottom
        }
        if (& $overDock $originalCursor) {
            throw 'NO VERIFICADA: el puntero está dentro del área de la lupa.'
        }
        $proc.Refresh()
        $threadsBefore = @{}
        foreach ($thread in $proc.Threads) {
            try {
                $threadsBefore["$($thread.Id):$($thread.StartTime.Ticks)"] = $thread.TotalProcessorTime.TotalMilliseconds
            } catch [System.ComponentModel.Win32Exception] {}
        }
        if ($mediaLog) {
            $sessions = @(& $CheckMedia)
            & $snapshot 'Inicio' $sessions
            $foreignPlayback = $foreignPlayback -or ($sessions.Estado -contains 'Playing')
        }
        $cpu = $proc.TotalProcessorTime.TotalSeconds
        $clock = [Diagnostics.Stopwatch]::StartNew()
        $check = {
            Assert-ValidationDefender $started @($Binary.Path)
            Assert-ValidationSession $data
            if (!$Candidato) { & $CheckMedia }
            if ([MacDockValidationInput]::GetForegroundWindow() -ne $foreground) {
                throw "NO VERIFICADA (se perdió el foco durante el muestreo): $(Get-Date -Format o)"
            }
            $point = New-Object 'MacDockValidationInput+Point'
            if (![MacDockValidationInput]::GetCursorPos([ref]$point) -or (& $overDock $point)) {
                throw 'NO VERIFICADA: el puntero entró en el área de la lupa durante el reposo.'
            }
            if ($Label -eq 'SELECTOR' -and
                [MacDockValidationInput]::OwnedWindow($proc.Id, 'MacDockAppVolume') -eq [IntPtr]::Zero) {
                throw 'NO VERIFICADA: el selector dejó de estar visible.'
            }
        }
        $measure = @(& (Join-Path $PSScriptRoot 'medir.ps1') -Proceso $proc.ProcessName -PidAislado $proc.Id -Muestras 36 -IntervaloSeg 5 -PrimerPlano -GPU -ComprobarMuestra $check)
        $seconds = $clock.Elapsed.TotalSeconds
        $proc.Refresh()
        $cpuPct = 100 * ($proc.TotalProcessorTime.TotalSeconds - $cpu) / $seconds
        if ($mediaLog) {
            $sessions = @(& $CheckMedia)
            & $snapshot 'Fin' $sessions
            $foreignPlayback = $foreignPlayback -or ($sessions.Estado -contains 'Playing')
        }
        $threadDeltas = foreach ($thread in $proc.Threads) {
            try {
                $key = "$($thread.Id):$($thread.StartTime.Ticks)"
                if ($threadsBefore.ContainsKey($key)) {
                    [pscustomobject]@{
                        TID = $thread.Id
                        Inicio = $thread.StartTime.ToString('o')
                        Nombre = [MacDockValidationInput]::ThreadName($thread.Id)
                        CpuMs = $thread.TotalProcessorTime.TotalMilliseconds - $threadsBefore[$key]
                    }
                }
            } catch [System.ComponentModel.Win32Exception] {}
        }
        $threadDeltas | Sort-Object CpuMs -Descending |
            Export-Csv -LiteralPath (Join-Path $data 'hilos.csv') -NoTypeInformation -Encoding UTF8
        $measure | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $data 'medir.txt')
        Assert-ValidationSession
        if ([MacDockValidationInput]::Owner([MacDockValidationInput]::GetForegroundWindow()) -ne $proc.Id) {
            throw 'NO VERIFICADA: el Dock aislado perdió el primer plano.'
        }
        if ($seconds -lt 180 -or ($measure | Where-Object { $_ -match '^\d+: procesos=(?!1 )' })) {
            throw 'NO VERIFICADA: la ventana de CPU fue demasiado corta o incluyó otro proceso.'
        }
        $proc.Modules | Sort-Object ModuleName | Select-Object -ExpandProperty ModuleName |
            Set-Content -Encoding UTF8 -LiteralPath (Join-Path $data 'modulos.txt')
        [MacDockValidationInput]::CommittedRegions($proc.Handle) |
            ConvertTo-Json | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $data 'regiones-comprometidas.json')
        $samples = @($measure | Where-Object { $_ -match '^\d+: procesos=1 ' })
        if ($samples.Count -ne 36) { throw "FALLIDA: se esperaban 36 muestras y llegaron $($samples.Count)." }
        $windowMedians = @(for ($minute = 0; $minute -lt 3; $minute++) {
            $sorted = @($samples | Select-Object -Skip ($minute * 12) -First 12 | ForEach-Object {
                if ($_ -notmatch 'Private=(\d+(?:[.,]\d+)?) MiB') { throw 'Muestra de Private no reconocida.' }
                [double]::Parse($Matches[1].Replace(',', '.'), [Globalization.CultureInfo]::InvariantCulture)
            } | Sort-Object)
            ($sorted[5] + $sorted[6]) / 2
        })
        $wakes = @()
        if ($Label -eq 'COMPLETO' -and $env:MACDOCK_TEST_REPOSO -eq 'medicion') {
            $wakeFile = Join-Path $data 'despertares.csv'
            if (!(Test-Path -LiteralPath $wakeFile)) { throw 'NO VERIFICADA: faltan los despertares.' }
            $wakes = @(Import-Csv -LiteralPath $wakeFile -Header Milisegundos,Plazo,Mensajes |
                Select-Object -First 3 | ForEach-Object {
                    if ([long]$_.Milisegundos -lt 60000) { throw 'Ventana de despertares incompleta.' }
                    [Math]::Round(60000.0 * [long]$_.Plazo / [long]$_.Milisegundos, 2)
                })
            if ($wakes.Count -ne 3) { throw 'NO VERIFICADA: faltan tres ventanas de despertares.' }
            if ($wakes | Where-Object { $_ -gt 600 }) { throw "FALLIDA: más de 600 despertares por plazo/min: $wakes" }
        }
        [pscustomobject]@{
            Perfil = $Label; PrivateMiB = ($windowMedians | Sort-Object)[1]
            PrivateMedianas60s = $windowMedians; CPUUnNucleoPct = $cpuPct
            CPUMaquinaPct = $cpuPct / [Environment]::ProcessorCount; Segundos = $seconds
            SHA256 = $Binary.Hash; DespertaresPorPlazoMin = $wakes; ReproduccionAjenaActiva = $foreignPlayback
            Detalle = @($measure | Select-Object -Last 8)
        }
    } finally {
        Assert-ValidationDefender $started @($Binary.Path)
        if (!$proc.HasExited) {
            Assert-ValidationSession $data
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
if (!$PaqueteUnitario) { Assert-ValidationSession }
Assert-ValidationNoMacDock
if ($RastrearModulos -and $CasoArnes -notin 'MedirBase', 'MedirCompleto') {
    throw '-RastrearModulos requiere -CasoArnes MedirBase o MedirCompleto.'
}
if ($LupaJuego -and $CasoArnes -ne 'LupaDpi') { throw '-LupaJuego requiere -CasoArnes LupaDpi.' }
if ($Reentrada -and $CasoArnes -ne 'Ciclos') { throw '-Reentrada requiere -CasoArnes Ciclos.' }
if ($ReanudarCiclos -and ($CasoArnes -ne 'Ciclos' -or $CiclosPorVentana -ne 320 -or $Reentrada)) {
    throw '-ReanudarCiclos requiere -CasoArnes Ciclos -CiclosPorVentana 320 sin -Reentrada.'
}
if ($CandidatoAnterior -and !$Candidato) { throw '-CandidatoAnterior requiere -Candidato.' }
if ($Candidato -or $Datos) {
    if (!$Candidato -or !$Datos -or $PaqueteUnitario -or $CasoArnes -or $SoloArnes -or $UnitariasConArnes) {
        throw 'La medición requiere exclusivamente -Candidato y -Datos.'
    }
    $tempPrefix = [IO.Path]::GetFullPath($temp).TrimEnd('\') + '\'
    foreach ($path in @($Candidato, $Datos)) {
        if (![IO.Path]::IsPathRooted($path) -or
            ![IO.Path]::GetFullPath($path).StartsWith($tempPrefix, [StringComparison]::OrdinalIgnoreCase)) {
            throw 'El candidato y los datos deben estar bajo %TEMP%\opencode.'
        }
    }
    Assert-ValidationDataArguments @('--datos', $Datos)
    $expected = if ($SHA256) { $SHA256 } else { 'B940A6938FBFC5846FAE1C109DE298669783F39410F49E83E1CF47E59833AC9D' }
    if ($CandidatoAnterior) { $started = [datetime]::MaxValue }
    $candidate = Test-ValidationBinary $Candidato $started $expected
    $checkMedia = New-MediaCheck -ListSessions
    $run = Join-Path $Datos ('medicion-release-' + (Get-Date -Format 'yyyyMMdd-HHmmss-fff'))
    New-Item -ItemType Directory -Path $run | Out-Null
    Write-Host "Resultados: $run"
    $results = @()
    $complete = New-CompleteConfig
    foreach ($label in $PerfilCandidato) {
        $configPath = if ($label -eq 'COMPLETO') { $complete } else { '' }
        $results += Measure-Profile $candidate $label $configPath $checkMedia
        ConvertTo-Json -InputObject $results -Depth 5 | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $run 'memoria.json')
    }
    $results | Format-List
    return
}
if ($SHA256) { throw '-SHA256 requiere -Candidato y -Datos.' }
New-Item -ItemType Directory -Path $run | Out-Null
Write-Host "Resultados: $run"
if ($PaqueteUnitario) {
    if ((Get-PSDrive -Name ([IO.Path]::GetPathRoot($temp).Substring(0, 1))).Free -lt 1.5GB) {
        throw 'La compilación requiere al menos 1,5 GiB libres.'
    }
    $env:CARGO_TARGET_DIR = $target
    $env:CARGO_PROFILE_DEV_DEBUG = '0'
    $env:CARGO_INCREMENTAL = '0'
    $tc = @()
    if (!(Get-Command link.exe -ErrorAction SilentlyContinue)) { $tc += '+stable-x86_64-pc-windows-gnu' }
    $features = @()
    if ($UnitariasConArnes) {
        foreach ($package in $PaqueteUnitario) {
            foreach ($harnessPackage in @('macdock-app', 'macdock-native')) {
                if ($harnessPackage -like $package) {
                    $features += @('--features', "$harnessPackage/test-harness")
                }
            }
        }
    }
    $packages = @(foreach ($package in $PaqueteUnitario) { '-p'; $package })
    Push-Location (Join-Path $root 'rust')
    try {
        $json = @(& cargo @tc test --locked @packages @features --no-run --message-format=json)
        if ($LASTEXITCODE -ne 0) { throw 'FALLIDA: compilación de pruebas unitarias.' }
    } finally {
        Pop-Location
        Assert-ValidationDefender $started @()
    }
    $paths = @(Get-ValidationUnitExecutables $json $env:CARGO_TARGET_DIR | Sort-Object -Unique)
    if (!$paths.Count) { throw 'Cargo no identificó ejecutables de pruebas.' }
    Assert-ValidationNoMacDock
    $scanned = @(Test-ValidationBinaries $paths $started)
    foreach ($binary in $scanned) {
        $binary | Format-List | Out-Host
        Assert-ValidationNoMacDock
        Assert-ValidationDefender $started @($binary.Path)
        if ((Get-FileHash -LiteralPath $binary.Path -Algorithm SHA256).Hash -ne $binary.Hash) {
            throw 'El ejecutable unitario cambió después del escaneo.'
        }
        $savedTemp, $savedTmp = $env:TEMP, $env:TMP
        try {
            $env:TEMP = $env:TMP = $run
            # Un ejecutable de subsistema Windows no siempre bloquea al operador &.
            $info = New-Object Diagnostics.ProcessStartInfo($binary.Path, '--show-output')
            $info.UseShellExecute = $false
            $info.RedirectStandardOutput = $true
            $info.RedirectStandardError = $true
            $test = [Diagnostics.Process]::Start($info)
            try {
                $stdout = $test.StandardOutput.ReadToEndAsync()
                $stderr = $test.StandardError.ReadToEndAsync()
                 if (!(Wait-ScannedTest $test $binary 60000)) {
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
if (!$SoloArnes -and !$CasoArnes) { throw 'Indica -SoloArnes o -CasoArnes. Esta puerta solo admite pruebas.' }
if ((Get-PSDrive -Name ([IO.Path]::GetPathRoot($temp).Substring(0, 1))).Free -lt 1.5GB) {
    throw 'La compilación requiere al menos 1,5 GiB libres.'
}
$env:CARGO_TARGET_DIR = $target
$env:CARGO_PROFILE_DEV_DEBUG = '0'
$env:CARGO_INCREMENTAL = '0'
$tc = @()
if (!(Get-Command link.exe -ErrorAction SilentlyContinue)) { $tc += '+stable-x86_64-pc-windows-gnu' }
Push-Location (Join-Path $root 'rust')
try {
    $buildArgs = @($tc) + @('test', '--locked', '-p', 'macdock-app', '--features', 'test-harness',
        '--test', 'macdock_desktop', '--no-run', '--message-format=json')
    if ($CasoArnes -in 'LupaDpi', 'LanzadorTiempos') { $buildArgs += '--release' }
    $json = @(& cargo @buildArgs)
    $buildExit = $LASTEXITCODE
    Assert-ValidationDefender $started @()
    if ($buildExit -ne 0) { throw 'FALLIDA: compilación del arnés.' }
    $desktopArtifacts = @(Get-ValidationUnitExecutables $json $env:CARGO_TARGET_DIR |
        Where-Object { [IO.Path]::GetFileName($_) -match '^macdock_desktop-[a-f0-9]{16}\.exe$' } |
        Sort-Object -Unique)
    if ($desktopArtifacts.Count -ne 1) { throw 'Cargo no identificó el arnés de escritorio.' }
} finally { Pop-Location }

Assert-ValidationSession
$harness = Test-ValidationBinary $desktopArtifacts[0] $started
Write-Host "Arnés: $($harness.Path) SHA-256=$($harness.Hash)"
$byteView = [Text.Encoding]::GetEncoding(28591)
if (!$byteView.GetString([IO.File]::ReadAllBytes($harness.Path)).Contains('MACDOCK_TEST_STABILITY_CYCLES')) {
    throw 'Se requiere un arnés con test-harness; el lote no admite el release.'
}
if ($CasoArnes -in 'MedirBase', 'MedirCompleto', 'MedirSelector') {
    $label = $CasoArnes.Substring(5).ToUpperInvariant()
    $checkMedia = New-MediaCheck
    $configPath = if ($label -ne 'BASE') { New-CompleteConfig } else { '' }
    $saved = $env:MACDOCK_TEST_REPOSO
    $savedTrace = $env:MACDOCK_TEST_MODULE_TRACE
    try {
        $env:MACDOCK_TEST_REPOSO = if ($label -eq 'SELECTOR') { 'medicion-selector' } else { 'medicion' }
        if ($RastrearModulos) { $env:MACDOCK_TEST_MODULE_TRACE = '1' }
        $result = Measure-Profile $harness $label $configPath $checkMedia
        $result | ConvertTo-Json -Depth 5 | Set-Content -Encoding UTF8 -LiteralPath (Join-Path $run 'memoria.json')
        $result | Format-List
    } finally {
        $env:MACDOCK_TEST_REPOSO = $saved
        $env:MACDOCK_TEST_MODULE_TRACE = $savedTrace
    }
    return
}
if ($CasoArnes -in 'Isla', 'IslaCiclos') {
    $cycles = $CasoArnes -eq 'IslaCiclos'
    $mode = if ($cycles) { 'ciclos' } else { '1' }
    $timeout = if ($cycles) { 1200000 } else { 30000 }
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_ISLA_WINDOW = $mode; RUST_BACKTRACE = '1' } @(
        'IslaParpadeo=1', 'IslaReposo=0', 'IslaAnimaciones=1',
        'IslaExpandirHover=0', 'IslaClima=0', 'IslaLetras=0'
    ) $timeout
}
if ($CasoArnes -eq 'AjustesIsla') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_SETTINGS_ISLAND = '1'; RUST_BACKTRACE = '1' } @(
        'Isla=1', 'IslaClima=0', 'AutoRefresh=0', 'AutoTheme=0'
    ) 300000
}
if ($CasoArnes -eq 'UtilidadesDock') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_DOCK_UTILS = 'probe' } @(
        'MenuBar=0', 'AutoRefresh=0', 'HideTaskbar=0', 'Isla=0'
    ) 15000
}
if ($CasoArnes -eq 'ModoJuego') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_DOCK_WINDOW = '1'; MACDOCK_TEST_GAME_MODE = '1' } @(
        'ModoJuego=0', 'AutoRefresh=0', 'AutoTheme=0', 'AutoHide=0', 'HotCorners=0', 'LanzadorEsquina=0'
    ) 30000
}
if ($CasoArnes -eq 'CiclosJuego') {
    Invoke-ArnesEnv $harness @{
        MACDOCK_TEST_STABILITY_CYCLES = '60'
        MACDOCK_TEST_GAME_LOAD = '1'
    } @('ModoJuego=2', 'AutoRefresh=0', 'AutoTheme=0') 300000
}
if ($CasoArnes -eq 'VistaPreviaDock') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_DOCK_WINDOW = '1'; MACDOCK_TEST_DOCK_PREVIEW_TARGET = '1' } @('VistaPrevia=1') 30000
}
if ($CasoArnes -eq 'ReordenarDock') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_DOCK_WINDOW = '1'; MACDOCK_TEST_DOCK_REORDER = '1' } @('AutoRefresh=0') 30000
}
if ($CasoArnes -eq 'TaskbarCreated') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_DOCK_WINDOW = '1'; MACDOCK_TEST_DOCK_TASKBAR = '1' } @('AutoRefresh=0') 30000
}
if ($CasoArnes -eq 'FinderOperaciones') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_FINDER_OPERATIONS = '1' } @() 30000
}
if ($CasoArnes -eq 'ModulosCaptura') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_MODULE_TRACE = 'sonda' } @() 30000
}
if ($CasoArnes -eq 'LupaDpi') {
    $slow = @()
    $profiles = if ($LupaJuego) { @(1) } else { $PerfilLupa }
    for ($pass = 1; $pass -le $PasadasLupa; $pass++) {
        foreach ($scale in $EscalaLupa) {
            foreach ($profile in $profiles) {
                foreach ($quality in $CalidadLupa) {
                    $label = "p$pass-$scale-$profile-q$quality"
                    $config = @("Vidrio.Dock=$profile,65,50,0", "MagnifierQuality=$quality")
                    if ($LupaJuego) { $config += 'ModoJuego=2' }
                    Invoke-ArnesEnv $harness @{
                        MACDOCK_TEST_DOCK_WINDOW = '1'
                        MACDOCK_TEST_DOCK_GLASS_BENCH = $scale
                    } $config 30000 $label
                    $report = Join-Path $run "MACDOCK_TEST_DOCK_GLASS_BENCH-MACDOCK_TEST_DOCK_WINDOW-$label\hover-cristal.txt"
                    $metric = Get-Content -LiteralPath $report | Select-String '^p95_total_ms=([0-9.]+)$'
                    if (!$metric) { throw "Falta el p95 de $label." }
                    $p95 = [double]::Parse($metric.Matches[0].Groups[1].Value, [Globalization.CultureInfo]::InvariantCulture)
                    if (($quality -ne 0 -or $RequerirExacta) -and $p95 -gt 16.7) { $slow += "$label=$p95 ms" }
                }
            }
        }
    }
    if ($slow.Count) { throw "FALLIDA: p95 > 16,7 ms: $($slow -join '; ')" }
}
if ($CasoArnes -eq 'CristalPaneles') {
    foreach ($profile in 1, 2, 3) {
        Invoke-ArnesEnv $harness @{ MACDOCK_TEST_GLASS_PANELS = '1' } @(
            "Vidrio.Lanzador=$profile,65,50,0", "Vidrio.Centro=$profile,65,50,0"
        ) 25000 "$profile"
    }
}
if ($CasoArnes -eq 'AnimVentanas') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_ANIM_WINDOW = '1' } @() 30000
}
if ($CasoArnes -eq 'AnimFueraPantalla') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_ANIM_WINDOW = 'fuera' } @() 30000
}
if (!$CasoArnes -or $CasoArnes -eq 'Ciclos') {
    $timeout = if ($CiclosPorVentana -ge 260) { 1800000 } else { 300000 }
    if ($CiclosPorVentana -eq 320 -and !$Reentrada) {
        Invoke-ArnesEnv $harness @{ MACDOCK_TEST_STABILITY_CYCLES = '320' } @(
            'IslaMedia=0', 'MusicaCentro=0', 'MusicaVisualizador=0'
        ) $timeout -Reanudar $ReanudarCiclos
    } elseif ($Reentrada) {
        Invoke-ArnesEnv $harness @{
            MACDOCK_TEST_STABILITY_CYCLES = [string]$CiclosPorVentana
            MACDOCK_TEST_REENTRY_ALL = '1'
        } @('IslaMedia=0','MusicaCentro=0','MusicaVisualizador=0') $timeout
    } else {
        Invoke-Arnes $harness 'MACDOCK_TEST_STABILITY_CYCLES' $CiclosPorVentana $timeout
    }
}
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
            $vars = @{
                MACDOCK_TEST_LAUNCHER_STEPS = '1'
                MACDOCK_TEST_LAUNCHER_MATRIX = "$dpi,$tema"
            }
            $options = @('AutoRefresh=0', 'VolumeHud=0', 'LanzadorVidrio=0')
            $label = "$dpi-$tema"
            Invoke-ArnesEnv $harness $vars $options 20000 $label
            $data = Join-Path $run "MACDOCK_TEST_LAUNCHER_MATRIX-MACDOCK_TEST_LAUNCHER_STEPS-$label"
            Assert-ValidationDefender $started @($harness.Path)
            Copy-Item -LiteralPath (Join-Path $data 'launcher-tiempos.txt') -Destination (Join-Path $data 'launcher-frio.txt')
            Assert-ValidationDefender $started @($harness.Path)
            Invoke-ArnesEnv $harness $vars $options 20000 $label -ReusarDatos
        }
    }
}
if ($CasoArnes -eq 'CentroEsquinas') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_CENTER_CORNERS = '1' } @() 30000
}
if ($CasoArnes -eq 'ReversionPaneles') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_PANEL_REVERSALS = '1' } @(
        'AutoRefresh=0', 'VolumeHud=0', 'LanzadorVidrio=0', 'MusicaCentro=0',
        'MusicaVentana=0', 'MusicaVisualizador=0', 'ModoJuego=0'
    ) 60000
}
if ($CasoArnes -eq 'AuditarLecturas') {
    Invoke-ArnesEnv $harness @{ MACDOCK_TEST_READ_ONLY = '1' } @() 30000
    $report = Join-Path $run 'MACDOCK_TEST_READ_ONLY\lecturas.txt'
    $rows = ConvertFrom-StringData (Get-Content -LiteralPath $report -Raw -Encoding UTF8)
    $scheme = [regex]::Match((powercfg /getactivescheme | Out-String), '[0-9a-f-]{36}', 'IgnoreCase').Value.ToLowerInvariant()
    $brightness = @(Get-CimInstance -Namespace root/WMI -ClassName WmiMonitorBrightness -ErrorAction SilentlyContinue |
        Where-Object Active | Select-Object -ExpandProperty CurrentBrightness)
    $batteries = @(Get-CimInstance Win32_Battery -ErrorAction SilentlyContinue)
    $powerResult = if (!$scheme) { 'NO VERIFICADA' } elseif ($rows.energia -eq $scheme) { 'PASS' } else { 'FAIL' }
    $brightnessResult = if (!$brightness.Count) {
        'NO VERIFICADA (sin panel WMI activo)'
    } elseif (@($brightness | Where-Object { $rows.brillo_panel -eq "Some($_)" }).Count -gt 0) { 'PASS' } else { 'FAIL' }
    $batteryResult = if ($batteries.Count -ne 1) {
        'NO VERIFICADA (sin una batería única)'
    } elseif ($rows.bateria -match '^Some\(\((\d+),' -and
        [Math]::Abs([int]$Matches[1] - $batteries[0].EstimatedChargeRemaining) -le 1) { 'PASS' } else { 'FAIL' }
    @("Plan activo frente a powercfg: $powerResult", "Brillo frente a WMI: $brightnessResult",
      "Porcentaje frente a Win32_Battery: $batteryResult",
      'Volumen, salidas y radios: lectura del producto; comparación independiente NO VERIFICADA.') |
        Set-Content -LiteralPath (Join-Path $run 'comparacion-lecturas.txt') -Encoding UTF8
    if ('FAIL' -in @($powerResult, $brightnessResult, $batteryResult)) {
        throw 'FALLIDA: una lectura del producto difiere de Windows.'
    }
}
if ($CasoArnes -eq 'BandejaReal') {
    Invoke-ArnesEnv $harness @{
        MACDOCK_TEST_DOCK_WINDOW = '1'
        MACDOCK_TEST_TRAY_DESKTOP = '1'
    } @('MostrarIconosOcultos=1', 'AutoRefresh=0', 'VolumeHud=0', 'ModoJuego=0') 25000
}
if ($CasoArnes -eq 'LanzadorTiempos') {
    $options = @('AutoRefresh=0', 'VolumeHud=0', 'LanzadorVidrio=0', 'ModoJuego=0')
    foreach ($dpi in $EscalaLanzador) {
        foreach ($theme in $TemaLanzador) {
            $vars = @{
                MACDOCK_TEST_LAUNCHER_STEPS = 'tiempos'
                MACDOCK_TEST_LAUNCHER_MATRIX = "$dpi,$theme"
            }
            for ($i = 1; $i -le $ParejasLanzador; $i++) {
                $label = '{0}-{1}-apertura-{2:D2}' -f $dpi, $theme, $i
                Invoke-ArnesEnv $harness $vars $options 20000 $label
                $data = Join-Path $run "MACDOCK_TEST_LAUNCHER_MATRIX-MACDOCK_TEST_LAUNCHER_STEPS-$label"
                Assert-ValidationDefender $started @($harness.Path)
                Copy-Item -LiteralPath (Join-Path $data 'launcher-tiempos.txt') -Destination (Join-Path $data 'launcher-frio.txt')
                Assert-ValidationDefender $started @($harness.Path)
                Invoke-ArnesEnv $harness $vars $options 20000 $label -ReusarDatos
            }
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
