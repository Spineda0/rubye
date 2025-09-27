# Copilot Instructions for Tauri App

## Arquitectura General
- Este proyecto utiliza [Tauri](https://tauri.app/) para crear una aplicación de escritorio multiplataforma con una interfaz web (HTML, CSS, JS) y backend en Rust.
- El frontend se encuentra en `src/` y el backend en Rust en `src-tauri/src/main.rs`.
- La comunicación entre frontend y backend se realiza mediante comandos Tauri y eventos personalizados.

## Flujos de Desarrollo
- **Compilación y ejecución:**
  - Usar `npm run tauri dev` para desarrollo (recarga automática).
  - Usar `npm run tauri build` para generar ejecutables.
- **Frontend:**
  - Archivos principales: `src/index.html`, `src/main.js`, `src/styles.css`.
  - Los assets están en `src/assets/`.
- **Backend (Rust):**
  - Punto de entrada: `src-tauri/src/main.rs`.
  - Configuración en `src-tauri/tauri.conf.json` y dependencias en `Cargo.toml`.

## Convenciones y Patrones
- Mantener la lógica de negocio en Rust y la UI en JS/HTML.
- Usar comandos Tauri para exponer funciones Rust al frontend.
- Los eventos personalizados se manejan con `emit` y `listen` en JS y Rust.
- Los estilos y scripts deben estar desacoplados del HTML principal.

## Integraciones y Dependencias
- Dependencias JS gestionadas por `npm` y Rust por `cargo`.
- El icono y recursos de la app están en `src-tauri/icons/`.
- Configuración multiplataforma en `tauri.conf.json`.

## Ejemplo de Comunicación
- Para llamar una función Rust desde JS:
  ```js
  import { invoke } from '@tauri-apps/api';
  invoke('nombre_comando', { parametro: valor })
    .then((respuesta) => { /* ... */ });
  ```
- Para emitir/escuchar eventos:
  ```js
  import { emit, listen } from '@tauri-apps/api/event';
  emit('evento', { dato: valor });
  listen('evento', e => { /* ... */ });
  ```

## Archivos Clave
- `src/index.html`, `src/main.js`, `src/styles.css`: UI principal.
- `src-tauri/src/main.rs`: lógica backend y comandos Tauri.
- `src-tauri/tauri.conf.json`: configuración de la app.
- `Cargo.toml`: dependencias Rust.

---

Actualiza este archivo si cambian los flujos, convenciones o integraciones principales.