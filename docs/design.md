# Architecture and data handling

| Location | Responsibility |
| --- | --- |
| `src/main.rs`, `src/desktop.rs`, `src/win.rs` | Event loop, IPC commands, window modes, native menus and clipboard |
| `src/vault.rs` | Vault format, encryption, validation, import, TOTP and password generation |
| `src/preferences.rs`, `ui/` | Typed local preferences, embedded resources and English catalog |
| `src/bridge.rs`, `src/bin/puente.rs`, `extension/` | Windows named pipe, browser native messaging and HTTPS content script |
| `src/google.rs`, `src/google/provider.rs`, `google-ui/` | Owner binding and optional Firebase Authentication |

## Local file

The vault path is `%LOCALAPPDATA%\Nacar\boveda.nacar`. The app uses a session lock in this directory. The encrypted JSON contains entries, notes, folders, history, trash and the idle timeout. Language and theme are separate, non-secret preferences. WebView2 may create runtime profile files under the data directory.

The file is limited to 32 MiB. Its authenticated header contains an eight-byte format marker, a 16-byte salt and a 24-byte nonce. The final 16 bytes are the authentication tag. Version 1 is local. Version 2 indicates a Google-linked vault, with the owner information inside the encrypted content.

The master passphrase is encoded as UTF-8. [Argon2id](https://www.rfc-editor.org/rfc/rfc9106.html#section-7.4) version 1.3 derives 32 bytes with 64 MiB of memory, three passes and four lanes. [XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/) uses a new nonce on each save. The full header is authenticated as associated data. A master password change uses a fresh salt.

Saves compare the current file digest to the previously opened version and sync a temporary encrypted file before replacement. Backups and archives remain separate files. There is no remote escrow, recovery service or rollback protection.

## Interface and secrets

Tao owns the desktop window. Wry hosts a private WebView2 with embedded HTML, CSS and JavaScript. The app computes the script hash for its content security policy. External navigation and new webview windows are blocked. The UI receives item summaries for listing and requests sensitive values when needed, including when opening an editor.

Nácar attempts to clear its own clipboard contents after 25 seconds or on lock. Avoid clipboard history, cloud clipboard and clipboard managers for sensitive data. The vault locks after the selected inactivity interval and responds to Windows session and power events. Keeping TOTP seeds next to passwords reduces separation between factors.

## Browser boundary

The extension uses [native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging). A bridge process exchanges length-prefixed messages with the desktop application through a local named pipe. Both ends check the expected peer executable path. The bridge checks both browser pipe endpoints and verifies a standard browser installation path and Windows signature. It uses cached trust only, without online revocation checks or a vendor certificate pin. The browser request includes the exact origin. The desktop requests approval and rechecks the chosen login against that origin. The extension rechecks the tab and document before filling. The [browser guide](browser.md) and [security policy](../SECURITY.md) describe the remaining risks.

The [KeePassXC browser service](https://github.com/keepassxreboot/keepassxc/blob/develop/src/browser/BrowserService.cpp) was a design reference. The protocols and vault formats are separate.
