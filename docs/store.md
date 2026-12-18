# Microsoft Store submission kit

**Draft** · Windows Desktop x64 · Free · Productivity / Security (choose the available category) · Spanish and English · GPL-3.0-only

Reserve the product name first. Match the reserved display name, Package/Identity/Name, Publisher and publisher display name exactly. The included Store test package uses a deliberately separate identity. Use a single production identity across updates. Keep the final version component at zero. Store test builds of 2.0.0-beta.N map to 1.99.N.0. Stable 2.0.0 maps to 2.0.0.0. Never submit an older version over a newer one.

- [Homepage](https://github.com/roberthgnz/nacar)
- [Privacy](https://github.com/roberthgnz/nacar/blob/main/docs/privacy.md)
- [Support](https://github.com/roberthgnz/nacar/issues)
- [Private reports](https://github.com/roberthgnz/nacar/security/advisories/new)
- [License](https://github.com/roberthgnz/nacar/blob/main/LICENSE)

## Español

**Nácar**

Guarda contraseñas y notas en una bóveda cifrada en tu PC. Sin cuenta obligatoria.

Organiza tus accesos en carpetas, marca favoritos y encuentra una cuenta desde el teclado. Genera contraseñas y códigos de verificación temporales. Antes de importar datos reales, guarda una copia cifrada y comprueba que puedes restaurarla.

La edición local no sincroniza la bóveda ni permite restablecer la contraseña maestra. Necesita Windows x64 y Microsoft Edge WebView2 Runtime. El autocompletado es opcional, requiere instalar por separado la extensión compatible y se confirma desde la aplicación. Esta edición no abre bóvedas vinculadas a un proyecto de Google.

**Funciones**
- Bóveda local para accesos, tarjetas y notas.
- Generador de contraseñas y códigos TOTP.
- Favoritos, carpetas, papelera e historial de contraseñas.
- Copias cifradas y restauración.
- Interfaz clara u oscura en español e inglés.

**Palabras clave** · contraseñas, bóveda, cifrado, TOTP, notas privadas, seguridad, gestor

## English

**Nácar**

Keep passwords and notes in an encrypted vault on your PC. No account required.

Organize logins in folders, mark favorites and find accounts from the keyboard. Generate passwords and time-based verification codes. Before moving real data, save an encrypted backup and check that you can restore it.

This local edition has no cloud sync or master password reset. It requires Windows x64 and Microsoft Edge WebView2 Runtime. Optional autofill needs a separately installed compatible browser extension and approval in the desktop app. Google-linked vaults require their original project build.

**Features**
- Local vault for logins, cards and notes.
- Password and TOTP generator.
- Favorites, folders, trash and password history.
- Encrypted backup and restore.
- Light and dark themes in English and Spanish.

**Keywords** · passwords, vault, encryption, TOTP, private notes, security, manager

## Certification notes

No online account is required. On an isolated Windows user profile, launch Nácar with WebView2 installed. Create a test vault with a disposable passphrase of at least 14 characters. Add a fictional login for https://example.org, generate a password, save, search, lock, reopen and restore a test backup. Verify the vault still opens after updating. Confirm the application works offline. No external service, hardware key, Windows Hello enrollment or browser extension is needed for these steps.

- **runFullTrust** runs the Rust Win32 desktop application and its native messaging host in the signed-in user's session. It needs native file pickers, clipboard, system keyboard shortcuts and communication with the user's browser. No elevation is requested.
- **unvirtualizedResources** preserves the user's existing encrypted vault and backups in the same per-user Nacar folder across channel changes and app removal. The manifest excludes only that folder and four named per-user native messaging keys from virtualization. This lets Chrome, Edge, Brave and Chromium read the connector entries created on explicit opt-in. The app does not set itself as a default browser or password manager upon installation.
- Remove the extension and turn off the connector before uninstalling. A removed vault cannot be recovered by the publisher. Use only a disposable profile for certification. Reconnect after an update if the host path has changed.
- The beta additionally declares a COM server for the optional experimental passkey provider. Validate that registration, removal and upgrade work in a trusted test installation before advertising it. It is not part of the stable 1.x build.
- Complete the age rating and market declarations in Partner Center with the publisher. Review applicable licenses, test on the minimum declared Windows build, verify the listing screenshots match the submitted version and document any changes since the prior submission.
