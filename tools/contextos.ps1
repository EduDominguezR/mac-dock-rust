# Trabajo en reposo de un proceso MacDock durante -Segundos: ciclos de
# CPU (QueryProcessCycleTime: contador de ciclos del proceso, sin el
# cuanto de 15,6 ms de GetProcessTimes) y, si el equipo tiene PDH,
# cambios de contexto/s de \Process como referencia.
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
public static class MacDockCycles {
    [DllImport("kernel32.dll")] public static extern bool QueryProcessCycleTime(IntPtr h, out ulong cycles);
}
'@
$h = $proc.Handle
$c0 = [uint64]0
[void][MacDockCycles]::QueryProcessCycleTime($h, [ref]$c0)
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
    # Sin PDH en esta máquina: manda el contador de ciclos (abajo).
}
$restan = $Segundos - ((Get-Date) - $t0).TotalSeconds
if ($restan -gt 0) { Start-Sleep -Seconds $restan }
$c1 = [uint64]0
[void][MacDockCycles]::QueryProcessCycleTime($h, [ref]$c1)
$delta = [double]($c1 - $c0)
Write-Output ("CONTEXTOS pid={0} segundos={1} contextos/s={2} ciclos={3:N0} ciclos/s={4:N0}" -f `
    $proc.Id, $Segundos, $ctxTxt, $delta, ($delta / $Segundos))
