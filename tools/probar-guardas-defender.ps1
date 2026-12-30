$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')

$script:fakeDetections = @()
function Get-MpThreatDetection { $script:fakeDetections }
function Get-MpThreat { @([pscustomobject]@{ ThreatID = 1; ThreatName = 'Prueba' }) }

$script:fakeDetections = @([pscustomobject]@{
    DetectionID = '{6CD31911-0361-4A03-A086-CE5C18C84DFE}'
    InitialDetectionTime = [datetimeoffset]'2026-12-21T23:17:23-08:00'
    ThreatID = 1
    ProcessName = 'proceso-de-prueba.exe'
    Resources = @('file:_C:\prueba\MacDock.exe')
})
Assert-ValidationDefender ([datetime]::MinValue) @('C:\prueba\MacDock.exe')
$script:fakeDetections[0].DetectionID = '{EA30628D-E5B5-4314-BCDD-85803F30696F}'
Assert-ValidationDefender ([datetime]::MinValue) @('C:\prueba\MacDock.exe')

$script:fakeDetections = @([pscustomobject]@{
    DetectionID = '{FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF}'
    InitialDetectionTime = [datetime]'2026-12-21T23:17:23'
    ThreatID = 1
    ProcessName = 'proceso-de-prueba.exe'
    Resources = @('file:_C:\prueba\MacDock.exe')
})
$path = 'C:\prueba\MacDock.exe'
$hash = 'A' * 64
foreach ($registered in $false, $true) {
    if ($registered) { $script:ValidationBinaryHashes[$path] = $hash }
    $message = ''
    try {
        Assert-ValidationDefender ([datetime]'2026-12-21') @($path)
    } catch {
        $message = $_.Exception.Message
    }
    if ($message -notlike 'DEFENDER: parada obligatoria.*') {
        throw 'Una detección con DetectionID nuevo no detuvo la guarda.'
    }
    if ($registered -ne ($message.Contains('DETECTADO') -and $message.Contains($hash))) {
        throw 'La guarda no distinguió una detección con SHA-256 previo.'
    }
}
Write-Host 'Guardas Defender OK: línea base, ID nuevo y huella previa.'
