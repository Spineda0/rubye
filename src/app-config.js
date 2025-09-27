// Configuración de la aplicación Tauri
window.TauriAppConfig = {
    // Configuración de notificaciones
    notifications: {
        enabled: true,
        showNativeNotifications: true,
        showWebNotifications: true,
        requestPermissionOnStart: true
    },
    
    // Configuración de monitoreo
    monitoring: {
        enabled: true,
        checkInterval: 4000, // 4 segundos
        sessionCheckInterval: 30000, // 30 segundos
        maxRetries: 3
    },
    
    // Configuración de ventana
    window: {
        autoActivate: true,
        bringToFront: true,
        requestAttention: true,
        alwaysOnTopDuration: 5000 // 5 segundos
    },
    
    // Configuración de sesión
    session: {
        checkCookies: ['ci_session', 'PHPSESSID', 'session'],
        checkStorage: ['user_session', 'isLoggedIn'],
        checkCallsSystem: true
    },
    
    // URLs de la aplicación
    urls: {
        main: 'https://www.clinicahispanarubymed.com/crm/index.php/signin',
        offline: 'offline.html'
    },
    
    // Inicializar la aplicación
    init: function() {
        console.log('🚀 Inicializando configuración de Tauri App...');
        
        // Solicitar permisos de notificación si está habilitado
        if (this.notifications.enabled && this.notifications.requestPermissionOnStart) {
            if (window.NotificationSystem) {
                window.NotificationSystem.requestNotificationPermission();
            }
        }
        
        // Configurar listeners globales
        this.setupGlobalListeners();
        
        console.log('✅ Configuración de Tauri App inicializada');
    },
    
    // Configurar listeners globales
    setupGlobalListeners: function() {
        // Listener para cuando la ventana pierde el foco
        window.addEventListener('blur', () => {
            console.log('🔍 Ventana perdió el foco');
        });
        
        // Listener para cuando la ventana recupera el foco
        window.addEventListener('focus', () => {
            console.log('🔍 Ventana recuperó el foco');
        });
        
        // Listener para cambios de visibilidad de la página
        document.addEventListener('visibilitychange', () => {
            if (document.hidden) {
                console.log('🔍 Página oculta');
            } else {
                console.log('🔍 Página visible');
            }
        });
        
        // Listener para errores de red
        window.addEventListener('online', () => {
            console.log('🌐 Conexión restaurada');
        });
        
        window.addEventListener('offline', () => {
            console.log('🌐 Conexión perdida');
        });
    },
    
    // Verificar si la aplicación está en modo Tauri
    isTauriApp: function() {
        return typeof window !== 'undefined' && window.__TAURI__;
    },
    
    // Obtener información de la aplicación
    getAppInfo: function() {
        if (this.isTauriApp()) {
            return {
                platform: 'tauri',
                version: window.__TAURI__?.version || 'unknown',
                os: window.__TAURI__?.os || 'unknown'
            };
        }
        return {
            platform: 'web',
            version: 'web',
            os: 'web'
        };
    }
};

// Inicializar la configuración cuando el DOM esté listo
document.addEventListener('DOMContentLoaded', () => {
    window.TauriAppConfig.init();
});

// También inicializar cuando la ventana esté completamente cargada
window.addEventListener('load', () => {
    window.TauriAppConfig.init();
});

console.log('📱 Configuración de Tauri App cargada');
