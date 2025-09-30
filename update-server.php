<?php
/**
 * Servidor de actualizaciones para la aplicación Tauri Rubymed
 * Colocar este archivo en: https://www.clinicahispanarubymed.com/tauri/v.1.0.0
 */

header('Content-Type: application/json');
header('Access-Control-Allow-Origin: *');
header('Access-Control-Allow-Methods: GET, POST, OPTIONS');
header('Access-Control-Allow-Headers: Content-Type');

// Configuración
$currentVersion = "1.0.1";
$updateUrl = "https://www.clinicahispanarubymed.com/tauri/v1.0.1/";
$updateFile = "Rubymed_1.0.1_x64-setup.nsis.zip";
$updateInfoFile = "update-info.json";

// Función para obtener la versión desde el cliente
function getClientVersion() {
    return $_GET['version'] ?? $_POST['version'] ?? '0.0.0';
}

// Función para comparar versiones
function versionCompare($version1, $version2) {
    return version_compare($version1, $version2);
}

// Función para generar respuesta de actualización
function generateUpdateResponse($hasUpdate, $version, $url, $notes = '', $signature = '') {
    return [
        'update' => $hasUpdate,
        'version' => $version,
        'url' => $url,
        'notes' => $notes,
        'pub_date' => date('c'),
        'signature' => $signature
    ];
}

// Función para obtener signature del archivo
function getFileSignature($version) {
    $signatureFile = "../v1.0.1/Rubymed_1.0.1_x64-setup.nsis.zip.sig";
    if (file_exists($signatureFile)) {
        return trim(file_get_contents($signatureFile));
    }
    return '';
}

try {
    $clientVersion = getClientVersion();
    
    // Log para debugging
    error_log("Client version: " . $clientVersion . ", Current version: " . $currentVersion);
    
    // Comparar versiones
    $hasUpdate = versionCompare($currentVersion, $clientVersion) > 0;
    
    if ($hasUpdate) {
        // Hay actualización disponible
        $updateUrl = $updateUrl . $updateFile;
        $signature = getFileSignature($currentVersion);
        
        // Verificar que los archivos existan
        $updateFilePath = "../v1.0.1/" . $updateFile;
        if (!file_exists($updateFilePath)) {
            error_log("Update file not found: " . $updateFilePath);
            $response = generateUpdateResponse(
                false,
                $currentVersion,
                '',
                'Archivo de actualización no encontrado.',
                ''
            );
        } else {
            $response = generateUpdateResponse(
                true,
                $currentVersion,
                $updateUrl,
                "Nueva versión disponible con mejoras y correcciones de errores.",
                $signature
            );
        }
    } else {
        // No hay actualización disponible
        $response = generateUpdateResponse(
            false,
            $currentVersion,
            '',
            'Tu aplicación está actualizada.',
            ''
        );
    }
    
    echo json_encode($response, JSON_PRETTY_PRINT);
    
} catch (Exception $e) {
    error_log("Update server error: " . $e->getMessage());
    http_response_code(500);
    echo json_encode([
        'error' => true,
        'message' => 'Error interno del servidor: ' . $e->getMessage()
    ]);
}
?>
