# Nácar 2.0.0-beta.3 para Windows

Abre **Ajustes → Acceso y passkeys**. El ZIP permite probar Windows Hello y llaves de seguridad USB. La integración con el selector de passkeys de Windows necesita una edición instalada con identidad de paquete y firma de confianza.

> **Antes de probar** guarda una copia cifrada en otro dispositivo desde la versión que usas hoy. Comprueba que puedes restaurarla con datos ficticios en un usuario de Windows separado. La beta y la versión estable comparten `%LOCALAPPDATA%\Nacar\boveda.nacar`. Extraerlas en carpetas distintas no separa sus datos. Conserva el programa anterior y la copia original.

## Elegir un método para la bóveda

| Método | Qué te pedirá al abrir | Si pierdes el dispositivo |
| --- | --- | --- |
| Clave maestra | Tu frase maestra | Abre la copia con la misma frase |
| Windows Hello | PIN, rostro o huella en este equipo durante la sesión | Usa el método anterior de la bóveda |
| USB rápido | Tu frase maestra **o** una llave registrada con verificación de usuario | Abre con la frase y retira o sustituye la llave |
| USB estricto | Tu frase maestra **y** una de las dos llaves registradas | Usa la otra llave y registra una nueva pareja |

Las bóvedas vinculadas a Google también requieren la cuenta original en una compilación configurada con el mismo proyecto Firebase. Esta descarga local no incluye Google. Si una bóveda antigua carece de identificador de proyecto, guárdala y desvincúlala desde su aplicación original antes de migrar.

### Windows Hello

1. Abre tu bóveda y elige **Windows Hello**. Introduce la clave maestra, incluso si has entrado con una llave USB.
2. Si quieres que se pida una confirmación adicional, marca la casilla antes de activar. Cubre abrir el editor, guardar cuentas de inicio de sesión, revelar o copiar contraseñas, notas e historial, autocompletar, revisar y aplicar importaciones CSV y guardar copias. Los nombres de usuario y los códigos temporales siguen disponibles mientras la bóveda esté abierta.
3. Confirma en la ventana de Windows. Bloquea con **Ctrl+L** y elige **Windows Hello** para volver a entrar.

El acceso rápido caduca a las ocho horas, al salir o al cambiar los factores, la cuenta o la clave maestra. Al vencer el plazo la bóveda se bloquea. Windows conserva una clave local de Nácar. El material que permite reabrir esta sesión solo se mantiene en memoria. Activar Hello no cambia el archivo. El modo estricto impide abrir la bóveda con Hello.

### Llaves USB FIDO2

1. Elige **Llaves de seguridad** y **Acceso rápido** si tienes una sola llave. Necesitas FIDO2 por USB, verificación de usuario, espacio para una credencial residente y compatibilidad con PRF o hmac-secret en Windows. Una llave U2F simple no sirve.
2. Introduce la clave maestra en Nácar. El PIN de la llave se introduce únicamente en el diálogo de Windows. Windows te pedirá registrar y verificar la credencial varias veces. Para el modo estricto, cambia de llave cuando aparezca el aviso. Guarda la de respaldo en otro lugar.
3. Verifica el resultado bloqueando con **Ctrl+L**. Prueba cada vía permitida antes de depender de ella. Guarda una copia nueva después del cambio.

Si cancelas el registro o vence el bloqueo por inactividad, la bóveda anterior se conserva. La llave puede haber creado una credencial para `vault.nacar.invalid` aunque canceles después. Cambiar la clave maestra con USB activo exige volver a registrar las llaves. Sustituirlas en Nácar no borra credenciales físicas ni revoca copias antiguas. No elimines registros de una llave sin comprobar qué copias los necesitan.

**El modo estricto no tiene recuperación con la contraseña sola.** Si pierdes ambas llaves o la frase, solo podrás recuperar los datos de otra copia cuyos requisitos aún puedas cumplir. Conservar una copia anterior protegida únicamente por la frase mantiene esa vía de acceso a los datos que contiene.

## Compatibilidad con 1.2.1

Abrir y bloquear una bóveda existente conserva sus bytes. Las ediciones normales mantienen el formato anterior mientras no haya llaves USB ni passkeys. Registrar una llave USB o guardar la primera passkey activa un formato que 1.2.1 no puede abrir. Para volver a la versión anterior, utiliza una copia anterior verificada. Las modificaciones posteriores a esa copia no se fusionan. La restauración pide los factores de la copia y archiva la bóveda reemplazada.

## Passkeys de sitios web

La beta incluye un proveedor experimental para el selector de Windows. El MSIX entregado está sin firmar. **No se ha instalado ni probado un inicio de sesión completo desde el navegador.** Para la distribución se necesita una [firma de confianza](https://learn.microsoft.com/en-us/windows/msix/package/sign-msix-package-guide). Conserva la configuración de seguridad de Windows.

En una futura instalación firmada y compatible con las [API de Windows 11](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/passkeymanager/), el flujo previsto es el siguiente.

1. En **Passkeys de sitios web**, selecciona **Registrar en Windows**. Para sugerir cuentas, Windows guarda dominios, nombres e identificadores. El archivo de Nácar guarda las claves privadas cifradas.
2. Abre las opciones avanzadas de passkeys de Windows y activa Nácar. Al crear una passkey o iniciar sesión, comprueba el dominio y la cuenta y confirma con Windows Hello. Esto es independiente del acceso rápido a la bóveda. No necesitas la extensión de contraseñas para este flujo.
3. Tras restaurar, pulsa **Actualizar cuentas en Windows** para sustituir las sugerencias por las de tu bóveda actual. Hazlo también si editas las passkeys desde la versión portátil. La caché puede conservar nombres antiguos.
4. Antes de borrar una passkey, comprueba que puedes entrar de otra forma y revócala también en el sitio. Borrarla de la bóveda no elimina sus copias anteriores. Desregistrar el proveedor conserva las passkeys cifradas.

Esta beta carece de auditoría independiente. Usa datos de prueba y conserva medios de acceso independientes.
