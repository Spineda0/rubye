// Sistema simple de monitoreo de llamadas
console.log('🔔 Sistema simple de monitoreo cargado');

// Función para probar la activación de ventana
window.testCall = function() {
    console.log('🧪 Probando activación de ventana...');
    if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
        window.__TAURI__.tauri.invoke('test_call')
            .then(() => {
                console.log('✅ Prueba de llamada ejecutada');
            })
            .catch((error) => {
                console.error('❌ Error en prueba:', error);
            });
    } else {
        console.log('⚠️ API de Tauri no disponible');
    }
};

// Función para activar ventana manualmente
window.activateWindow = function() {
    console.log('🪟 Activando ventana...');
    if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
        window.__TAURI__.tauri.invoke('activate_window_command')
            .then(() => {
                console.log('✅ Ventana activada');
            })
            .catch((error) => {
                console.error('❌ Error activando ventana:', error);
            });
    }
};

// Función para mostrar notificación
window.showNotification = function(title, body) {
    console.log('🔔 Mostrando notificación...');
    if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
        window.__TAURI__.tauri.invoke('show_notification_command', {
            title: title || 'Notificación de Prueba',
            body: body || 'Esta es una notificación de prueba'
        })
        .then(() => {
            console.log('✅ Notificación mostrada');
        })
        .catch((error) => {
            console.error('❌ Error mostrando notificación:', error);
        });
    }
};

// Función para simular llamada entrante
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

// Función para probar notificación universal
window.testNotification = function(callerName) {
    console.log('🧪 Probando notificación universal...');
    showUniversalNotification(callerName || 'Juan Pérez');
    return 'Notificación enviada para: ' + (callerName || 'Juan Pérez');
};

// Función para mostrar notificación universal
function showUniversalNotification(callerName) {
    console.log('🔔 Mostrando notificación universal para:', callerName);
    
    // Método 1: Notificación web nativa (funciona en todos los navegadores)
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
    // Crear un div de notificación visual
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
    const style = document.createElement('style');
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
    
    // Agregar al DOM
    document.body.appendChild(alertDiv);
    
    // Hacer que parpadee
    alertDiv.style.animation = 'slideIn 0.5s ease-out, pulse 1s infinite';
    
    // Remover después de 10 segundos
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

// Monitoreo simple de llamadas
function startSimpleMonitoring() {
    console.log('🚀 Iniciando monitoreo simple...');
    
    setInterval(async () => {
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
                        const lastCallId = localStorage.getItem('lastSimpleCallId');
                        if (lastCallId !== call.call_id) {
                            localStorage.setItem('lastSimpleCallId', call.call_id);
                            console.log('🔥 NUEVA LLAMADA DETECTADA:', call.caller_name);
                            
                            // MOSTRAR NOTIFICACIÓN INMEDIATAMENTE
                            showUniversalNotification(call.caller_name);
                            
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
    }, 3000);
}

// Iniciar monitoreo cuando la página esté lista
document.addEventListener('DOMContentLoaded', () => {
    console.log('📱 Página cargada, iniciando monitoreo...');
    startSimpleMonitoring();
});

// Función simple para probar que funcione
window.test = function() {
    console.log('🧪 Probando sistema...');
    showUniversalNotification('Usuario de Prueba');
    return 'Sistema funcionando correctamente';
};

console.log('✅ Sistema simple de monitoreo configurado');
console.log('📋 Comandos disponibles:');
console.log('  - test() - Probar sistema completo');
console.log('  - testNotification("Juan") - Probar notificación');
console.log('  - simulateCall("María") - Simular llamada');
console.log('  - testCall() - Probar activación de ventana');
console.log('  - activateWindow() - Activar ventana manualmente');
