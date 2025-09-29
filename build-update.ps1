# Script para construir y generar archivos de actualización
# Ejecutar este script después de hacer cambios en el código

Write-Host "Construyendo aplicación Tauri..." -ForegroundColor Green

# Limpiar builds anteriores
if (Test-Path "src-tauri/target/release") {
    Remove-Item -Recurse -Force "src-tauri/target/release"
}

# Construir la aplicación
Set-Location "src-tauri"
cargo build --release
Set-Location ".."

Write-Host "Aplicación construida exitosamente!" -ForegroundColor Green

# Crear directorio para archivos de actualización
if (-not (Test-Path "tauri")) {
    New-Item -ItemType Directory -Name "tauri"
}

# Copiar archivos necesarios para la actualización
$version = "1.0.0"  # Cambiar esta versión cuando se haga una nueva actualización
$updateDir = "tauri/v.$version"

if (Test-Path $updateDir) {
    Remove-Item -Recurse -Force $updateDir
}
New-Item -ItemType Directory -Name $updateDir

# Copiar el ejecutable
Copy-Item "src-tauri/target/release/tauri-app.exe" "$updateDir/"

# Firmar el ejecutable si existe la clave privada
if (Test-Path ".tauri-keys/private.key") {
    Write-Host "🔐 Firmando ejecutable..." -ForegroundColor Yellow
    try {
        Set-Location "src-tauri"
        $signature = tauri signer sign -k "../.tauri-keys/private.key" -t "../$updateDir/tauri-app.exe"
        $signature | Out-File -FilePath "../$updateDir/signature.txt" -Encoding UTF8
        Write-Host "✅ Ejecutable firmado exitosamente" -ForegroundColor Green
        Set-Location ".."
    } catch {
        Write-Host "⚠️  No se pudo firmar el ejecutable: $($_.Exception.Message)" -ForegroundColor Yellow
        Set-Location ".."
    }
} else {
    Write-Host "⚠️  Clave privada no encontrada. Ejecuta: .\generate-signature.ps1" -ForegroundColor Yellow
}

# Generar archivo de información de actualización
$updateInfo = @{
    version = $version
    date = Get-Date -Format "yyyy-MM-dd HH:mm:ss"
    files = @(
        @{
            name = "tauri-app.exe"
            size = (Get-Item "src-tauri/target/release/tauri-app.exe").Length
            hash = (Get-FileHash "src-tauri/target/release/tauri-app.exe" -Algorithm SHA256).Hash
        }
    )
} | ConvertTo-Json -Depth 3

$updateInfo | Out-File -FilePath "$updateDir/update-info.json" -Encoding UTF8

Write-Host "Archivos de actualización generados en: $updateDir" -ForegroundColor Green
Write-Host "Versión: $version" -ForegroundColor Yellow
Write-Host "Recuerda subir estos archivos a tu servidor de actualizaciones!" -ForegroundColor Cyan
Write-Host "`nEstructura de archivos a subir:" -ForegroundColor Magenta
Write-Host "  https://www.clinicahispanarubymed.com/tauri/v.$version/" -ForegroundColor White
Write-Host "  ├── tauri-app.exe" -ForegroundColor White
Write-Host "  └── update-info.json" -ForegroundColor White
Write-Host "`nServidor de actualizaciones:" -ForegroundColor Magenta
Write-Host "  https://www.clinicahispanarubymed.com/tauri/v.1.0.0" -ForegroundColor White
