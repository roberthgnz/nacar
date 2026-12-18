# Nácar privacy policy

**Windows local edition and optional browser extension** · [Contact the maintainer](https://github.com/roberthgnz/nacar/security/advisories/new)

Nácar is maintained by [@roberthgnz](https://github.com/roberthgnz). The public Windows build has no account server, advertising, analytics or cloud synchronization. We do not receive your vault, master password or browser history. The program does not send your data to other systems unless you or the person operating it requests a feature that does so.

## Where data goes

- Logins, cards, notes, website addresses, TOTP seeds, password history and any stored passkey secrets stay in the encrypted file `%LOCALAPPDATA%\Nacar\boveda.nacar`. While unlocked, the app uses decrypted data in memory. Backups and previous vault copies are separate files. Your settings, connector paths and language preferences can be stored outside the vault.
- Opening a website launches your browser. The optional unpacked extension can access supported HTTPS pages. It exchanges the site origin and, when needed, account information and form values with the local Windows app. An approved fill exposes the selected fields to the page and its scripts. The website, browser, other extensions and any browser sync you enable have their own data practices. Browser integration uses a per-user registry entry and a native messaging manifest. In builds with browser modes, mode preferences are stored by the extension.
- Other programs may read copied text. Clipboard clearing is best effort. A password CSV is plain text. Delete it and any synced copies after checking the import.
- Where available, you can opt into Windows Hello, a hardware key or the Windows passkey provider. Windows and the authenticator manage verification. Nácar does not receive your Windows PIN or biometric sample. Registration may leave a credential on the key. Enabling the provider can make account names, site IDs and credential identifiers available to Windows. A website receives a public key or signed response during an approved passkey operation.
- Windows, Microsoft Store and WebView2 can contact Microsoft under the [Microsoft privacy statement](https://privacy.microsoft.com/privacystatement). Downloads, issues and reports on GitHub are subject to [GitHub's privacy statement](https://docs.github.com/en/site-policy/privacy-policies/github-general-privacy-statement).
- The public packages exclude Firebase. In a separate build configured with Google, signing in sends authentication data to Google and the configured Firebase project. The encrypted vault retains the account association. Consult [Google's privacy policy](https://policies.google.com/privacy), [Firebase privacy information](https://firebase.google.com/support/privacy) and the project operator before using such a build.

## Retention and removal

Your files remain until you delete them. To disconnect, restore your browser manager preference where applicable, disable the connector in Nácar, remove the extension and unregister any passkey provider before uninstalling. Close the app. Uninstall the MSIX in Windows Settings or remove the extracted portable folder. The vault folder is deliberately retained. Only after verifying an independent encrypted backup should you remove local data, prior copies or backups that you no longer want. Manage device credentials and website registrations separately. We cannot recover a lost master password.

For a privacy or security concern use the private reporting link above. Never include a password, vault, one-time code or private key in a report.

---

## Resumen en español

La edición pública guarda la bóveda cifrada en tu PC, sin cuentas de Nácar, publicidad, telemetría ni sincronización en la nube. El conector opcional intercambia datos con la aplicación local. Al aprobar un autocompletado, el sitio puede leer los campos. El portapapeles y los CSV pueden exponer datos en texto claro. Windows puede conservar identificadores de cuentas si registras el proveedor de passkeys. Desconecta las integraciones antes de desinstalar. La carpeta de la bóveda se conserva para evitar pérdidas. Comprueba tu copia de seguridad antes de borrar archivos. Usa el enlace privado de arriba para contactarnos sin enviar secretos.
