// Sistema de notificaciones para Tauri
class NotificationSystem {
    constructor() {
        this.isTauriApp = typeof window !== 'undefined' && window.__TAURI__;
        this.setupEventListeners();
    }

    // Configurar listeners de eventos
    setupEventListeners() {
        if (this.isTauriApp) {
            console.log('🔔 Sistema de notificaciones Tauri inicializado');
            
            // Listener para eventos de llamadas entrantes
            document.addEventListener('tauri-incoming-call', (event) => {
                this.handleIncomingCall(event.detail);
            });
        }
    }

    // Manejar llamada entrante
    async handleIncomingCall(callData) {
        if (!this.isTauriApp) {
            console.log('No es una aplicación Tauri, usando notificaciones web');
            this.showWebNotification(callData);
            return;
        }

        try {
            console.log('📞 Procesando llamada entrante:', callData);
            
            // Verificar si la API de Tauri está disponible
            if (window.__TAURI__ && window.__TAURI__.tauri && window.__TAURI__.tauri.invoke) {
                // Llamar al comando de Tauri para mostrar notificación del sistema
                await window.__TAURI__.tauri.invoke('handle_incoming_call_notification', {
                    callerName: callData.caller_name || 'Usuario desconocido',
                    callerImage: callData.caller_image || '',
                    callId: callData.call_id || Date.now().toString()
                });
                
                console.log('✅ Notificación del sistema mostrada');
            } else {
                console.log('⚠️ API de Tauri no disponible, usando solo notificaciones web');
            }
            
            // Siempre mostrar notificación web como respaldo
            this.showWebNotification(callData);
            
        } catch (error) {
            console.error('❌ Error mostrando notificación:', error);
            // Fallback a notificación web
            this.showWebNotification(callData);
        }
    }

    // Mostrar notificación web como fallback
    showWebNotification(callData) {
        if ('Notification' in window) {
            if (Notification.permission === 'granted') {
                new Notification('Llamada Entrante', {
                    body: `${callData.caller_name || 'Usuario desconocido'} te está llamando`,
                    icon: callData.caller_image || '/favicon.ico',
                    tag: 'incoming-call'
                });
            } else if (Notification.permission !== 'denied') {
                Notification.requestPermission().then(permission => {
                    if (permission === 'granted') {
                        this.showWebNotification(callData);
                    }
                });
            }
        }
    }

    // Mostrar notificación personalizada
    async showCustomNotification(title, message, icon = null) {
        if (!this.isTauriApp) {
            this.showWebNotification({
                caller_name: title,
                caller_image: icon
            });
            return;
        }

        try {
            await window.__TAURI__.tauri.invoke('show_system_notification', {
                title,
                body: message,
                icon
            });
        } catch (error) {
            console.error('Error mostrando notificación personalizada:', error);
        }
    }

    // Activar ventana con notificación
    async activateWindowWithNotification(title, message) {
        if (!this.isTauriApp) {
            console.log('No es una aplicación Tauri');
            return;
        }

        try {
            await window.__TAURI__.tauri.invoke('activate_window_with_notification', {
                title,
                message
            });
        } catch (error) {
            console.error('Error activando ventana con notificación:', error);
        }
    }

    // Solicitar permisos de notificación
    async requestNotificationPermission() {
        if ('Notification' in window && Notification.permission === 'default') {
            const permission = await Notification.requestPermission();
            console.log('Permiso de notificación:', permission);
            return permission === 'granted';
        }
        return Notification.permission === 'granted';
    }

    // Verificar si hay una sesión activa
    isSessionActive() {
        // Verificar diferentes indicadores de sesión
        const hasCookie = document.cookie.includes('ci_session') || 
                         document.cookie.includes('PHPSESSID') ||
                         document.cookie.includes('session');
        
        const hasStorage = localStorage.getItem('user_session') || 
                          sessionStorage.getItem('user_session') ||
                          localStorage.getItem('isLoggedIn');
        
        const hasCallsSystem = window.CallsBubbleSystem && 
                              window.CallsBubbleSystem.config && 
                              window.CallsBubbleSystem.config.userId;
        
        // Verificar también si hay elementos del DOM que indiquen sesión activa
        const hasSessionElements = document.querySelector('[data-session]') ||
                                 document.querySelector('.user-info') ||
                                 document.querySelector('.logout-btn') ||
                                 document.querySelector('#user-menu');
        
        const isActive = hasCookie || hasStorage || hasCallsSystem || hasSessionElements;
        
        console.log('🔍 Verificación de sesión:', {
            hasCookie,
            hasStorage, 
            hasCallsSystem,
            hasSessionElements,
            isActive
        });
        
        return isActive;
    }

    // Iniciar monitoreo de sesión
    startSessionMonitoring() {
        if (!this.isTauriApp) return;
        
        console.log('🔍 Iniciando monitoreo de sesión...');
        
        // Verificar sesión cada 30 segundos
        setInterval(() => {
            const isActive = this.isSessionActive();
            if (!isActive) {
                console.log('🔒 Sesión no activa, deteniendo monitoreo de llamadas');
                // Aquí podrías notificar a Tauri para detener el monitoreo
                if (window.__TAURI__) {
                    window.__TAURI__.tauri.invoke('stop_monitoring').catch(console.error);
                }
            }
        }, 30000);
    }
}

// Inicializar el sistema de notificaciones
const notificationSystem = new NotificationSystem();

// Iniciar monitoreo de sesión cuando la página esté lista
document.addEventListener('DOMContentLoaded', () => {
    notificationSystem.startSessionMonitoring();
});

// También iniciar cuando la ventana esté completamente cargada
window.addEventListener('load', () => {
    notificationSystem.startSessionMonitoring();
});

// Exportar para uso global
window.NotificationSystem = notificationSystem;

// Función de prueba para simular llamada entrante
window.testIncomingCall = function(callerName = 'Juan Pérez') {
    const callData = {
        caller_name: callerName,
        caller_image: 'https://via.placeholder.com/64x64/4CAF50/FFFFFF?text=' + callerName.charAt(0),
        call_id: 'test_' + Date.now(),
        timestamp: Date.now()
    };
    
    console.log('🧪 Simulando llamada entrante:', callData);
    notificationSystem.handleIncomingCall(callData);
};

// Función para probar notificación personalizada
window.testCustomNotification = function() {
    notificationSystem.showCustomNotification(
        'Prueba de Notificación',
        'Esta es una notificación de prueba del sistema',
        null
    );
};

// Función para verificar el estado de la sesión
window.debugSessionStatus = function() {
    console.log('🔍 === DEBUG DE SESIÓN ===');
    console.log('Cookies:', document.cookie);
    console.log('localStorage:', Object.keys(localStorage).reduce((acc, key) => {
        acc[key] = localStorage.getItem(key);
        return acc;
    }, {}));
    console.log('sessionStorage:', Object.keys(sessionStorage).reduce((acc, key) => {
        acc[key] = sessionStorage.getItem(key);
        return acc;
    }, {}));
    console.log('CallsBubbleSystem:', window.CallsBubbleSystem);
    console.log('SessionHeartbeat:', window.sessionHeartbeat || window.SessionHeartbeat);
    console.log('Elementos de sesión encontrados:', {
        dataSession: document.querySelector('[data-session]'),
        userInfo: document.querySelector('.user-info'),
        logoutBtn: document.querySelector('.logout-btn'),
        userMenu: document.querySelector('#user-menu'),
        navbar: document.querySelector('.navbar'),
        header: document.querySelector('.header')
    });
    console.log('Scripts de sesión:', document.querySelectorAll('script[src*="session"]'));
    console.log('Estado de sesión:', notificationSystem.isSessionActive());
    console.log('=== FIN DEBUG ===');
};

// Función para verificar el estado de la API de Tauri
window.debugTauriStatus = function() {
    console.log('🔍 === DEBUG DE TAURI ===');
    console.log('window.__TAURI__:', window.__TAURI__);
    console.log('window.__TAURI__.tauri:', window.__TAURI__?.tauri);
    console.log('window.__TAURI__.tauri.invoke:', window.__TAURI__?.tauri?.invoke);
    console.log('isTauriApp:', notificationSystem.isTauriApp);
    console.log('=== FIN DEBUG TAURI ===');
};

console.log('🔔 Sistema de notificaciones cargado');
