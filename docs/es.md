# Nácar para Windows

[Política de firma](signing.md) · [Privacidad](privacy.md) · [Distribución en Windows](distribution.md)

[Descargar la última versión](https://github.com/roberthgnz/nacar/releases/latest) · [Guía técnica](design.md) · [Informar de una vulnerabilidad en privado](https://github.com/roberthgnz/nacar/security/advisories/new)

Esta primera versión pública para Windows x64 se distribuye sin firma de código y sin auditoría de seguridad independiente. Empieza con datos ficticios. Conserva una copia independiente y comprueba la restauración antes de usarla con información importante.

## Preparar tu bóveda

1. Descarga el ZIP y `SHA256SUMS.txt` de la misma versión. Compara los valores SHA-256 en PowerShell.
2. Extrae la carpeta completa en una ubicación local donde solo tu usuario pueda escribir. Ejecuta `Nacar.exe`. Requiere [WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/).
3. Elige idioma y tema con el globo o en **Ajustes**. Crea una frase maestra única de al menos 14 caracteres. No existe un mecanismo de recuperación si se pierde.
4. Crea una entrada con **Ctrl+N**. Para un inicio de sesión, añade una dirección HTTPS por línea. Los subdominios se autorizan por separado.
5. Abre **Ajustes → Guardar copia cifrada**. Guárdala en otro dispositivo. Para restaurar, bloquea con **Ctrl+L** y elige **Restaurar una copia**. La aplicación valida la copia antes de sustituir la bóveda y archiva el fichero anterior. No se fusionan los datos.

```powershell
Get-FileHash .\Nacar-v1.2.1-windows-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

El ZIP contiene el programa. Tu bóveda queda en `%LOCALAPPDATA%\Nacar\boveda.nacar`. El idioma y el tema quedan en `preferences.json`. Las copias anteriores conservan la clave maestra con la que se crearon.

## Autocompletar

Usa una instalación estándar y firmada de Chrome, Edge o Brave. La extensión exige POST explícito en formularios y comprueba el destino de sus controles de envío. Los campos gestionados por JavaScript sin formulario se evalúan por separado.

Abre **Navegador**, activa el conector de Windows y carga la carpeta `extension` desde el administrador de extensiones de Chrome, Edge o Brave en modo desarrollador. Recarga la página HTTPS. Selecciona Nácar junto al campo de contraseña. Verifica el origen en la ventana del gestor y confirma la cuenta. La extensión tiene acceso a páginas HTTPS. Desactiva el conector antes de retirar o mover el programa.

## Migración y límites

Importa un CSV UTF-8 de Chrome o Edge desde Ajustes. Se admiten las columnas `name`, `url`, `username`, `password` y la columna opcional `note`. Un CSV contiene claves en texto claro. Evita las carpetas sincronizadas y retíralo después de verificar la migración. Las URL que no superan la validación quedan en las notas, sin autocompletado.

La edición pública es local. No incluye sincronización ni acceso con Google. Una bóveda vinculada requiere una compilación configurada con el proyecto Firebase original. Conserva esa versión para poder abrirla o desvincularla. Los desarrolladores pueden [configurar su propio proyecto](google.md).
