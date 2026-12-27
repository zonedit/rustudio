# Inicio rápido

## Instalación

Rustudio · Pre-release

### macOS

| Chip | Archivo |
|------|---------|
| Apple Silicon (M1 / M2 / M3 / M4) | `Rustudio_x.x.x_aarch64.dmg` |
| Intel | `Rustudio_x.x.x_x64.dmg` |

1. Abre el `.dmg` y arrastra **Rustudio** a la carpeta **Aplicaciones**.
2. Inicia Rustudio desde la carpeta **Aplicaciones**.

::: tip Firmado y notarizado
Rustudio para macOS está firmado con un certificado Apple Developer ID y notarizado por Apple, por lo que se abre directamente sin cambiar la configuración de Gatekeeper.

Para usar la barra de herramientas de selección de texto, activa también Rustudio en **Configuración del Sistema → Privacidad y Seguridad → Accesibilidad** cuando la app te lo indique. Si la barra deja de funcionar tras actualizar desde una versión anterior, elimina la entrada antigua de Rustudio de esa lista y vuelve a conceder el permiso.
:::

### Windows

| Arquitectura | Archivo |
|-------------|---------|
| x64 (la mayoría de PCs) | `Rustudio_x.x.x_x64-setup.exe` |
| ARM64 | `Rustudio_x.x.x_arm64-setup.exe` |

Ejecuta el instalador y sigue el asistente. Inicia Rustudio desde el menú Inicio o el acceso directo del escritorio.

### Linux

| Formato | Arquitectura | Archivo |
|---------|-------------|---------|
| Debian / Ubuntu | x64 | `Rustudio_x.x.x_amd64.deb` |
| Debian / Ubuntu | ARM64 | `Rustudio_x.x.x_arm64.deb` |
| Fedora / openSUSE | x64 | `Rustudio_x.x.x_x86_64.rpm` |
| Fedora / openSUSE | ARM64 | `Rustudio_x.x.x_aarch64.rpm` |
| Cualquier distro | x64 | `Rustudio_x.x.x_amd64.AppImage` |
| Cualquier distro | ARM64 | `Rustudio_x.x.x_aarch64.AppImage` |

```bash
# Debian / Ubuntu
sudo dpkg -i Rustudio_x.x.x_amd64.deb

# Fedora / openSUSE
sudo rpm -i Rustudio_x.x.x_x86_64.rpm

# AppImage (cualquier distro)
chmod +x Rustudio_x.x.x_amd64.AppImage
./Rustudio_x.x.x_amd64.AppImage
```

---

## Configuración inicial

### 1. Abrir configuración

Inicia Rustudio y haz clic en el **ícono de engranaje** en la parte inferior de la barra lateral, o presiona <kbd>Cmd/Ctrl</kbd>+<kbd>,</kbd>.

### 2. Añadir un proveedor

Navega a **Configuración → Proveedores** y haz clic en el botón **+**.

1. Introduce un nombre para mostrar (ej. *OpenAI*).
2. Selecciona el tipo de proveedor (OpenAI, Anthropic, Google Gemini, etc.).
3. Pega tu clave API.
4. Confirma la **URL base** — el endpoint oficial está prellenado para los tipos integrados.

::: tip
Puedes añadir tantos proveedores como quieras. Cada proveedor gestiona su propio conjunto de claves API y modelos de forma independiente.
:::

### 3. Obtener modelos

Haz clic en **Obtener modelos** para obtener la lista de modelos disponibles de la API del proveedor. También puedes añadir IDs de modelos manualmente si es necesario.

### 4. Establecer un modelo predeterminado

Ve a **Configuración → Modelo predeterminado** y elige el proveedor y el modelo que las nuevas conversaciones deben usar por defecto.

---

## Tu primera conversación

1. Haz clic en **Nuevo chat** en la barra lateral (o presiona <kbd>Cmd/Ctrl</kbd>+<kbd>N</kbd>).
2. Selecciona un modelo del selector de modelos en la parte superior del chat.
3. Escribe un mensaje y presiona <kbd>Enter</kbd>.
4. Rustudio transmite la respuesta en tiempo real. Los modelos que soportan bloques de pensamiento (ej. Claude, DeepSeek R1) muestran el proceso de razonamiento en una sección plegable.

---

## Atajos

| Atajo | Acción |
|-------|--------|
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>A</kbd> | Mostrar / ocultar ventana actual |
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>Alt</kbd>+<kbd>A</kbd> | Mostrar / ocultar todas las ventanas |
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>W</kbd> | Cerrar ventana |
| <kbd>Cmd/Ctrl</kbd>+<kbd>N</kbd> | Nueva conversación |
| <kbd>Cmd/Ctrl</kbd>+<kbd>,</kbd> | Abrir configuración |
| <kbd>Cmd/Ctrl</kbd>+<kbd>K</kbd> | Paleta de comandos |
| <kbd>Cmd/Ctrl</kbd>+<kbd>Shift</kbd>+<kbd>G</kbd> | Alternar pasarela API |

---

## Datos y copia de seguridad

### Directorios de datos

| Ruta | Contenido |
|------|----------|
| `~/.rustudio/` | Estado de la aplicación — base de datos, claves de cifrado, base vectorial, certificados SSL |
| `~/Documents/rustudio/` | Archivos de usuario — imágenes, documentos, copias de seguridad |

---

## Próximos pasos

- [Configurar proveedores](./providers) — añadir y gestionar proveedores de IA
- [Servidores MCP](./mcp) — conectar herramientas externas para ampliar las capacidades de IA
- [Pasarela API](./gateway) — exponer tus proveedores como servidor API local
