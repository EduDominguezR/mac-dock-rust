$ErrorActionPreference = 'Stop'
. (Join-Path $PSScriptRoot 'rust-validation-guards.ps1')

$script:fakeDetections = @()
function Get-MpThreatDetection { $script:fakeDetections }
function Get-MpThreat { @([pscustomobject]@{ ThreatID = 1; ThreatName = 'Prueba' }) }

if ($script:KnownDefenderDetectionIds.Count -ne 17 -or
    @($script:KnownDefenderDetectionIds | Sort-Object -Unique).Count -ne 17) {
    throw 'La linea base debe tener 17 DetectionID distintos.'
}

$unknown = [pscustomobject]@{
    DetectionID = '{FFFFFFFF-FFFF-FFFF-FFFF-FFFFFFFFFFFF}'
    InitialDetectionTime = [datetimeoffset]'2026-12-21T23:17:23-08:00'
    ThreatID = 1
    ProcessName = 'proceso-de-prueba.exe'
    Resources = @('file:_C:\prueba\MacDock.exe')
}
$unknown.InitialDetectionTime = [datetime]'2026-12-21T23:17:23'
$script:fakeDetections = @(foreach ($id in $script:KnownDefenderDetectionIds) {
    [pscustomobject]@{ DetectionID = $id }
})
$path = 'C:\prueba\MacDock.exe'
Assert-ValidationDefender ([datetime]::MinValue) @($path)
$script:fakeDetections += $unknown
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
