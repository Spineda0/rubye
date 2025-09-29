# Script para crear archivos de actualización
Write-Host "Creando archivos de actualizacion..." -ForegroundColor Green

# Crear directorio para archivos de actualización
if (-not (Test-Path "tauri")) {
    New-Item -ItemType Directory -Name "tauri"
}

# Copiar archivos necesarios para la actualización
$version = "1.0.0"
$updateDir = "tauri/v.$version"

if (Test-Path $updateDir) {
    Remove-Item -Recurse -Force $updateDir
}
New-Item -ItemType Directory -Name $updateDir

# Copiar el ejecutable desde el build
$exePath = "src-tauri/target/release/tauri-app.exe"
if (Test-Path $exePath) {
    Copy-Item $exePath "$updateDir/tauri-app.exe"
    Write-Host "Ejecutable copiado" -ForegroundColor Green
} else {
    Write-Host "Ejecutable no encontrado en: $exePath" -ForegroundColor Red
    Write-Host "Ejecuta primero: .\build-with-keys.ps1" -ForegroundColor Yellow
}

# Firmar el ejecutable si existe la clave privada
if (Test-Path ".tauri-keys/private.key") {
    Write-Host "Firmando ejecutable..." -ForegroundColor Yellow
    try {
        Set-Location "src-tauri"
        $signature = tauri signer sign -k "../.tauri-keys/private.key" -t "../$updateDir/tauri-app.exe"
        $signature | Out-File -FilePath "../$updateDir/signature.txt" -Encoding UTF8
        Write-Host "Ejecutable firmado exitosamente" -ForegroundColor Green
        Set-Location ".."
    } catch {
        Write-Host "No se pudo firmar el ejecutable: $($_.Exception.Message)" -ForegroundColor Yellow
        Set-Location ".."
    }
} else {
    Write-Host "Clave privada no encontrada" -ForegroundColor Yellow
}

# Generar archivo de información de actualización
$updateInfo = @{
    version = $version
    date = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    files = @(
        @{
            name = "tauri-app.exe"
            size = if (Test-Path "$updateDir/tauri-app.exe") { (Get-Item "$updateDir/tauri-app.exe").Length } else { 0 }
            hash = if (Test-Path "$updateDir/tauri-app.exe") { (Get-FileHash "$updateDir/tauri-app.exe" -Algorithm SHA256).Hash } else { "" }
        }
    )
} | ConvertTo-Json -Depth 3

$updateInfo | Out-File -FilePath "$updateDir/update-info.json" -Encoding UTF8

Write-Host "Archivos de actualizacion generados en: $updateDir" -ForegroundColor Green
Write-Host "Version: $version" -ForegroundColor Yellow

Write-Host "`nArchivos a subir al servidor:" -ForegroundColor Magenta
Write-Host "  tauri/v.$version/" -ForegroundColor White
Write-Host "  ├── tauri-app.exe" -ForegroundColor White
Write-Host "  ├── signature.txt" -ForegroundColor White
Write-Host "  └── update-info.json" -ForegroundColor White

Write-Host "`nUbicacion en el servidor:" -ForegroundColor Cyan
Write-Host "  https://www.clinicahispanarubymed.com/tauri/v.$version/" -ForegroundColor White
