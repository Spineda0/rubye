# Script para activar la ventana de la aplicación Tauri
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
