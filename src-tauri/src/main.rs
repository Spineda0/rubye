// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, Window, UserAttentionType, GlobalShortcutManager};
use tauri::api::notification::Notification;
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use tokio::sync::Mutex;
use single_instance::SingleInstance;
use sysinfo::{System, SystemExt, ProcessExt};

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

// Función para verificar si ya existe una instancia de la aplicación
fn check_if_app_is_running() -> bool {
    let mut system = System::new_all();
    system.refresh_all();
    
    let _current_pid = std::process::id();
    let mut app_count = 0;
    
    // Nombres posibles de la aplicación
    let app_names = vec![
        "Rubymed.exe",
        "RubymedDesktop.exe", 
        "tauri-app.exe",
        "tauri-app"
    ];
    
    for (pid, process) in system.processes() {
        let process_name = process.name();
        
        // Verificar si es nuestro proceso
        if app_names.iter().any(|&name| process_name.contains(name)) {
            app_count += 1;
            println!("🔍 Proceso encontrado: {} (PID: {})", process_name, pid);
            
            // Si encontramos más de un proceso (excluyendo el actual), hay otra instancia
            if app_count > 1 {
                println!("⚠️ Ya existe una instancia de la aplicación ejecutándose");
                return true;
            }
        }
    }
    
    println!("✅ No se encontraron otras instancias de la aplicación");
    false
}

// Función para mostrar notificación de instancia duplicada
fn show_duplicate_instance_notification() {
    println!("🚫 Mostrando notificación de instancia duplicada");
    
    // Usar PowerShell silencioso para mostrar notificación del sistema (sin ventana visible)
    let _ = std::process::Command::new("powershell")
        .args(&[
            "-ExecutionPolicy", "Bypass",
            "-WindowStyle", "Hidden",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"
            try {
                Add-Type -AssemblyName System.Windows.Forms
                $notification = New-Object System.Windows.Forms.NotifyIcon
                $notification.Icon = [System.Drawing.SystemIcons]::Warning
                $notification.BalloonTipTitle = 'Clínica Hispana Rubymed'
                $notification.BalloonTipText = 'La aplicación ya está ejecutándose. No se puede abrir otra instancia.'
                $notification.Visible = $true
                $notification.ShowBalloonTip(5000)
                Start-Sleep 6
                $notification.Dispose()
            } catch {
                # Solo escribir en log, no mostrar ventana
            }
            "#
        ])
        .spawn();
}

// Función para activar la ventana existente
fn activate_existing_window() {
    println!("🔄 Intentando activar la ventana existente...");
    
    let _ = std::process::Command::new("powershell")
        .args(&[
            "-WindowStyle", "Hidden",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            r#"
            # Buscar y activar la ventana existente
            Add-Type -TypeDefinition @"
                using System;
                using System.Runtime.InteropServices;
                using System.Diagnostics;
                public class Win32 {
                    [DllImport("user32.dll")]
                    public static extern IntPtr FindWindow(string lpClassName, string lpWindowName);
                    [DllImport("user32.dll")]
                    public static extern bool SetForegroundWindow(IntPtr hWnd);
                    [DllImport("user32.dll")]
                    public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
                    [DllImport("user32.dll")]
                    public static extern bool IsIconic(IntPtr hWnd);
                    [DllImport("user32.dll")]
                    public static extern bool BringWindowToTop(IntPtr hWnd);
                }
"@
            $windowTitles = @("Clínica Hispana Rubymed", "Rubymed", "Tauri App")
            $found = $false
            foreach ($title in $windowTitles) {
                $hwnd = [Win32]::FindWindow($null, $title)
                if ($hwnd -ne [IntPtr]::Zero) {
                    if ([Win32]::IsIconic($hwnd)) {
                        [Win32]::ShowWindow($hwnd, 9)  # SW_RESTORE
                    }
                    [Win32]::BringWindowToTop($hwnd)
                    [Win32]::SetForegroundWindow($hwnd)
                    $found = $true
                    break
                }
            }
            "#
        ])
        .spawn();
}

// Función simple para activar la ventana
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

        // MÉTODO 1: Intentar notificación nativa de Tauri
        if let Ok(_) = Notification::new(&app_handle.config().tauri.bundle.identifier)
            .title(title)
            .body(body)
            .icon("icons/icon.ico")
            .show()
        {
            println!("✅ Notificación nativa mostrada");
            return;
        }

        // MÉTODO 2: PowerShell con bypass (funciona en producción)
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

        // MÉTODO 3: Fallback con msg.exe
        let _ = std::process::Command::new("msg")
            .args(&["*", &format!("📞 {} - {}", title, body)])
            .spawn();

    println!("🔔 Notificación enviada");
}

// Función para iniciar el servidor HTTP interno
async fn start_http_server(app_state: Arc<AppState>) {
    use warp::Filter;
    
    println!("🚀 Iniciando servidor HTTP interno en puerto 9001...");
    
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

#[tauri::command]
fn greet(name: &str) -> String {
    format!("Hello, {}! You've been greeted from Rust!", name)
}

// Comando simple para activar ventana
#[tauri::command]
fn activate_window_command(window: Window) -> Result<(), String> {
    activate_window(&window);
    Ok(())
}

    // Comando simple para mostrar notificación
    #[tauri::command]
    fn show_notification_command(
        app_handle: tauri::AppHandle,
        title: String,
        body: String
    ) -> Result<(), String> {
        show_notification(&app_handle, &title, &body);
        Ok(())
    }

    // Comando para activar ventana desde PowerShell
    #[tauri::command]
    fn activate_window_from_external() -> Result<(), String> {
        println!("🚨 Activando ventana desde PowerShell...");
        
        // Usar PowerShell para activar la ventana
        let _ = std::process::Command::new("powershell")
            .args(&[
                "-Command",
                r#"
                # Buscar proceso de la aplicación
                $processNames = @("RubymedDesktop", "tauri-app", "tauri-app.exe")
                $found = $false
                
                foreach ($processName in $processNames) {
                    $processes = Get-Process -Name $processName -ErrorAction SilentlyContinue
                    if ($processes -and !$found) {
                        foreach ($process in $processes) {
                            $hwnd = $process.MainWindowHandle
                            if ($hwnd -ne [IntPtr]::Zero) {
                                Add-Type -TypeDefinition @"
                                    using System;
                                    using System.Runtime.InteropServices;
                                    public class Win32 {
                                        [DllImport("user32.dll")]
                                        public static extern bool SetForegroundWindow(IntPtr hWnd);
                                        [DllImport("user32.dll")]
                                        public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
                                        [DllImport("user32.dll")]
                                        public static extern bool IsIconic(IntPtr hWnd);
                                        [DllImport("user32.dll")]
                                        public static extern bool BringWindowToTop(IntPtr hWnd);
                                    }
"@
                                # Restaurar si está minimizada
                                if ([Win32]::IsIconic($hwnd)) {
                                    [Win32]::ShowWindow($hwnd, 9)  # SW_RESTORE
                                }
                                # Traer al frente
                                [Win32]::BringWindowToTop($hwnd)
                                [Win32]::SetForegroundWindow($hwnd)
                                $found = $true
                                break
                            }
                        }
                    }
                }
                
                # Si no se encontró, intentar con el título de la ventana
                if (!$found) {
                    Add-Type -TypeDefinition @"
                        using System;
                        using System.Runtime.InteropServices;
                        public class Win32 {
                            [DllImport("user32.dll")]
                            public static extern IntPtr FindWindow(string lpClassName, string lpWindowName);
                            [DllImport("user32.dll")]
                            public static extern bool SetForegroundWindow(IntPtr hWnd);
                            [DllImport("user32.dll")]
                            public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
                            [DllImport("user32.dll")]
                            public static extern bool IsIconic(IntPtr hWnd);
                            [DllImport("user32.dll")]
                            public static extern bool BringWindowToTop(IntPtr hWnd);
                        }
"@
                    $windowTitles = @("Clínica Hispana Rubymed", "Tauri App", "RubymedDesktop")
                    foreach ($title in $windowTitles) {
                        $hwnd = [Win32]::FindWindow($null, $title)
                        if ($hwnd -ne [IntPtr]::Zero) {
                            if ([Win32]::IsIconic($hwnd)) {
                                [Win32]::ShowWindow($hwnd, 9)
                            }
                            [Win32]::BringWindowToTop($hwnd)
                            [Win32]::SetForegroundWindow($hwnd)
                            break
                        }
                    }
                }
                "#
            ])
            .spawn();
        
        Ok(())
    }

// Comando para manejar llamada entrante
#[tauri::command]
fn handle_call(
    window: Window,
    app_handle: tauri::AppHandle,
    caller_name: String
) -> Result<(), String> {
    println!("📞 LLAMADA ENTRANTE DE: {}", caller_name);
    
    // Activar ventana inmediatamente
    activate_window(&window);
    
    // Mostrar notificación
    show_notification(&app_handle, "📞 Llamada Entrante", &format!("Llamada de: {}", caller_name));
    
    Ok(())
}

// Comando de prueba para simular llamada
#[tauri::command]
fn test_call(window: Window, app_handle: tauri::AppHandle) -> Result<(), String> {
    println!("🧪 SIMULANDO LLAMADA DE PRUEBA");
    handle_call(window, app_handle, "Usuario de Prueba".to_string())
}

// Comando para cerrar la aplicación con confirmación
#[tauri::command]
fn close_application(app_handle: tauri::AppHandle) -> Result<(), String> {
    println!("🔄 Cerrando aplicación por atajo de teclado...");
    
    // Mostrar notificación de confirmación
    let _ = std::process::Command::new("powershell")
        .args(&[
            "-WindowStyle", "Hidden",
            "-NoProfile", 
            "-NonInteractive",
            "-Command",
            r#"
            try {
                Add-Type -AssemblyName System.Windows.Forms
                $notification = New-Object System.Windows.Forms.NotifyIcon
                $notification.Icon = [System.Drawing.SystemIcons]::Information
                $notification.BalloonTipTitle = 'Clínica Hispana Rubymed'
                $notification.BalloonTipText = 'Cerrando aplicación...'
                $notification.Visible = $true
                $notification.ShowBalloonTip(3000)
                Start-Sleep 4
                $notification.Dispose()
            } catch {
                # Solo escribir en log
            }
            "#
        ])
        .spawn();
    
    // Cerrar la aplicación
    app_handle.exit(0);
    Ok(())
}

// Funciones de actualización automática
#[tauri::command]
async fn check_for_updates(_app: tauri::AppHandle) -> Result<String, String> {
    // Por ahora, retornamos que no hay actualizaciones disponibles
    // El sistema de actualizaciones se manejará automáticamente por Tauri
    // basándose en la configuración del updater en tauri.conf.json
    Ok("Sistema de actualizaciones configurado. Tauri verificará automáticamente las actualizaciones.".to_string())
}

#[tauri::command]
async fn install_update(_app: tauri::AppHandle) -> Result<String, String> {
    // Por ahora, retornamos que no hay actualizaciones disponibles
    // El sistema de actualizaciones se manejará automáticamente por Tauri
    // basándose en la configuración del updater en tauri.conf.json
    Ok("Sistema de actualizaciones configurado. Tauri verificará automáticamente las actualizaciones.".to_string())
}

fn main() {
    println!("🚀 Iniciando Clínica Hispana Rubymed...");
    
    // Método 1: Usar single-instance para verificación robusta
    let instance = SingleInstance::new("rubymed-clinic-app").unwrap();
    if !instance.is_single() {
        println!("❌ Ya existe una instancia de la aplicación ejecutándose (método single-instance)");
        show_duplicate_instance_notification();
        activate_existing_window();
        std::process::exit(0);
    }
    
    // Método 2: Verificación adicional con sysinfo
    if check_if_app_is_running() {
        println!("❌ Ya existe una instancia de la aplicación ejecutándose (método sysinfo)");
        show_duplicate_instance_notification();
        activate_existing_window();
        std::process::exit(0);
    }
    
    println!("✅ No se encontraron instancias previas, iniciando aplicación...");
    
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            greet,
            activate_window_command,
            show_notification_command,
            activate_window_from_external,
            handle_call,
            test_call,
            check_for_updates,
            install_update,
            close_application
        ])
        .on_window_event(|event| {
            // Bloquear el evento de cerrar ventana
            if let tauri::WindowEvent::CloseRequested { api, .. } = event.event() {
                println!("🚫 Intento de cerrar la aplicación bloqueado");
                api.prevent_close();
            }
        })
        .setup(|app| {
            let window = app.get_window("main").unwrap();
            
            // Configurar atajo de teclado para cerrar la aplicación
            let mut shortcut_manager = app.global_shortcut_manager();
            
            if let Err(e) = shortcut_manager.register("Ctrl+Shift+Q", move || {
                println!("🔥 Atajo de teclado detectado: Ctrl+Shift+Q");
                
                // Mostrar notificación de confirmación
                let _ = std::process::Command::new("powershell")
                    .args(&[
                        "-WindowStyle", "Hidden",
                        "-NoProfile", 
                        "-NonInteractive",
                        "-Command",
                        r#"
                        try {
                            Add-Type -AssemblyName System.Windows.Forms
                            $notification = New-Object System.Windows.Forms.NotifyIcon
                            $notification.Icon = [System.Drawing.SystemIcons]::Information
                            $notification.BalloonTipTitle = 'Clínica Hispana Rubymed'
                            $notification.BalloonTipText = 'Cerrando aplicación...'
                            $notification.Visible = $true
                            $notification.ShowBalloonTip(3000)
                            Start-Sleep 4
                            $notification.Dispose()
                        } catch {
                            # Solo escribir en log
                        }
                        "#
                    ])
                    .spawn();
                
                // Cerrar la aplicación
                std::process::exit(0);
            }) {
                println!("⚠️ Error registrando atajo de teclado: {}", e);
                println!("💡 El atajo Ctrl+Shift+Q no estará disponible, pero puedes usar el comando close_application desde la consola");
            } else {
                println!("⌨️ Atajo de teclado registrado: Ctrl+Shift+Q para cerrar la aplicación");
            }
            
            // Configurar ventana maximizada (comportamiento estándar)
            println!("🖥️ Configurando ventana maximizada estándar");
            
            // Maximizar la ventana usando el método estándar de Tauri
            let _ = window.maximize();
            
            // Asegurar que la ventana sea visible y enfocada
            let _ = window.show();
            let _ = window.unminimize();
            let _ = window.set_focus();
            
            println!("✅ Ventana maximizada configurada (comportamiento estándar con barra de tareas visible)");
            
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
            
            println!("✅ Servidor HTTP configurado en puerto 9001");
            
                // Script completo para monitorear llamadas y funciones de prueba
                let monitoring_script = r#"
                    console.log('🚀 Iniciando monitoreo completo de llamadas...');
                    console.log('⌨️ ATENCIÓN: Para cerrar la aplicación, presiona Ctrl+Shift+Q');

                    // Función para mostrar notificación universal
                    function showUniversalNotification(callerName) {
                        console.log('🔔 Mostrando notificación universal para:', callerName);

                        // Método 1: Notificación web nativa
                        if ('Notification' in window) {
                            if (Notification.permission === 'granted') {
                                new Notification('📞 LLAMADA ENTRANTE', {
                                    body: `${callerName} te está llamando`,
                                    icon: '/favicon.ico',
                                    tag: 'incoming-call',
                                    requireInteraction: true
                                });
                                console.log('✅ Notificación web mostrada');
                            } else if (Notification.permission !== 'denied') {
                                Notification.requestPermission().then(permission => {
                                    if (permission === 'granted') {
                                        new Notification('📞 LLAMADA ENTRANTE', {
                                            body: `${callerName} te está llamando`,
                                            icon: '/favicon.ico',
                                            tag: 'incoming-call',
                                            requireInteraction: true
                                        });
                                        console.log('✅ Notificación web mostrada después de solicitar permiso');
                                    }
                                });
                            }
                        }

                        // Método 2: Alert visual en la página
                        showVisualAlert(callerName);

                        // Método 3: Usar Tauri si está disponible
                        if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                            window.__TAURI__.tauri.invoke('show_notification_command', {
                                title: '📞 LLAMADA ENTRANTE',
                                body: `${callerName} te está llamando`
                            }).catch(error => {
                                console.log('Error con Tauri:', error);
                            });
                        }
                    }

                    // Función para mostrar alerta visual
                    function showVisualAlert(callerName) {
                        const alertDiv = document.createElement('div');
                        alertDiv.style.cssText = `
                            position: fixed;
                            top: 20px;
                            right: 20px;
                            background: linear-gradient(135deg, #ff6b6b, #ee5a52);
                            color: white;
                            padding: 20px;
                            border-radius: 10px;
                            box-shadow: 0 10px 30px rgba(0,0,0,0.3);
                            z-index: 10000;
                            font-family: Arial, sans-serif;
                            font-size: 16px;
                            font-weight: bold;
                            max-width: 300px;
                            animation: slideIn 0.5s ease-out;
                        `;

                        alertDiv.innerHTML = `
                            <div style="display: flex; align-items: center; gap: 10px;">
                                <div style="font-size: 24px;">📞</div>
                                <div>
                                    <div>LLAMADA ENTRANTE</div>
                                    <div style="font-size: 14px; font-weight: normal; margin-top: 5px;">
                                        ${callerName} te está llamando
                                    </div>
                                </div>
                            </div>
                        `;

                        // Agregar estilos de animación
                        if (!document.getElementById('call-alert-styles')) {
                            const style = document.createElement('style');
                            style.id = 'call-alert-styles';
                            style.textContent = `
                                @keyframes slideIn {
                                    from { transform: translateX(100%); opacity: 0; }
                                    to { transform: translateX(0); opacity: 1; }
                                }
                                @keyframes pulse {
                                    0%, 100% { transform: scale(1); }
                                    50% { transform: scale(1.05); }
                                }
                            `;
                            document.head.appendChild(style);
                        }

                        document.body.appendChild(alertDiv);
                        alertDiv.style.animation = 'slideIn 0.5s ease-out, pulse 1s infinite';

                        setTimeout(() => {
                            if (alertDiv.parentNode) {
                                alertDiv.style.animation = 'slideIn 0.5s ease-out reverse';
                                setTimeout(() => {
                                    if (alertDiv.parentNode) {
                                        document.body.removeChild(alertDiv);
                                    }
                                }, 500);
                            }
                        }, 10000);

                        console.log('✅ Alerta visual mostrada');
                    }

                    // Función para verificar llamadas
                    async function checkCalls() {
                            try {
                                if (window.CallsBubbleSystem && window.CallsBubbleSystem.config) {
                                    const url = window.CallsBubbleSystem.config.apiEndpoints.checkIncoming + '?t=' + Date.now();
                                    const response = await fetch(url, {
                                        method: 'GET',
                                        cache: 'no-store',
                                        credentials: 'same-origin'
                                    });
                                    
                                    if (response.ok) {
                                        const data = await response.json();
                                        if (data.success && data.incoming_calls && data.incoming_calls.length > 0) {
                                            const call = data.incoming_calls[0];
                                            
                                        // Verificar si es nueva
                                        const lastCallId = localStorage.getItem('lastCallId');
                                            if (lastCallId !== call.call_id) {
                                            localStorage.setItem('lastCallId', call.call_id);
                                            console.log('🔥 NUEVA LLAMADA DETECTADA:', call.caller_name);

                                            // MOSTRAR NOTIFICACIÓN INMEDIATAMENTE
                                            showUniversalNotification(call.caller_name);

                                            // Activar ventana si Tauri está disponible
                                            if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                                                try {
                                                    await window.__TAURI__.tauri.invoke('handle_call', {
                                                        callerName: call.caller_name || 'Usuario desconocido'
                                                    });
                                                    console.log('✅ Ventana activada y notificación mostrada');
                                                } catch (error) {
                                                    console.log('Error activando ventana:', error);
                                                }
                                            }

                                            // Mostrar modal en la web
                                            if (window.CallsBubbleSystem && window.CallsBubbleSystem.showIncomingCallModal) {
                                                window.CallsBubbleSystem.incomingCallId = call.call_id;
                                                window.CallsBubbleSystem.showIncomingCallModal(call.caller_name, call.caller_image);
                                                }
                                            }
                                        }
                                    }
                                }
                            } catch (error) {
                            console.log('Error verificando llamadas:', error);
                        }
                    }

                    // Verificar llamadas cada 3 segundos
                    setInterval(checkCalls, 3000);

                    // FUNCIONES GLOBALES PARA PRUEBA
                    window.test = function() {
                        console.log('🧪 Probando sistema completo...');
                        showUniversalNotification('Usuario de Prueba');
                        return 'Sistema funcionando correctamente';
                    };

                    window.testNotification = function(callerName) {
                        console.log('🧪 Probando notificación universal...');
                        showUniversalNotification(callerName || 'Juan Pérez');
                        return 'Notificación enviada para: ' + (callerName || 'Juan Pérez');
                    };

                    window.simulateCall = function(callerName) {
                        console.log('📞 Simulando llamada de:', callerName || 'Usuario de Prueba');
                        showUniversalNotification(callerName || 'Usuario de Prueba');

                        if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                            window.__TAURI__.tauri.invoke('handle_call', {
                                callerName: callerName || 'Usuario de Prueba'
                            })
                            .then(() => {
                                console.log('✅ Llamada simulada procesada');
                            })
                            .catch((error) => {
                                console.error('❌ Error simulando llamada:', error);
                            });
                        }
                        return 'Llamada simulada para: ' + (callerName || 'Usuario de Prueba');
                    };

                    window.activateWindow = function() {
                        if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                            window.__TAURI__.tauri.invoke('activate_window_command')
                                .then(() => console.log('✅ Ventana activada'))
                                .catch(error => console.error('❌ Error activando ventana:', error));
                        } else {
                            console.log('⚠️ Tauri API no disponible para activar ventana.');
                        }
                    };

                    window.showNotification = function(title, body) {
                        if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                            window.__TAURI__.tauri.invoke('show_notification_command', { title, body })
                                .then(() => console.log('✅ Notificación enviada'))
                                .catch(error => console.error('❌ Error enviando notificación:', error));
                        } else {
                            console.log('⚠️ Tauri API no disponible para mostrar notificación.');
                            if ('Notification' in window && Notification.permission === 'granted') {
                                new Notification(title, { body: body, icon: '/favicon.ico' });
                            }
                        }
                    };

                    window.testCall = function() {
                        if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                            window.__TAURI__.tauri.invoke('test_call')
                                .then(() => console.log('✅ Test de llamada procesado'))
                                .catch(error => console.error('❌ Error en test de llamada:', error));
                        } else {
                            console.log('⚠️ Tauri API no disponible para test de llamada.');
                            showUniversalNotification('Usuario de Prueba (Web)');
                        }
                    };

                    window.closeApp = function() {
                        if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                            window.__TAURI__.tauri.invoke('close_application')
                                .then(() => console.log('🔄 Comando de cierre enviado'))
                                .catch(error => console.error('❌ Error cerrando aplicación:', error));
                        } else {
                            console.log('⚠️ Tauri API no disponible para cerrar aplicación.');
                            console.log('💡 Puedes cerrar la aplicación presionando Ctrl+Shift+Q');
                        }
                    };

                    console.log('✅ Monitoreo completo configurado');
                    console.log('📋 Comandos disponibles:');
                    console.log('  - test() - Probar sistema completo');
                    console.log('  - testNotification("Juan") - Probar notificación');
                    console.log('  - simulateCall("María") - Simular llamada');
                    console.log('  - testCall() - Probar activación de ventana');
                    console.log('  - activateWindow() - Activar ventana manualmente');
                    console.log('  - closeApp() - Cerrar la aplicación desde consola');
                    console.log('');
                    console.log('⌨️ FORMAS DE CERRAR LA APLICACIÓN:');
                    console.log('  - Ctrl+Shift+Q - Atajo de teclado global');
                    console.log('  - closeApp() - Comando desde consola');
                    console.log('  - El botón X está deshabilitado para evitar cierre accidental');
                    console.log('');
                    console.log('🔧 DIAGNÓSTICO:');
                    console.log('  - Si Ctrl+Shift+Q no funciona, usa closeApp()');
                    console.log('  - Verifica en la consola si aparece: "Atajo de teclado registrado"');
                "#;
            
            let _ = window.eval(monitoring_script);
            
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}