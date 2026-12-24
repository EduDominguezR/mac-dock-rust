param(
    [Parameter(Mandatory)][string]$Candidato,
    [Parameter(Mandatory)][ValidatePattern('^[0-9a-fA-F]{64}$')][string]$SHA256,
    [Parameter(Mandatory)][string]$Datos,
    [ValidateRange(0, 1800)][int]$Segundos = 0,
    [ValidateRange(0, 1000)][int]$Ciclos = 0
)

$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
$started = Get-Date
. (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')
Assert-ValidationDefender $started @()
Assert-ValidationSession
Assert-ValidationNoMacDock
Assert-ValidationDataArguments @('--datos', $Datos)
if (Get-ChildItem -LiteralPath $Datos -Force | Select-Object -First 1) {
    throw 'La carpeta de humo debe estar vacía.'
}
$binary = Test-ValidationBinary $Candidato $started $SHA256
$config = @(
    'HideTaskbar=0', 'ReserveSpace=0', 'AppNap=0', 'AutoRefresh=0', 'DesktopMenu=0',
    'MenuBar=0', 'Isla=0', 'BatteryHub=0', 'HotCorners=0', 'LanzadorEsquina=0',
    'VolumeHud=0', 'LanzadorTeclaWin=0', 'QuickLookExplorer=0', 'Spotlight=0',
    'LanzadorAtajo=0', 'MusicaVentana=0', 'MusicaLetrasEnLinea=0'
)
[IO.File]::WriteAllLines((Join-Path $Datos 'config.ini'), [string[]]$config)
$report = Join-Path $Datos 'humo.csv'
$previous = [MacDockValidationInput]::GetForegroundWindow()
$proc = Start-ValidationMacDock $binary @('--datos', $Datos) $started
$clock = [Diagnostics.Stopwatch]::StartNew()

function Wait-OwnedWindow([string]$Class, [bool]$Visible) {
    $wait = [Diagnostics.Stopwatch]::StartNew()
    do {
        Assert-ValidationDefender $started @($binary.Path)
        Assert-ValidationSession $Datos
        if ($proc.HasExited) { throw "El candidato terminó con código $($proc.ExitCode)." }
        $window = [MacDockValidationInput]::OwnedWindow($proc.Id, $Class)
        if (($window -ne [IntPtr]::Zero) -eq $Visible) { return $window }
        Start-Sleep -Milliseconds 250
    } while ($wait.Elapsed.TotalSeconds -lt 8)
    throw "Plazo agotado: ventana propia '$Class', visible=$Visible."
}

function Write-Sample([string]$Case, [int]$Round = 0) {
    $proc.Refresh()
    [pscustomobject]@{
        Caso = $Case
        Segundos = [math]::Round($clock.Elapsed.TotalSeconds, 2)
        PrivateBytes = $proc.PrivateMemorySize64
        Handles = $proc.HandleCount
        GDI = [MacDockValidationInput]::GetGuiResources($proc.Handle, 0)
        USER = [MacDockValidationInput]::GetGuiResources($proc.Handle, 1)
        Hilos = $proc.Threads.Count
    } | Export-Csv -LiteralPath $report -NoTypeInformation -Append -Encoding UTF8
    if ($Round -in 1,10,50,200,240,245,250,255,260,300) {
        $types = [MacDockValidationInput]::HandleTypes($proc.Handle)
        [pscustomobject]@{ Caso = $Case; Ronda = $Round; Tipos = $types } |
            ConvertTo-Json -Compress -Depth 4 |
            Add-Content -LiteralPath (Join-Path $Datos 'tipos-objetos.jsonl') -Encoding UTF8
    }
}

$panels = @(
    @{ Message = 'MacDockOpenSettings'; Class = 'MacDockSettings' },
    @{ Message = 'MacDockOpenLauncher'; Class = 'MacDockLauncher' },
    @{ Message = 'MacDockOpenSpotlight'; Class = 'MacDockSpotlight' }
)
try {
    $dock = Wait-OwnedWindow '' $true
    Write-Sample 'Inicio'
    Start-Sleep -Seconds 5
    [void](Wait-OwnedWindow '' $true)
    Write-Sample 'Reposo inicial'
    $interaction = [Diagnostics.Stopwatch]::StartNew()
    $completed = 0
    do {
        $sequence = if ($Segundos -or $Ciclos) { $panels | Sort-Object { Get-Random } } else { $panels }
        foreach ($panel in $sequence) {
            Assert-ValidationSession $Datos
            Assert-ValidationDefender $started @($binary.Path)
            if ([MacDockValidationInput]::Owner($dock) -ne $proc.Id) {
                throw 'El Dock de prueba perdió su ventana.'
            }
            $message = [MacDockValidationInput]::RegisterWindowMessageW($panel.Message)
            if (!$message -or ![MacDockValidationInput]::PostMessageW($dock, $message, [IntPtr]::Zero, [IntPtr]::Zero)) {
                throw "No se pudo pedir $($panel.Class)."
            }
            $window = Wait-OwnedWindow $panel.Class $true
            if (![MacDockValidationInput]::Responds($dock)) {
                throw "El Dock no respondió con $($panel.Class) abierto."
            }
            if (![MacDockValidationInput]::PostMessageW($window, 0x10, [IntPtr]::Zero, [IntPtr]::Zero)) {
                throw "No se pudo cerrar $($panel.Class)."
            }
            [void](Wait-OwnedWindow $panel.Class $false)
            Write-Sample $panel.Class ($completed + 1)
            if ($Segundos -and (!$Ciclos -or $completed -ge $Ciclos)) { Start-Sleep -Seconds 5 }
        }
        $completed++
    } while ($completed -lt $Ciclos -or $interaction.Elapsed.TotalSeconds -lt $Segundos)
} finally {
    Assert-ValidationDefender $started @($binary.Path)
    if (!$proc.HasExited) {
        $dock = [MacDockValidationInput]::OwnedWindow($proc.Id, '')
        if ($dock -eq [IntPtr]::Zero -or
            ![MacDockValidationInput]::PostMessageW($dock, 0x10, [IntPtr]::Zero, [IntPtr]::Zero) -or
            !$proc.WaitForExit(10000)) { throw 'No se confirmó el cierre normal del candidato.' }
    }
    if ($previous -ne [IntPtr]::Zero -and [MacDockValidationInput]::Owner($previous)) {
        [void][MacDockValidationInput]::SetForegroundWindow($previous)
    }
    Assert-ValidationDefender $started @($binary.Path)
}
if ($proc.ExitCode -ne 0) { throw "Cierre del candidato: $($proc.ExitCode)." }
if ($Ciclos -ge 260) {
    $samples = Import-Csv -LiteralPath $report
    $slopes = foreach ($group in $samples | Group-Object Caso | Where-Object Count -ge 260) {
        $tail = @($group.Group | Select-Object -Skip 200 -First 60)
        $row = [ordered]@{ Caso = $group.Name; Calentamiento = 200; Muestras = 60 }
        foreach ($field in 'Handles', 'GDI', 'USER', 'PrivateBytes') {
            $covariance = 0.0
            for ($i = 0; $i -lt 60; $i++) {
                $covariance += ($i - 29.5) * [double]$tail[$i].$field
            }
            # Suma de (i - 29,5)^2 para los 60 índices consecutivos.
            $row[$field] = [math]::Round($covariance / 17995, 4)
        }
        [pscustomobject]$row
    }
    $slopes | Export-Csv -LiteralPath (Join-Path $Datos 'pendientes.csv') -NoTypeInformation -Encoding UTF8
}
Write-Host "Candidato: $($binary.Hash); humo: $report; salida: 0."
