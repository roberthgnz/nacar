# Nácar para Windows

[Política de firma](signing.md) · [Privacidad](privacy.md) · [Distribución en Windows](distribution.md)

[Descargar la beta para Windows](https://github.com/roberthgnz/nacar/releases/tag/v2.0.0-beta.4) · [Versión estable](https://github.com/roberthgnz/nacar/releases/latest) · [Guía técnica](design.md) · [Informar de una vulnerabilidad en privado](https://github.com/roberthgnz/nacar/security/advisories/new)

Esta guía corresponde a Nácar 2.0.0-beta.4. Consulta la [guía de Windows Hello, llaves USB y passkeys](acceso.md) antes de migrar. Guarda una copia cifrada en otro dispositivo. La primera passkey o el registro de una llave USB cambia el formato y la versión 1.2.1 ya no podrá abrir ese archivo.

La beta para Windows x64 se distribuye sin firma de código y sin auditoría de seguridad independiente. Empieza con datos ficticios. Conserva una copia independiente y comprueba la restauración antes de usarla con información importante.

## Actualizar desde la beta.3

Haz una copia cifrada y comprueba que puedes restaurarla. Cierra Nácar y extrae el ZIP completo en una carpeta privada nueva. Si usas el autocompletado, activa el conector de esta copia, carga la extensión de la carpeta nueva y recarga las pestañas. La beta.4 conserva los formatos de bóveda y los códigos TOTP de la beta.3. No hace falta volver a registrar las llaves USB.

## Preparar tu bóveda

1. Descarga el ZIP y `SHA256SUMS.txt` de la misma versión. Compara los valores SHA-256 en PowerShell.
2. Extrae la carpeta completa en una ubicación local donde solo tu usuario pueda escribir. Ejecuta `Nacar.exe`. Requiere [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
3. Elige idioma y tema con el globo o en **Ajustes**. Crea una frase maestra única de al menos 14 caracteres. No existe un mecanismo de recuperación si se pierde.
4. Crea una entrada con **Ctrl+N**. Para un inicio de sesión, añade una dirección HTTPS por línea. Los subdominios se autorizan por separado.
5. Abre **Ajustes → Guardar copia cifrada**. Guárdala en otro dispositivo. Para restaurar, bloquea con **Ctrl+L** y elige **Restaurar una copia**. La aplicación valida la copia antes de sustituir la bóveda y archiva el fichero anterior. No se fusionan los datos.

```powershell
Get-FileHash .\Nacar-v2.0.0-beta.4-windows-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

El ZIP contiene el programa. Tu bóveda queda en `%LOCALAPPDATA%\Nacar\boveda.nacar`. El idioma y el tema quedan en `preferences.json`. Las copias anteriores conservan la clave maestra con la que se crearon.

## Autocompletar

Usa una instalación estándar y firmada de Chrome, Edge o Brave. La extensión exige POST explícito en formularios y comprueba el destino de sus controles de envío. Los campos gestionados por JavaScript sin formulario se evalúan por separado.

Abre **Navegador**, activa el conector de Windows y carga la carpeta `extension` desde el administrador de extensiones de Chrome, Edge o Brave en modo desarrollador. Si actualizas desde una versión anterior, vuelve a activar el conector desde esta copia, recarga la extensión de esta carpeta y actualiza las pestañas abiertas. Recarga la página HTTPS. Selecciona Nácar junto al campo de contraseña. Verifica el origen en la ventana del gestor y confirma la cuenta. La extensión tiene acceso a páginas HTTPS. Desactiva el conector antes de retirar o mover el programa.

### Modos por perfil

Haz clic derecho en el icono de la extensión y elige **Opciones**, o pulsa **Preferencias de Nácar** al pie del desplegable. La selección solo afecta a ese perfil.

| Modo | Qué hace |
| --- | --- |
| Coexistencia | Es la opción inicial. Conserva los ajustes de Chrome. Pulsa Nácar junto al campo cuando quieras usar la bóveda. |
| Nácar como principal | Pide el permiso de privacidad para desactivar los avisos de guardado del navegador. Las sugerencias de Chrome pueden seguir apareciendo. Al cambiar de modo se libera ese ajuste. |
| Migración | Pausa el autocompletado de la extensión y muestra los pasos para importar desde otro gestor. Al terminar elige uno de los otros modos. |

El modo principal ofrece guardar o actualizar al escribir en un campo de contraseña. Elige la cuenta en el escritorio y escribe allí la nueva contraseña o usa el generador. La extensión no captura la contraseña que tecleas en la web. Si tu organización controla el ajuste de guardado, el modo principal podría no estar disponible.

### Desbloquear desde el navegador

Activa **Ajustes → Acceso y passkeys → Windows Hello** en Nácar y pulsa **Ctrl+L**. En un formulario HTTPS, pulsa Nácar y elige **Desbloquear con Windows Hello**. Confirma solo en la ventana de Windows. Si tu bóveda requiere Google o el modo estricto con USB, sigue el flujo de la aplicación de escritorio.

Al solicitar sugerencias verás hasta doce usuarios parcialmente ocultos del origen exacto. Usa las flechas, Intro y Esc. La selección caduca tras 30 segundos. Confirma el dominio y la cuenta en la aplicación antes de enviar nada. Las páginas pueden imitar el desplegable y leer los datos que decidas rellenar. Nunca escribas la clave maestra ni el PIN en una página web.

## Migración y límites

En Chrome puedes [exportar las contraseñas de Google](https://support.google.com/chrome/answer/13068232?hl=es). Abre **Navegador → Migrar contraseñas** en Nácar. Revisa las cuentas nuevas y duplicadas. Los conflictos se omiten por defecto. Puedes añadir otra cuenta o actualizar solo la contraseña cuando haya una única coincidencia inequívoca de sitio y usuario. La actualización conserva notas, TOTP, carpetas e historial. Comprueba el resultado antes de retirar el CSV. La importación es puntual y excluye las passkeys.

Usa un CSV UTF-8 de Chrome o Edge con un máximo de 10 000 filas y 32 MiB. Se admiten las columnas `name`, `url`, `username`, `password` y la columna opcional `note`. Las filas deben tener el mismo número de columnas que la cabecera y cada campo debe aparecer una sola vez. Si pediste confirmación adicional con Hello, se solicitará al revisar el archivo y al aplicar los cambios. Un CSV contiene claves en texto claro. Evita las carpetas sincronizadas y retíralo después de verificar la migración. Las URL que no superan la validación quedan en las notas, sin autocompletado.

La edición pública es local. No incluye sincronización ni acceso con Google. Una bóveda vinculada requiere una compilación configurada con el proyecto Firebase original. Conserva esa versión para poder abrirla o desvincularla. El archivo `docs/google.md` del código fuente explica cómo configurar un proyecto propio.
