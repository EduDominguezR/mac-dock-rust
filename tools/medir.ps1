param(
    [string]$Proceso = 'MacDock',
    [int]$Muestras = 3,
    [double]$IntervaloSeg = 5,
    [int]$Cada = 1,
    [int]$PidAislado = 0,
    [switch]$GPU,
    [switch]$PrimerPlano,
    [scriptblock]$ComprobarMuestra
)
$ErrorActionPreference = 'Stop'
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class MedirGui {
    [DllImport("user32.dll")] public static extern int GetGuiResources(IntPtr process, int kind);
    [DllImport("psapi.dll", SetLastError=true)] public static extern bool GetProcessMemoryInfo(IntPtr handle, out PROCESS_MEMORY_COUNTERS_EX counters, uint size);
    [StructLayout(LayoutKind.Sequential)]
    public struct PROCESS_MEMORY_COUNTERS_EX {
        public uint Cb;
        public uint PageFaultCount;
        public UIntPtr PeakWorkingSetSize;
        public UIntPtr WorkingSetSize;
        public UIntPtr QuotaPeakPagedPoolUsage;
        public UIntPtr QuotaPagedPoolUsage;
        public UIntPtr QuotaPeakNonPagedPoolUsage;
        public UIntPtr QuotaNonPagedPoolUsage;
        public UIntPtr PagefileUsage;
        public UIntPtr PeakPagefileUsage;
        public UIntPtr PrivateWorkingSetSize;
    }
    public static ulong PrivateWorkingSet(IntPtr handle) {
        PROCESS_MEMORY_COUNTERS_EX c;
        if (!GetProcessMemoryInfo(handle, out c, (uint)Marshal.SizeOf(typeof(PROCESS_MEMORY_COUNTERS_EX)))) return 0;
        return c.PrivateWorkingSetSize.ToUInt64();
    }
}
'@
$procs = @(Get-Process -Name $Proceso -ErrorAction Stop)
if ($Proceso -like '*MacDock*' -or @($procs | Where-Object ProcessName -Like '*MacDock*').Count) {
    if (!$PidAislado -or $procs.Count -ne 1 -or $procs[0].Id -ne $PidAislado) {
        throw 'Para medir MacDock se requiere el PID de una única instancia aislada.'
    }
    . (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')
    $observed = Get-CimInstance Win32_Process -Filter "ProcessId = $PidAislado"
    if ($observed.CommandLine -notmatch '^\s*(?:"[^"]+"|\S+)\s+--datos\s+"([^"]+)"(?:\s|$)') {
        throw 'La instancia no se inició con --datos aislado.'
    }
    Assert-ValidationDataArguments @('--datos', $Matches[1])
}
if ($PrimerPlano -and (!$PidAislado -or !('MacDockValidationInput' -as [type]))) {
    throw 'El control de primer plano requiere un PID aislado de MacDock.'
}
$cores = [Environment]::ProcessorCount
$filas = New-Object System.Collections.ArrayList
$prevCpu = 0.0
foreach ($p in $procs) { $prevCpu += $p.TotalProcessorTime.TotalSeconds }
$prevAt = Get-Date
for ($i = 1; $i -le $Muestras; $i++) {
    Start-Sleep -Milliseconds ([int]($IntervaloSeg * 1000))
    $procs = @(Get-Process -Name $Proceso -ErrorAction Stop)
    if ($PidAislado -and ($procs.Count -ne 1 -or $procs[0].Id -ne $PidAislado)) {
        throw 'Cambió la instancia aislada durante la medición.'
    }
    if ($PrimerPlano -and [MacDockValidationInput]::Owner([MacDockValidationInput]::GetForegroundWindow()) -ne $PidAislado) {
        throw 'NO VERIFICADA: el PID aislado perdió el primer plano durante el muestreo.'
    }
    if ($ComprobarMuestra) { & $ComprobarMuestra }
    $now = Get-Date
    $cpuNow = 0.0; $priv = 0L; $ws = 0L; $pws = 0L; $handles = 0; $gdi = 0; $usr = 0; $hilos = 0
    foreach ($p in $procs) {
        $p.Refresh()
        $cpuNow += $p.TotalProcessorTime.TotalSeconds
        $priv += $p.PrivateMemorySize64
        $ws += $p.WorkingSet64
        $pws += [long][MedirGui]::PrivateWorkingSet($p.Handle)
        $handles += $p.HandleCount
        $gdi += [MedirGui]::GetGuiResources($p.Handle, 0)
        $usr += [MedirGui]::GetGuiResources($p.Handle, 1)
        $hilos += $p.Threads.Count
    }
    $wall = ($now - $prevAt).TotalSeconds
    $cpu = if ($wall -gt 0) { ($cpuNow - $prevCpu) / $wall * 100 / $cores } else { 0 }
    $prevCpu = $cpuNow; $prevAt = $now
    $fila = [pscustomobject]@{
        N = $i
        Procesos = $procs.Count
        PrivateMiB = [math]::Round($priv / 1MB, 2)
        WorkingSetMiB = [math]::Round($ws / 1MB, 2)
        PrivateWorkingSetMiB = [math]::Round($pws / 1MB, 2)
        Handles = $handles
        GDI = $gdi
        USER = $usr
        Hilos = $hilos
        CPU = [math]::Round($cpu, 3)
    }
    if ($GPU) {
        $gpuMiB = $null
        try {
            $usage = @(foreach ($p in $procs) {
                $prefix = "pid_$($p.Id)_"
                Get-CimInstance -ClassName Win32_PerfFormattedData_GPUPerformanceCounters_GPUProcessMemory `
                    -Filter "Name LIKE '$prefix%'" -ErrorAction Stop |
                    Where-Object { $_.Name.StartsWith($prefix, [StringComparison]::OrdinalIgnoreCase) }
            })
            if ($usage.Count) {
                $gpuMiB = [math]::Round((($usage | Measure-Object -Property TotalCommitted -Sum).Sum) / 1MB, 2)
            }
        } catch {
            $gpuMiB = $null
        }
        $fila | Add-Member -NotePropertyName GPUMiB -NotePropertyValue $gpuMiB
    }
    [void]$filas.Add($fila)
    if ($Cada -le 1 -or ($i % $Cada) -eq 0 -or $i -eq $Muestras) {
        $sample = "{0}: procesos={1} Private={2} MiB WS={3} MiB WSpriv={4} MiB handles={5} GDI/USER={6}/{7} hilos={8} CPU={9}%" -f `
            $fila.N, $fila.Procesos, $fila.PrivateMiB, $fila.WorkingSetMiB, $fila.PrivateWorkingSetMiB, $fila.Handles, $fila.GDI, $fila.USER, $fila.Hilos, $fila.CPU
        if ($GPU) {
            $sample += if ($null -eq $fila.GPUMiB) { ' GPU=sin muestra' } else { " GPU=$($fila.GPUMiB) MiB" }
        }
        Write-Output $sample
    }
}
function Rango($nombre, $valores) {
    $s = @($valores | Sort-Object)
    $n = $s.Count
    $mediana = if ($n % 2 -eq 1) { $s[[int](($n - 1) / 2)] } else { [math]::Round(($s[$n / 2 - 1] + $s[$n / 2]) / 2, 2) }
    "{0}: mediana={1} rango={2}-{3}" -f $nombre, $mediana, $s[0], $s[$n - 1]
}
Write-Output ("Mediana de {0} muestras cada {1} s (agregado de todos los procesos {2}):" -f $Muestras, $IntervaloSeg, $Proceso)
Rango 'Private MiB' $filas.PrivateMiB
Rango 'WorkingSet MiB' $filas.WorkingSetMiB
Rango 'WorkingSet privado MiB' $filas.PrivateWorkingSetMiB
Rango 'handles' $filas.Handles
Rango 'GDI' $filas.GDI
Rango 'USER' $filas.USER
Rango 'hilos' $filas.Hilos
Rango 'CPU %' $filas.CPU
if ($GPU) {
    $gpuSamples = @($filas.GPUMiB | Where-Object { $null -ne $_ })
    "GPU comprometida: muestras disponibles=$($gpuSamples.Count)/$Muestras"
    if ($gpuSamples.Count) { Rango 'GPU MiB' $gpuSamples }
}
