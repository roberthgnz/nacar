# Architecture and data handling

| Location | Responsibility |
| --- | --- |
| `src/main.rs`, `src/desktop.rs`, `src/win.rs` | Event loop, IPC commands, window modes, native menus and clipboard |
| `src/vault.rs` | Vault format, encryption, validation, import, TOTP and password generation |
| `src/hello.rs`, `src/usb.rs`, `src/vault/protection.rs` | Windows Hello sessions, WebAuthn PRF, authenticated key slots |
| `src/passkey.rs`, `src/passkey/` | ES256 credentials, Windows WebAuthn codecs, plugin APIs and COM activation |
| `src/preferences.rs`, `ui/` | Typed local preferences, embedded resources and English catalog |
| `src/bridge.rs`, `src/bin/puente.rs`, `extension/` | Windows named pipe, browser native messaging and HTTPS content script |
| `src/google.rs`, `src/google/provider.rs`, `google-ui/` | Owner binding and optional Firebase Authentication |

## Local file

The vault path is `%LOCALAPPDATA%\Nacar\boveda.nacar`. The app uses a session lock in this directory. The encrypted JSON contains entries, notes, folders, history, trash and the idle timeout. Language and theme are separate, non-secret preferences. WebView2 may create runtime profile files under the data directory.

The file is limited to 32 MiB. In the original format its authenticated header contains an eight-byte format marker, a 16-byte salt and a 24-byte nonce. The final 16 bytes are the authentication tag. Version 1 is local. Version 2 indicates a Google-linked vault, with the owner information inside the encrypted content.

The master passphrase is encoded as UTF-8. [Argon2id](https://www.rfc-editor.org/rfc/rfc9106.html#section-7.4) version 1.3 derives 32 bytes with 64 MiB of memory, three passes and four lanes. [XChaCha20-Poly1305](https://docs.rs/chacha20poly1305/) uses a new nonce on each save. The full header is authenticated as associated data. A master password change uses a fresh salt.

Saves compare the current file digest to the previously opened version and sync a temporary encrypted file before replacement. Backups and archives remain separate files. There is no remote escrow, recovery service or rollback protection.

## Access and passkeys in 2.0.0-beta.3

Back up the existing vault before testing. Both builds use the same local data path. Opening a vault does not migrate it. Ordinary edits preserve V1 or V2 until USB enrollment or the first stored passkey. Older readers cannot open V3 or V4. Keep a working copy of the old application and the corresponding encrypted backup. A legacy Google binding without a project ID must be removed with the original build before migration.

### Windows Hello

Settings → Access and passkeys → Windows Hello requires the master password. The Microsoft Passport key storage provider maintains a per-user RSA-2048 key. Only an internal random session secret is wrapped with RSAES-PKCS1-v1_5. The provider does not accept ciphertext supplied by the UI or from disk. XChaCha20-Poly1305 protects the vault key in memory with the envelope as associated data. A Hello gesture is requested on each unwrap. A soft lock records the current file digest. Unlock checks that digest, authenticates the file and checks the owner.

The session ends on exit, after eight hours, on restore or when credentials, account or protection change. Expiry locks the vault. Optional additional prompts cover opening the editor, saving logins, showing or copying passwords, history or notes, browser fill, CSV preview, import and backup. The preview and password reuse indicators can reveal equality with a stored password. Usernames and TOTP codes remain available while unlocked. A session is never a recovery mechanism.

### USB protection

V3 is local and V4 is Google-linked. Between the salt and the nonce the authenticated header adds a little-endian u32 length and up to 16 KiB of JSON. It exposes the policy, credential IDs, slot nonces and wrapped keys. Passkeys without USB keep the original Argon2id key derivation. With USB a fresh random 32-byte data key encrypts the payload. HKDF-SHA256 derives separate wrapping keys from Argon2id output, the USB PRF result or both, with a policy and credential context. Each slot uses XChaCha20-Poly1305 with its own nonce. A change of policy rotates the salt and data key, checks the new ciphertext and replaces the file only after rechecking the original.

Quick mode accepts the password or a single verified USB credential. Strict mode has two slots, each requiring both the password and one enrolled key. It disables Hello unlock. Windows must report USB transport, user presence and verification, the expected RP hash and credential, and a nonzero 32-byte PRF result. Enrollment verifies each credential twice and excludes the first ID when requesting a backup. Use two separate physical keys. The plugin cannot prove the hardware provenance of an authenticator. Losing both keys or the password in strict mode loses access.

Resident credentials for `vault.nacar.invalid` can remain after a cancelled attempt. Re-enroll when changing the password or replacing keys. Previously encrypted copies retain their original unlock requirements. Keep the corresponding credentials until those copies are retired.

### Website passkeys

The experimental provider uses the [Windows WebAuthn plugin APIs](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/passkeymanager/). A packaged COM server serializes requests, verifies Windows signatures, checks the exact RP and credential lists, and prompts for approval and transaction-specific Windows verification. It supports ES256 with no attestation, a zero signature counter and backup-eligible credentials. Encrypted backups can contain private signing keys. The browser and Windows are trusted to validate web origins and the site must verify the challenge and assertion. Remove credentials at the site as well as in the vault to revoke access.

Registration shares account names, RP IDs and identifiers with the Windows suggestion cache. Refresh that cache manually from settings after restores or portable edits. A cache failure after a successful operation does not roll back the vault. The portable ZIP cannot register the provider. The unsigned MSIX is a packaging artifact. End-to-end testing with a trusted package, a spare Windows profile and a test site remains necessary.

## Interface and secrets

Tao owns the desktop window. Wry hosts a private WebView2 with embedded HTML, CSS and JavaScript. The app computes the script hash for its content security policy. External navigation and new webview windows are blocked. The UI receives item summaries for listing and requests sensitive values when needed, including when opening an editor.

Nácar attempts to clear its own clipboard contents after 25 seconds or on lock. Avoid clipboard history, cloud clipboard and clipboard managers for sensitive data. The vault locks after the selected inactivity interval and responds to Windows session and power events. The app requires successful registration of the window hook and session notifications before opening a vault. Keeping TOTP seeds next to passwords reduces separation between factors.

## Browser boundary

The extension uses [native messaging](https://developer.chrome.com/docs/extensions/develop/concepts/native-messaging). A bridge process exchanges length-prefixed messages with the desktop application through a local named pipe. Both ends check the expected peer executable path, Windows logon authentication ID and terminal session. The pipe name is scoped to the installation and logon. The bridge checks both browser pipe endpoints and verifies a standard browser installation path and Windows signature. It uses cached trust only, without online revocation checks or a vendor certificate pin. The browser request includes the exact origin. The desktop requests approval and rechecks the chosen login against that origin. The extension rechecks the tab and document before filling. The [browser guide](browser.md) and the security policy in the source distribution (`SECURITY.md`) describe the remaining risks.

The [KeePassXC browser service](https://github.com/keepassxreboot/keepassxc/blob/develop/src/browser/BrowserService.cpp) was a design reference. The protocols and vault formats are separate.
