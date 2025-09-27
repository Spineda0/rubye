# 📞 Guía Completa: Sistema de Notificaciones de Escritorio para Tauri + CodeIgniter

## 🎯 Resumen de la Solución

Esta guía implementa un sistema robusto de notificaciones de escritorio que permite que una aplicación Tauri (escritorio) reciba notificaciones automáticas cuando hay llamadas entrantes en una intranet desarrollada con CodeIgniter.

### ✅ Características Implementadas

- **Notificaciones automáticas** cuando llegan llamadas a la intranet
- **Activación de ventana** cuando la aplicación está minimizada
- **Notificaciones nativas del sistema** (Windows)
- **Comunicación HTTP directa** entre CodeIgniter y Tauri
- **Funciona en producción** sin depender del webview
- **Manejo robusto de errores** y timeouts

---

## 🏗️ Arquitectura de la Solución

```
┌─────────────────┐    HTTP POST     ┌─────────────────┐    Activar    ┌─────────────────┐
│   CodeIgniter   │ ────────────────► │  Servidor HTTP  │ ────────────► │  Aplicación     │
│   (Intranet)    │   JSON Data      │  (Puerto 8080)  │   Ventana     │  Tauri Desktop  │
└─────────────────┘                  └─────────────────┘               └─────────────────┘
```

### Flujo de Funcionamiento

1. **CodeIgniter detecta llamada entrante** en el sistema de llamadas
2. **Envía petición HTTP POST** al servidor interno de Tauri (puerto 8080)
3. **Servidor HTTP procesa la notificación** y activa la ventana
4. **Aplicación Tauri muestra notificación** nativa del sistema
5. **Ventana se activa** automáticamente si estaba minimizada

---

## 🔧 Implementación en Tauri (Aplicación de Escritorio)

### 1. Dependencias en Cargo.toml

```toml
[dependencies]
tauri = { version = "1", features = [ "window-all", "shell-open", "http-all", "notification-all"] }
serde = { version = "1", features = ["derive"] }
serde_json = "1"
tokio = { version = "1.0", features = ["full"] }
reqwest = { version = "0.11", features = ["json", "cookies"] }
warp = "0.3"
futures = "0.3"
bytes = "1.0"
```

### 2. Estructuras de Datos (main.rs)

```rust
// Estructura para los datos de la llamada
#[derive(Deserialize, Serialize, Debug)]
struct CallData {
    caller_name: String,
    caller_image: Option<String>,
    call_id: String,
    time_remaining: Option<u32>,
}

// Estado compartido para el servidor HTTP
struct AppState {
    window: Arc<Mutex<Option<Window>>>,
    app_handle: Arc<Mutex<Option<tauri::AppHandle>>>,
}
```

### 3. Funciones de Activación y Notificación

```rust
// Función para activar la ventana
pub fn activate_window(window: &Window) {
    println!("🚨 ACTIVANDO VENTANA PARA LLAMADA!");
    
    // Mostrar la ventana
    let _ = window.show();
    // Desminimizar
    let _ = window.unminimize();
    // Traer al frente
    let _ = window.set_focus();
    // Solicitar atención crítica
    let _ = window.request_user_attention(Some(UserAttentionType::Critical));
    // Hacer siempre encima temporalmente
    let _ = window.set_always_on_top(true);
    
    // Restaurar después de 10 segundos
    let window_clone = window.clone();
    tauri::async_runtime::spawn(async move {
        tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
        let _ = window_clone.set_always_on_top(false);
    });
}

// Función para mostrar notificación del sistema
pub fn show_notification(app_handle: &tauri::AppHandle, title: &str, body: &str) {
    println!("🔔 Mostrando notificación: {} - {}", title, body);

    // Intentar notificación nativa de Tauri
    if let Ok(_) = Notification::new(&app_handle.config().tauri.bundle.identifier)
        .title(title)
        .body(body)
        .icon("icons/icon.ico")
        .show()
    {
        println!("✅ Notificación nativa mostrada");
        return;
    }

    // Fallback a PowerShell con bypass (funciona en producción)
    let _ = std::process::Command::new("powershell")
        .args(&[
            "-ExecutionPolicy", "Bypass",
            "-WindowStyle", "Hidden",
            "-Command",
            &format!(
                r#"
                try {{
                    Add-Type -AssemblyName System.Windows.Forms
                    $notification = New-Object System.Windows.Forms.NotifyIcon
                    $notification.Icon = [System.Drawing.SystemIcons]::Information
                    $notification.BalloonTipTitle = '{}'
                    $notification.BalloonTipText = '{}'
                    $notification.Visible = $true
                    $notification.ShowBalloonTip(10000)
                    Start-Sleep 11
                    $notification.Dispose()
                }} catch {{
                    Write-Host "📞 {} - {}" -ForegroundColor Red
                }}
                "#,
                title, body, title, body
            )
        ])
        .spawn();

    // Fallback con msg.exe
    let _ = std::process::Command::new("msg")
        .args(&["*", &format!("📞 {} - {}", title, body)])
        .spawn();

    println!("🔔 Notificación enviada");
}
```

### 4. Servidor HTTP Interno

```rust
// Función para iniciar el servidor HTTP interno
async fn start_http_server(app_state: Arc<AppState>) {
    use warp::Filter;
    
    println!("🚀 Iniciando servidor HTTP interno en puerto 8080...");
    
    // Clonar el estado para usar en los filtros
    let app_state_clone = app_state.clone();
    
    // Ruta para recibir notificaciones de llamadas
    let call_notification = warp::path("call")
        .and(warp::post())
        .and(warp::body::bytes())
        .and_then(move |body: bytes::Bytes| {
            let app_state = app_state_clone.clone();
            async move {
                // Parsear el JSON manualmente
                let call_data: CallData = match serde_json::from_slice(&body) {
                    Ok(data) => data,
                    Err(e) => {
                        println!("❌ Error parseando JSON: {}", e);
                        return Ok::<_, warp::Rejection>(warp::reply::with_status(
                            warp::reply::json(&serde_json::json!({
                                "success": false,
                                "error": "Invalid JSON"
                            })),
                            warp::http::StatusCode::BAD_REQUEST
                        ));
                    }
                };
                
                println!("📞 Llamada recibida via HTTP: {:?}", call_data);
                
                // Obtener la ventana y el app_handle
                let window_guard = app_state.window.lock().await;
                let app_handle_guard = app_state.app_handle.lock().await;
                
                if let (Some(window), Some(app_handle)) = (window_guard.as_ref(), app_handle_guard.as_ref()) {
                    // Activar ventana
                    activate_window(window);
                    
                    // Mostrar notificación
                    show_notification(
                        app_handle,
                        "📞 LLAMADA ENTRANTE",
                        &format!("{} te está llamando", call_data.caller_name)
                    );
                    
                    println!("✅ Ventana activada y notificación mostrada");
                } else {
                    println!("⚠️ Ventana o app_handle no disponibles");
                }
                
                Ok::<_, warp::Rejection>(warp::reply::with_status(
                    warp::reply::json(&serde_json::json!({
                        "success": true,
                        "message": "Llamada procesada correctamente"
                    })),
                    warp::http::StatusCode::OK
                ))
            }
        });
    
    // Ruta de salud del servidor
    let health = warp::path("health")
        .and(warp::get())
        .map(|| warp::reply::json(&serde_json::json!({
            "status": "ok",
            "message": "Servidor HTTP funcionando"
        })));
    
    // Combinar las rutas
    let routes = call_notification.or(health);
    
    // Iniciar el servidor
    println!("🌐 Servidor HTTP iniciado en http://127.0.0.1:8080");
    warp::serve(routes)
        .run(([127, 0, 0, 1], 8080))
        .await;
}
```

### 5. Configuración en main()

```rust
fn main() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            activate_window_command,
            show_notification_command,
            activate_window_from_external,
            handle_call,
            test_call
        ])
        .setup(|app| {
            let window = app.get_window("main").unwrap();
            
            // Configurar ventana
            let _ = window.set_size(tauri::Size::Logical(tauri::LogicalSize {
                width: 1280.0,
                height: 720.0,
            }));
            let _ = window.center();
            
            // Crear estado compartido para el servidor HTTP
            let app_state = Arc::new(AppState {
                window: Arc::new(Mutex::new(Some(window.clone()))),
                app_handle: Arc::new(Mutex::new(Some(app.handle().clone()))),
            });
            
            // Iniciar servidor HTTP en un hilo separado
            let app_state_clone = app_state.clone();
            std::thread::spawn(move || {
                let rt = tokio::runtime::Runtime::new().unwrap();
                rt.block_on(start_http_server(app_state_clone));
            });
            
            println!("✅ Servidor HTTP configurado en puerto 8080");
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

---

## 🌐 Implementación en CodeIgniter (Servidor)

### 1. Funciones PHP en call_buble.php

Agregar al inicio del archivo `call_buble.php`:

```php
<?php

/**
 * Notifica a la aplicación de escritorio sobre una llamada entrante
 * 
 * @param string $caller_name Nombre de quien llama
 * @param string $call_id ID único de la llamada
 * @param string $caller_image URL de la imagen del llamador (opcional)
 * @param int $time_remaining Tiempo restante en segundos (opcional)
 * @return bool true si la notificación se envió correctamente
 */
function notifyDesktopCall($caller_name, $call_id, $caller_image = null, $time_remaining = null) {
    // URL del servidor HTTP interno de la aplicación de escritorio
    $desktop_url = 'http://127.0.0.1:8080/call';
    
    // Datos a enviar
    $data = [
        'caller_name' => $caller_name,
        'call_id' => $call_id,
        'caller_image' => $caller_image,
        'time_remaining' => $time_remaining
    ];
    
    // Configurar la petición HTTP
    $options = [
        'http' => [
            'header' => "Content-type: application/json\r\n",
            'method' => 'POST',
            'content' => json_encode($data),
            'timeout' => 5 // 5 segundos de timeout
        ]
    ];
    
    $context = stream_context_create($options);
    
    try {
        // Enviar la petición
        $result = file_get_contents($desktop_url, false, $context);
        
        if ($result !== false) {
            $response = json_decode($result, true);
            if (isset($response['success']) && $response['success']) {
                log_message('info', "Notificación de llamada enviada a escritorio: {$caller_name}");
                return true;
            }
        }
        
        log_message('error', "Error enviando notificación de llamada a escritorio: {$caller_name}");
        return false;
        
    } catch (Exception $e) {
        log_message('error', "Excepción enviando notificación de llamada: " . $e->getMessage());
        return false;
    }
}

/**
 * Verifica si la aplicación de escritorio está ejecutándose
 * 
 * @return bool true si la aplicación está disponible
 */
function isDesktopAppRunning() {
    $health_url = 'http://127.0.0.1:8080/health';
    
    $options = [
        'http' => [
            'method' => 'GET',
            'timeout' => 2 // 2 segundos de timeout
        ]
    ];
    
    $context = stream_context_create($options);
    
    try {
        $result = file_get_contents($health_url, false, $context);
        return $result !== false;
    } catch (Exception $e) {
        return false;
    }
}
?>
```

### 2. Función JavaScript para Notificaciones

Agregar al objeto `CallsBubbleSystem` en `call_buble.php`:

```javascript
// 🔔 FUNCIÓN PARA NOTIFICAR A LA APLICACIÓN DE ESCRITORIO
notifyDesktopApp: function(callerName, callerImage) {
    try {
        // Preparar datos de la llamada
        const callData = {
            caller_name: callerName || 'Usuario desconocido',
            call_id: this.incomingCallId || 'unknown_' + Date.now(),
            caller_image: callerImage || null,
            time_remaining: null
        };

        // Enviar notificación directamente
        fetch('http://127.0.0.1:8080/call', {
            method: 'POST',
            headers: {
                'Content-Type': 'application/json',
            },
            body: JSON.stringify(callData)
        })
        .then(response => {
            if (response.ok) {
                console.log('✅ Notificación enviada a aplicación de escritorio:', callerName);
            } else {
                console.log('⚠️ Error en respuesta del servidor:', response.status);
            }
        })
        .catch(error => {
            console.log('⚠️ Error enviando notificación a escritorio:', error);
        });
    } catch (error) {
        console.log('⚠️ Error en notifyDesktopApp:', error);
    }
},

// 🧪 FUNCIÓN DE PRUEBA PARA NOTIFICAR A LA APLICACIÓN DE ESCRITORIO
testDesktopNotification: function(callerName = 'Usuario de Prueba') {
    console.log('🧪 Probando notificación de escritorio para:', callerName);
    this.notifyDesktopApp(callerName, null);
    return 'Notificación de prueba enviada para: ' + callerName;
},
```

### 3. Integración Automática

Modificar la función `showIncomingCallModal`:

```javascript
showIncomingCallModal: function (name, image) {
    const m = document.getElementById('calls-incoming-modal');
    if (m) m.style.display = 'block';
    const n = document.getElementById('calls-incoming-user-name');
    const img = document.getElementById('calls-incoming-user-image');
    if (n && name) n.textContent = name;
    
    // 🔔 NOTIFICAR A LA APLICACIÓN DE ESCRITORIO
    this.notifyDesktopApp(name, image);
    
    if (img && image) img.src = image;
    this.startRingTone();
    
    // Resto de la función...
},
```

Modificar las funciones de detección de llamadas:

```javascript
// En checkIncomingCalls y startIncomingCallsCheck
if (list.length) {
    const c = list[0]; // toma la primera pendiente
    this.incomingCallId = c.call_id;
    this.showIncomingCallModal(c.caller_name, c.caller_image);
    
    // 🔔 NOTIFICAR INMEDIATAMENTE A LA APLICACIÓN DE ESCRITORIO
    this.notifyDesktopApp(c.caller_name, c.caller_image);
}
```

---

## 📋 Archivo de Prueba Independiente

Crear `notify_desktop.php` para pruebas:

```php
<?php
/**
 * Script para notificar a la aplicación de escritorio cuando hay una llamada entrante
 * 
 * Uso:
 * - Incluir este archivo en tu proyecto CodeIgniter
 * - Llamar a la función notifyDesktopCall() cuando detectes una llamada
 */

function notifyDesktopCall($caller_name, $call_id, $caller_image = null, $time_remaining = null) {
    $desktop_url = 'http://127.0.0.1:8080/call';
    
    $data = [
        'caller_name' => $caller_name,
        'call_id' => $call_id,
        'caller_image' => $caller_image,
        'time_remaining' => $time_remaining
    ];
    
    $options = [
        'http' => [
            'header' => "Content-type: application/json\r\n",
            'method' => 'POST',
            'content' => json_encode($data),
            'timeout' => 5
        ]
    ];
    
    $context = stream_context_create($options);
    
    try {
        $result = file_get_contents($desktop_url, false, $context);
        
        if ($result !== false) {
            $response = json_decode($result, true);
            if (isset($response['success']) && $response['success']) {
                log_message('info', "Notificación de llamada enviada a escritorio: {$caller_name}");
                return true;
            }
        }
        
        log_message('error', "Error enviando notificación de llamada a escritorio: {$caller_name}");
        return false;
        
    } catch (Exception $e) {
        log_message('error', "Excepción enviando notificación de llamada: " . $e->getMessage());
        return false;
    }
}

function isDesktopAppRunning() {
    $health_url = 'http://127.0.0.1:8080/health';
    
    $options = [
        'http' => [
            'method' => 'GET',
            'timeout' => 2
        ]
    ];
    
    $context = stream_context_create($options);
    
    try {
        $result = file_get_contents($health_url, false, $context);
        return $result !== false;
    } catch (Exception $e) {
        return false;
    }
}

// Función de prueba
function testDesktopNotification() {
    $test_caller = "Usuario de Prueba";
    $test_call_id = "test_" . time();
    
    echo "Probando notificación de escritorio...\n";
    
    if (isDesktopAppRunning()) {
        echo "✅ Aplicación de escritorio detectada\n";
        
        if (notifyDesktopCall($test_caller, $test_call_id)) {
            echo "✅ Notificación enviada correctamente\n";
        } else {
            echo "❌ Error enviando notificación\n";
        }
    } else {
        echo "❌ Aplicación de escritorio no está ejecutándose\n";
    }
}

// Si ejecutas este archivo directamente, hará una prueba
if (basename(__FILE__) == basename($_SERVER['SCRIPT_NAME'])) {
    testDesktopNotification();
}
?>
```

---

## 🚀 Instrucciones de Instalación

### 1. Configurar Tauri

1. **Agregar dependencias** al `Cargo.toml`
2. **Implementar el código** en `main.rs`
3. **Compilar la aplicación:**
   ```bash
   cd src-tauri
   cargo build
   ```

### 2. Configurar CodeIgniter

1. **Modificar `call_buble.php`** con las funciones PHP y JavaScript
2. **Integrar las notificaciones** en las funciones de detección de llamadas
3. **Probar la integración**

### 3. Probar el Sistema

1. **Ejecutar la aplicación Tauri**
2. **Abrir la intranet** en el navegador
3. **Probar desde la consola:**
   ```javascript
   CallsBubbleSystem.testDesktopNotification("Juan Pérez")
   ```
4. **Verificar que aparezcan:**
   - Notificación nativa del sistema
   - Ventana se active automáticamente
   - Logs en la consola de Tauri

---

## 🔧 Solución de Problemas

### Error 404 (Not Found)
- **Causa:** Servidor HTTP no iniciado
- **Solución:** Verificar que la aplicación Tauri esté ejecutándose

### Error 415 (Unsupported Media Type)
- **Causa:** Problema con Content-Type
- **Solución:** Usar `warp::body::bytes()` y parsing manual de JSON

### Error de Permisos en Puerto
- **Causa:** Puerto 9001 requiere permisos especiales
- **Solución:** Usar puerto 8080 (estándar)

### Ventana No Se Activa
- **Causa:** Problema con `window` o `app_handle`
- **Solución:** Verificar que estén correctamente configurados en `AppState`

---

## 📊 URLs del Sistema

- **Servidor HTTP:** `http://127.0.0.1:8080`
- **Health Check:** `http://127.0.0.1:8080/health`
- **Notificaciones:** `http://127.0.0.1:8080/call`

---

## 🎯 Ventajas de Esta Solución

1. **Funciona en producción** - No depende del webview
2. **Comunicación directa** - PHP ↔ Rust (sin JavaScript intermedio)
3. **Robusta** - Manejo de errores y timeouts
4. **Rápida** - Respuesta inmediata
5. **Confiable** - Servidor HTTP dedicado
6. **Escalable** - Fácil de extender para más funcionalidades

---

## 📝 Notas Importantes

- **Puerto 8080:** Cambiado desde 9001 para evitar problemas de permisos
- **Parsing manual de JSON:** Para mayor flexibilidad con Content-Type
- **Múltiples fallbacks:** Notificación nativa → PowerShell → msg.exe
- **Logs detallados:** Para debugging y monitoreo
- **Threading:** Servidor HTTP en hilo separado para no bloquear UI

---

## 🏆 Resultado Final

Un sistema completo de notificaciones de escritorio que:

✅ **Detecta llamadas automáticamente** en la intranet  
✅ **Notifica inmediatamente** a la aplicación de escritorio  
✅ **Activa la ventana** si está minimizada  
✅ **Muestra notificaciones nativas** del sistema  
✅ **Funciona en producción** sin problemas  
✅ **Es robusto y confiable** con manejo de errores  

¡El sistema está listo para usar en producción! 🎉
