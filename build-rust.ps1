# Compila MacDock (Rust) y deja el paquete en dist\ y Releases\ con SHA-256 verificado.
# Uso:  .\build-rust.ps1
# Toolchain: usa MSVC si existe link.exe; si no, el GNU instalado
# (+stable-x86_64-pc-windows-gnu), igual que el resto de este puerto.
# El destino de compilación va a %TEMP%\opencode\macdock-rust-target
# (CARGO_TARGET_DIR) para no dejar target/ en el proyecto.
# Si hay windres, incrusta MacDock.manifest y dock.ico como recursos;
# si no, copia ambos junto al exe y avisa. No genera instalador: la
# instalación/desinstalación Rust está pendiente (solo en seco).

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$rust = Join-Path $root "rust"
$dist = Join-Path $root "dist"
$releases = Join-Path $root "Releases"
$srcDir = Join-Path $root "src"

if (-not $env:CARGO_TARGET_DIR) {
    $env:CARGO_TARGET_DIR = Join-Path $env:TEMP "opencode\macdock-rust-target"
}
New-Item -ItemType Directory -Force $env:CARGO_TARGET_DIR, $dist, $releases | Out-Null

$toolchainArgs = @()
if (-not (Get-Command link.exe -ErrorAction SilentlyContinue)) {
    $toolchainArgs = @("+stable-x86_64-pc-windows-gnu")
    Write-Host "Sin link.exe (MSVC): compilando con el toolchain GNU." -ForegroundColor Yellow
}

# Recursos Windows (manifiesto + icono) con windres si está disponible.
$windres = Get-Command x86_64-w64-mingw32-windres -ErrorAction SilentlyContinue
if (-not $windres) { $windres = Get-Command windres -ErrorAction SilentlyContinue }
$resObj = $null
if ($windres) {
    $resDir = Join-Path $env:CARGO_TARGET_DIR "resources"
    New-Item -ItemType Directory -Force $resDir | Out-Null
    $rc = Join-Path $resDir "macdock.rc"
    $manifest = (Join-Path $srcDir "MacDock.manifest") -replace '\\', '/'
    $icon = (Join-Path $srcDir "dock.ico") -replace '\\', '/'
    Set-Content -Encoding ASCII -LiteralPath $rc -Value @(
        "1 RT_MANIFEST `"$manifest`"",
        "1 ICON `"$icon`""
    )
    $resObj = Join-Path $resDir "macdock.res.o"
    & $windres.Source -O coff -i $rc -o $resObj
    if ($LASTEXITCODE -ne 0) { throw "windres fallo." }
    Write-Host "Recursos incrustados: manifiesto PerMonitorV2 + dock.ico."
} else {
    Write-Warning "windres no encontrado: el exe no llevara manifiesto/icono incrustados (se copian junto al exe)."
}

Push-Location $rust
try {
    if ($resObj) {
        # link-arg solo para el binario final (cargo rustc), no para el resto.
        & cargo @toolchainArgs rustc --release -p macdock-app -- "-C" "link-arg=$resObj"
    } else {
        & cargo @toolchainArgs build --release -p macdock-app
    }
    if ($LASTEXITCODE -ne 0) { throw "cargo build/rustc --release fallo." }
} finally { Pop-Location }

$exe = Join-Path $env:CARGO_TARGET_DIR "release\MacDock.exe"
if (-not (Test-Path $exe)) { throw "No se encontro el exe compilado: $exe" }
$hashExe = (Get-FileHash -Algorithm SHA256 -LiteralPath $exe).Hash

# dist\
Copy-Item -LiteralPath $exe (Join-Path $dist "MacDock.exe") -Force
Copy-Item -LiteralPath (Join-Path $srcDir "MacDock.manifest") $dist -Force
Copy-Item -LiteralPath (Join-Path $srcDir "dock.ico") $dist -Force
Copy-Item -LiteralPath (Join-Path $srcDir "fonts\OFL.txt") (Join-Path $dist "Inter-licencia-OFL.txt") -Force
$leeme = Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $srcDir "LEEME.txt")
$leeme += "`r`n`r`nNota (puerto a Rust, en curso): este paquete es el ejecutable Rust y " +
    "todavia no incluye instalador/desinstalador reales; ver docs/RUST-INVENTARIO.md.`r`n"
Set-Content -Encoding UTF8 -LiteralPath (Join-Path $dist "LEEME.txt") -Value $leeme.TrimEnd()

# Verificación SHA-256 archivo a archivo
$hashDist = (Get-FileHash -Algorithm SHA256 -LiteralPath (Join-Path $dist "MacDock.exe")).Hash
if ($hashExe -ne $hashDist) { throw "SHA-256 de dist\MacDock.exe no coincide con el compilado." }
Write-Host "SHA-256 MacDock.exe = $hashExe"

# Releases\MacDock-Portable.zip (con el hash anunciado en su LEEME, como build.ps1)
$stage = Join-Path $env:CARGO_TARGET_DIR "portable-stage"
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage | Out-Null
Copy-Item -LiteralPath $exe (Join-Path $stage "MacDock.exe") -Force
Copy-Item -LiteralPath (Join-Path $srcDir "MacDock.manifest") $stage -Force
Copy-Item -LiteralPath (Join-Path $srcDir "dock.ico") $stage -Force
Copy-Item -LiteralPath (Join-Path $srcDir "fonts\OFL.txt") (Join-Path $stage "Inter-licencia-OFL.txt") -Force
$portableReadme = (Get-Content -Raw -Encoding UTF8 -LiteralPath (Join-Path $srcDir "LEEME-portable.txt")).
    Replace('{EXE_SHA256}', $hashExe)
Set-Content -Encoding UTF8 -LiteralPath (Join-Path $stage "LEEME.txt") -Value $portableReadme.TrimEnd()
$portableZip = Join-Path $releases "MacDock-Portable.zip"
Remove-Item $portableZip -ErrorAction SilentlyContinue
$package = "MacDock.exe", "LEEME.txt", "Inter-licencia-OFL.txt", "MacDock.manifest", "dock.ico" |
    ForEach-Object { Join-Path $stage $_ }
Compress-Archive -LiteralPath $package -DestinationPath $portableZip
$hashZip = (Get-FileHash -Algorithm SHA256 -LiteralPath $portableZip).Hash
Write-Host "Listo: $dist\MacDock.exe"
Write-Host "Listo: $portableZip (SHA-256 $hashZip)"
