# Script para hacer build con las claves configuradas
Write-Host "Construyendo aplicacion con claves de firma..." -ForegroundColor Green

# Leer la clave privada
$privateKey = Get-Content ".tauri-keys/private.key" -Raw

# Configurar variable de entorno
$env:TAURI_PRIVATE_KEY = $privateKey

Write-Host "Variable TAURI_PRIVATE_KEY configurada" -ForegroundColor Green

# Cambiar al directorio de Tauri
Set-Location "src-tauri"

# Hacer el build
Write-Host "Iniciando build..." -ForegroundColor Yellow
npm run tauri build

Set-Location ".."

Write-Host "Build completado!" -ForegroundColor Green
