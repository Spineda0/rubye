# 📋 Manual de Actualizaciones - Rubymed Desktop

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

### **3.1 Ejecutar el Build**
```powershell
.\build-with-keys.ps1
```

**Espera a que termine** (puede tomar varios minutos)

### **3.2 Verificar que se Generó Correctamente**
- Debe aparecer: `Rubymed.exe` en `src-tauri/target/release/`
- Debe aparecer: Instaladores en `src-tauri/target/release/bundle/`

---

## 📦 **PASO 4: Crear Archivos de Actualización**

### **4.1 Ejecutar el Script de Actualización**
```powershell
.\create-update-files.ps1
```

### **4.2 Verificar Archivos Generados**
Debe crearse la carpeta: `tauri/v.1.0.1/` con:
- ✅ `tauri-app.exe`
- ✅ `signature.txt`
- ✅ `update-info.json`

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
1. Modificar código → 2. Actualizar versiones → 3. Build → 4. Crear archivos → 5. Subir al servidor → 6. Probar → 7. Verificar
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

---

## 🆘 **SOLUCIÓN DE PROBLEMAS**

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
