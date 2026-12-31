param([Parameter(Mandatory)][string]$Ejecutable)

$ErrorActionPreference = 'Stop'
$path = (Get-Item -LiteralPath $Ejecutable).FullName
$version = [Diagnostics.FileVersionInfo]::GetVersionInfo($path)
$expected = @{
    ProductName = 'EDRIONYX'
    FileDescription = 'EDRIONYX ' + [char]0x2014 + ' A modern desktop experience for Windows.'
    OriginalFilename = 'Edrionyx.exe'
    InternalName = 'Edrionyx.exe'
    FileVersion = '3.7.0.0'
    ProductVersion = '3.7.0.0'
}
foreach ($field in $expected.Keys) {
    if ($version.$field -cne $expected[$field]) {
        throw "VERSIONINFO $field inesperado: '$($version.$field)'"
    }
}
if (![string]::IsNullOrEmpty($version.CompanyName)) {
    throw 'VERSIONINFO CompanyName debe quedar vacio.'
}
foreach ($field in 'CompanyName','Comments','FileDescription','FileVersion','InternalName',
    'LegalCopyright','LegalTrademarks','OriginalFilename','PrivateBuild','ProductName',
    'ProductVersion','SpecialBuild') {
    if ($version.$field -match 'mac\s*dock') {
        throw "VERSIONINFO conserva la marca anterior en $field."
    }
}
'VERSIONINFO: textos, version y ausencia de marca anterior aprobados.'
