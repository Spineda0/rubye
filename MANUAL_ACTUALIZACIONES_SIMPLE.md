# 📋 Manual de Actualizaciones - Rubymed Desktop (Versión Simple)

## 🎯 **Guía Paso a Paso para Generar una Nueva Versión**

---

## 📋 **PREPARACIÓN INICIAL**

### **1. Verificar Estado Actual**
- ✅ Asegúrate de que la aplicación actual esté funcionando correctamente
- ✅ Haz una copia de seguridad del proyecto
- ✅ Verifica que tengas acceso al servidor de hosting

---

## 🔧 **PASO 1: Modificar el Código**

### **1.1 Hacer los Cambios Necesarios**
- Edita los archivos que necesites modificar en:
  - `src-tauri/src/main.rs` (código Rust)
  - `src/` (código JavaScript/HTML)
  - Cualquier otro archivo de la aplicación

### **1.2 Probar los Cambios**
```powershell
npm run tauri dev
```
- Verifica que todo funcione correctamente
- Cierra la aplicación cuando estés satisfecho

---

## 📝 **PASO 2: Actualizar Versiones**

### **2.1 Actualizar Versión en Tauri**
Abre el archivo: `src-tauri/tauri.conf.json`

**Busca esta línea:**
```json
"version": "1.0.0"
```

**Cámbiala por la nueva versión:**
```json
"version": "1.0.1"
```

### **2.2 Actualizar Versión en el Servidor**
Abre el archivo: `update-server.php`

**Busca esta línea:**
```php
$currentVersion = "1.0.0";
```

**Cámbiala por la nueva versión:**
```php
$currentVersion = "1.0.1";
```

---

## 🔨 **PASO 3: Construir la Nueva Versión**

### **3.1 Configurar Variable de Entorno**
```powershell
$env:TAURI_PRIVATE_KEY = Get-Content ".tauri-keys/private.key" -Raw
```

### **3.2 Ejecutar el Build**
```powershell
cd src-tauri
npm run tauri build
cd ..
```

**Espera a que termine** (puede tomar varios minutos)

### **3.3 Verificar que se Generó Correctamente**
- Debe aparecer: `Rubymed.exe` en `src-tauri/target/release/`
- Debe aparecer: Instaladores en `src-tauri/target/release/bundle/`
- Debe aparecer: Archivos `.zip` para actualizaciones

---

## 📦 **PASO 4: Crear Archivos de Actualización**

### **4.1 Crear Carpeta de Versión**
```powershell
New-Item -ItemType Directory -Name "tauri/v.1.0.1" -Force
```

### **4.2 Copiar Ejecutable**
```powershell
Copy-Item "src-tauri/target/release/Rubymed.exe" "tauri/v.1.0.1/tauri-app.exe"
```

### **4.3 Generar Signature**
```powershell
cd src-tauri
tauri signer sign -k "../.tauri-keys/private.key" "../tauri/v.1.0.1/tauri-app.exe" > "../tauri/v.1.0.1/signature.txt"
cd ..
```

### **4.4 Crear Archivo de Información**
Crea el archivo `tauri/v.1.0.1/update-info.json`:
```json
{
  "version": "1.0.1",
  "date": "2024-09-29 15:30:00",
  "files": [
    {
      "name": "tauri-app.exe",
      "size": 10650112,
      "hash": "HASH_AQUI"
    }
  ],
  "description": "Rubymed Desktop - Clínica Hispana",
  "release_notes": "Nueva versión con mejoras",
  "download_url": "https://www.clinicahispanarubymed.com/tauri/v.1.0.1/tauri-app.exe",
  "signature_url": "https://www.clinicahispanarubymed.com/tauri/v.1.0.1/signature.txt"
}
```

### **4.5 Obtener Hash Real**
```powershell
Get-FileHash "tauri/v.1.0.1/tauri-app.exe" -Algorithm SHA256 | Select-Object -ExpandProperty Hash
```
**Copia el hash** y pégalo en el archivo `update-info.json` donde dice `HASH_AQUI`

---

## 🌐 **PASO 5: Subir al Servidor**

### **5.1 Acceder al Panel de Control**
1. Inicia sesión en tu panel de control del hosting
2. Navega al **Administrador de Archivos**

### **5.2 Crear Nueva Carpeta de Versión**
1. Ve a: `public_html/tauri/`
2. **Crea nueva carpeta:** `v1.0.1` (o tu nueva versión)
3. **Abre** la nueva carpeta

### **5.3 Subir Archivos**
Sube estos **3 archivos** a la carpeta `v1.0.1/`:
- `tauri-app.exe`
- `signature.txt`
- `update-info.json`

### **5.4 Subir Servidor de Actualizaciones**
1. **Copia** el archivo `update-server.php` actualizado
2. **Súbelo** a la carpeta `v1.0.1/`

---

## 🧪 **PASO 6: Probar la Actualización**

### **6.1 Verificar URLs**
Prueba que estas URLs funcionen:
- `https://www.clinicahispanarubymed.com/tauri/v1.0.1/`
- `https://www.clinicahispanarubymed.com/tauri/v1.0.1/tauri-app.exe`

### **6.2 Probar en Escritorio de Prueba**
1. **Instala** la versión anterior (1.0.0) en un escritorio
2. **Abre** la aplicación
3. **Espera** a que detecte la actualización automáticamente
4. **Confirma** la instalación cuando aparezca el diálogo

---

## ✅ **PASO 7: Verificación Final**

### **7.1 Checklist de Verificación**
- [ ] Nueva versión instalada correctamente
- [ ] Aplicación funciona sin errores
- [ ] Todas las nuevas funciones están presentes
- [ ] No hay problemas de rendimiento

### **7.2 Distribuir la Actualización**
- La aplicación se actualizará **automáticamente** en todos los escritorios
- **No necesitas** hacer nada más
- Los usuarios recibirán una notificación de actualización

---

## 🔄 **RESUMEN RÁPIDO**

```
1. Modificar código → 2. Actualizar versiones → 3. Build con npm → 4. Crear archivos → 5. Subir al servidor → 6. Probar → 7. Verificar
```

---

## ⚠️ **CONSEJOS IMPORTANTES**

### **✅ Buenas Prácticas:**
- **Siempre prueba** en un escritorio de prueba antes de distribuir
- **Mantén** las versiones anteriores por si hay problemas
- **Documenta** los cambios importantes en cada versión
- **Haz backup** antes de cada actualización

### **❌ Errores Comunes:**
- **Olvidar actualizar** las versiones en ambos archivos
- **No probar** la actualización antes de distribuir
- **Subir archivos** a la carpeta incorrecta
- **No verificar** que las URLs sean accesibles
- **Olvidar configurar** la variable `TAURI_PRIVATE_KEY`

---

## 🆘 **SOLUCIÓN DE PROBLEMAS**

### **Si el build falla:**
1. Verifica que la variable `TAURI_PRIVATE_KEY` esté configurada
2. Confirma que las claves estén en `.tauri-keys/`
3. Revisa que no haya errores de compilación

### **Si la actualización no aparece:**
1. Verifica que las URLs sean accesibles
2. Revisa que los archivos estén en la carpeta correcta
3. Confirma que las versiones estén actualizadas

### **Si hay errores en la instalación:**
1. Revisa que `signature.txt` esté correcto
2. Verifica que `tauri-app.exe` no esté corrupto
3. Confirma que la clave pública sea la correcta

---

## 📞 **Soporte**

Si tienes problemas con el proceso de actualización:
1. Revisa este manual paso a paso
2. Verifica que todos los archivos estén en su lugar
3. Confirma que las URLs sean accesibles desde internet

**¡El sistema de actualizaciones está diseñado para ser automático y confiable!** 🚀
