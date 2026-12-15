# Trabajo en reposo de un proceso MacDock durante -Segundos: ciclos de
# CPU (delta kernel+usuario de GetProcessTimes, unidades de 100 ns) y,
# si el equipo tiene contadores PDH, cambios de contexto/s de \Process.
# En esta máquina el conjunto \Process no existe (CounterApiError), así
# que la medida válida es el tiempo de CPU acumulado en la ventana: un
# proceso bloqueado sin despertares acumula ~0; cada despertar suma ms.
# (TotalProcessorTime de .NET no refrescó en este equipo; por eso P/Invoke.)
# Uso: powershell -File tools\contextos.ps1 [-Segundos 60] [-Proceso MacDock]
param(
    [int]$Segundos = 60,
    [string]$Proceso = 'MacDock'
)
$ErrorActionPreference = 'Continue'
$proc = Get-Process -Name $Proceso -ErrorAction SilentlyContinue | Select-Object -First 1
if (-not $proc) { Write-Output "CONTEXTOS_FAIL sin proceso $Proceso"; exit 1 }
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class MacDockProcTimes {
    [DllImport("kernel32.dll")] public static extern bool GetProcessTimes(IntPtr h, out long c, out long e, out long k, out long u);
}
'@
$h = $proc.Handle
$c = 0L; $e = 0L; $k0 = 0L; $u0 = 0L
[void][MacDockProcTimes]::GetProcessTimes($h, [ref]$c, [ref]$e, [ref]$k0, [ref]$u0)
$t0 = Get-Date
$ctxTxt = "no-disponible(sin conjunto \Process)"
try {
    $set = Get-Counter '\Process(*)\Context Switches/sec' -MaxSamples 1 -SampleInterval 1 -ErrorAction Stop
    $names = $set.CounterSamples | Where-Object { $_.InstanceName -like "$($Proceso.ToLower())*" } |
        Select-Object -ExpandProperty InstanceName -Unique
    if ($names) {
        $paths = @($names | ForEach-Object { "\Process($_)\Context Switches/sec" })
        $cs = Get-Counter $paths -SampleInterval 1 -MaxSamples $Segundos -ErrorAction Stop
        $vals = @($cs.CounterSamples.CookedValue)
        $ctxTxt = ("media={0:N2}/s max={1:N2}/s" -f ($vals | Measure-Object -Average).Average,
            ($vals | Measure-Object -Maximum).Maximum)
    }
} catch {
    # Sin PDH: se mide solo el tiempo de CPU (abajo).
}
$restan = $Segundos - ((Get-Date) - $t0).TotalSeconds
if ($restan -gt 0) { Start-Sleep -Seconds $restan }
$k = 0L; $u = 0L
[void][MacDockProcTimes]::GetProcessTimes($h, [ref]$c, [ref]$e, [ref]$k, [ref]$u)
$cpuMs = (($k - $k0) + ($u - $u0)) / 10000.0
Write-Output ("CONTEXTOS pid={0} segundos={1} contextos/s={2} cpu_delta_ms={3:N2} cpu_pct={4:N4}" -f `
    $proc.Id, $Segundos, $ctxTxt, $cpuMs, (100.0 * $cpuMs / ($Segundos * 1000.0)))
