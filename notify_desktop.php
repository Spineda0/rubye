<?php
/**
 * Script para notificar a la aplicación de escritorio cuando hay una llamada entrante
 * 
 * Este archivo debe ser llamado desde tu CodeIgniter cuando detectes una llamada
 * 
 * Uso:
 * - Incluir este archivo en tu proyecto CodeIgniter
 * - Llamar a la función notifyDesktopCall() cuando detectes una llamada
 */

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

// Ejemplo de uso en tu CodeIgniter:
/*
// En tu controlador o modelo donde detectas la llamada:

if (isDesktopAppRunning()) {
    notifyDesktopCall(
        $caller_name,           // "Juan Pérez"
        $call_id,              // "12345"
        $caller_image,         // "https://example.com/avatar.jpg"
        $time_remaining        // 60
    );
}
*/

// Función de prueba (puedes llamarla desde cualquier lugar)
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
