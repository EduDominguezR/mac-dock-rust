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

$script:fakeDetections = @([pscustomobject]@{
    DetectionID = '{FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF}'
    InitialDetectionTime = [datetimeoffset]'2026-12-21T23:17:23-08:00'
    ThreatID = 1
    ProcessName = 'proceso-de-prueba.exe'
    Resources = @('file:_C:\prueba\MacDock.exe')
})
$stopped = $false
try {
    Assert-ValidationDefender ([datetime]::MinValue) @('C:\prueba\MacDock.exe')
} catch {
    $stopped = $_.Exception.Message -like 'DEFENDER: parada obligatoria.*'
}
if (!$stopped) { throw 'Una detección con DetectionID nuevo no detuvo la guarda.' }
Write-Host 'Guardas Defender OK: ID conocido pasa; ID nuevo se detiene.'
