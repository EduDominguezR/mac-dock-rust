param(
    [string]$Exe,
    [ValidatePattern('^[A-Fa-f0-9]{64}$')][string]$SHA256,
    [ValidateRange(1,10)][int]$Repeticiones = 1,
    [string]$VentanaPropia
)
$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')
$root = Join-Path $env:TEMP 'opencode\v33'
if ($VentanaPropia) {
    Assert-ValidationDataArguments @('--datos',$VentanaPropia)
    if (!(Get-Item -LiteralPath $VentanaPropia).FullName.StartsWith("$root\",[StringComparison]::OrdinalIgnoreCase)) {
        throw 'Carpeta de prueba incorrecta'
    }
    Add-Type -AssemblyName System.Windows.Forms,System.Drawing
    Add-Type -Path (Join-Path $PSScriptRoot 'MedirAnimacionesRust.cs') -ReferencedAssemblies System.Windows.Forms,System.Drawing
    [void][MedirAnimacionesRust]::SetThreadDpiAwarenessContext([IntPtr](-4))
    Assert-ValidationSession
    [MedirAnimacionesRust]::RunFixture($VentanaPropia)
    return
}
if (!$Exe -or !$SHA256) { throw 'Se requiere la ruta del ejecutable y su SHA-256' }
$start = Get-Date
Assert-ValidationDefender $start @()
Assert-ValidationSession
Assert-ValidationNoMacDock
$binary = Test-ValidationBinary $Exe $start $SHA256
$run = (New-Item -ItemType Directory (Join-Path $root ('frames-' + (Get-Date -Format yyyyMMdd-HHmmssfff)))).FullName
$data = (New-Item -ItemType Directory "$run\datos").FullName
Add-Type -AssemblyName System.Windows.Forms,System.Drawing
Add-Type -Path (Join-Path $PSScriptRoot 'MedirAnimacionesRust.cs') -ReferencedAssemblies System.Windows.Forms,System.Drawing
$launcher = Join-Path $PSHOME powershell.exe
$launcherHash = (Get-FileHash -LiteralPath $launcher).Hash
$scanner = Get-ChildItem "$env:ProgramData\Microsoft\Windows Defender\Platform" -Directory |
    Sort-Object LastWriteTime -Descending | ForEach-Object { Join-Path $_.FullName 'MpCmdRun.exe' } |
    Where-Object { Test-Path -LiteralPath $_ -PathType Leaf } | Select-Object -First 1
if (!$scanner) { throw 'No se encontró el escáner de Defender' }
& $scanner -Scan -ScanType 3 -File $launcher | Out-Host
$scanExit = $LASTEXITCODE
Assert-ValidationDefender $start @($binary.Path)
if ($scanExit -ne 0 -or (Get-FileHash -LiteralPath $launcher).Hash -ne $launcherHash) {
    throw 'No se verificó la ruta del ejecutable de la ventana propia'
}
$pins = (New-Item -ItemType Directory "$data\Apps").FullName
$icon = "$run\icono-propio.ico"
[MedirAnimacionesRust]::WriteIcon($icon)
$shell = New-Object -ComObject WScript.Shell
$link = $shell.CreateShortcut("$pins\Fixture v33.lnk")
$link.TargetPath = $launcher
$link.Arguments = "-NoProfile -STA -WindowStyle Hidden -ExecutionPolicy Bypass -File `"$PSCommandPath`" -VentanaPropia `"$run`""
$link.IconLocation = "$icon,0"
$link.Save()
@('AnimVentanas=1','AnimAbrirScale=1','AnimMinGenie=1','AnimGenieVel=1','AnimCerrarScale=1',
    'HideTaskbar=0','ReserveSpace=0','AppNap=0','AutoRefresh=0','AutoHide=0','DesktopMenu=0','MenuBar=0',
    'Isla=0','BatteryHub=0','HotCorners=0','LanzadorEsquina=0','VolumeHud=0','LanzadorTeclaWin=0',
    'QuickLookExplorer=0','Spotlight=0','LanzadorAtajo=0','MusicaVentana=0','MusicaLetrasEnLinea=0',
    'ModoJuego=0','Diagnostico=1','Vidrio.dock=1,50,50,0') |
    Set-Content -LiteralPath "$data\config.ini" -Encoding ASCII
$dpi = [MedirAnimacionesRust]::SetThreadDpiAwarenessContext([IntPtr](-4))
if ($dpi -eq [IntPtr]::Zero) { throw 'DPI por monitor no disponible' }
$proc = $null
try {
    if (![MedirAnimacionesRust]::KeepAwake(2147483651)) { throw 'No se pudo solicitar escritorio activo' }
    $proc = Start-ValidationMacDock $binary @('--datos',$data) $start
    $clock = [Diagnostics.Stopwatch]::StartNew()
    do {
        Assert-ValidationDefender $start @($binary.Path)
        Assert-ValidationSession $data
        if ($proc.HasExited) { throw "El Dock terminó: $($proc.ExitCode)" }
        $dock = [MacDockValidationInput]::OwnedWindow($proc.Id,'')
        if ($dock -eq [IntPtr]::Zero) { Start-Sleep -Milliseconds 100 }
    } until ($dock -ne [IntPtr]::Zero -or $clock.Elapsed.TotalSeconds -ge 15)
    if ($dock -eq [IntPtr]::Zero) { throw 'Dock propio no disponible' }
    $check = [Action]{
        Assert-ValidationSession $data
        if ($proc.HasExited) { throw "El Dock terminó: $($proc.ExitCode)" }
    }
    for ($i = 1; $i -le $Repeticiones; $i++) {
        Assert-ValidationDefender $start @($binary.Path)
        if ((Get-FileHash -LiteralPath $launcher).Hash -ne $launcherHash) { throw 'Cambió el ejecutable de la ventana propia' }
        [MedirAnimacionesRust]::Run($proc.Id, $dock, $run, $i, $check)
    }
} finally {
    try {
        Assert-ValidationDefender $start @($binary.Path)
        Assert-ValidationSession $data
        if ($proc -and !$proc.HasExited) {
            $dock = [MacDockValidationInput]::OwnedWindow($proc.Id,'')
            if ($dock -eq [IntPtr]::Zero -or
                ![MacDockValidationInput]::PostMessageW($dock,0x10,[IntPtr]::Zero,[IntPtr]::Zero) -or
                !$proc.WaitForExit(10000)) { throw 'El Dock de prueba no confirmó el cierre' }
        }
    } finally {
        [void][MedirAnimacionesRust]::KeepAwake(2147483648)
        [void][MedirAnimacionesRust]::SetThreadDpiAwarenessContext($dpi)
    }
}
Assert-ValidationDefender $start @($binary.Path)
Assert-ValidationNoMacDock
if ($proc.ExitCode) { throw "Salida del Dock: $($proc.ExitCode)" }
Import-Csv -LiteralPath "$run\resumen.csv" | Format-Table
$run
