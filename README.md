# Nácar

A local password manager for Windows x64, written in Rust. Keep logins, private notes and cards in one encrypted file. Search it from the keyboard and approve browser autofill from the desktop.

**[Windows beta](https://github.com/roberthgnz/nacar/releases/tag/v2.0.0-beta.4) · [Stable release](https://github.com/roberthgnz/nacar/releases/latest) · [Guía en español](docs/es.md) · [Security model](SECURITY.md) · [Contributing](CONTRIBUTING.md)**

[Code signing policy](docs/signing.md) · [Privacy policy](docs/privacy.md) · [Windows packaging](docs/distribution.md)

![Nácar in dark mode with sample data, the folder tree, a sortable list and the selected login](docs/vault.png)

> [!WARNING]
> This version is **2.0.0-beta.4**. The beta is unsigned and has not had an independent security audit. Try it with fictional data, keep an independent backup and verify recovery before relying on it. There is no master password reset.

## Updating from beta.3

Back up the vault and check that you can restore it. Close Nácar, extract the complete ZIP into a new private folder, then open the new copy. If you use autofill, point the native connector and the unpacked extension at the new folder and reload your tabs. Beta.4 keeps the beta.3 file formats and TOTP settings. No USB key re-enrollment is needed for this update.

## Browser modes in this beta

In the extension options, choose **Use both managers** (default), **Use Nácar first**, or **Migration**. Use the field menu for masked accounts, Windows Hello unlock and deliberate desktop approval. Import CSV files with a conflict preview. See [browser setup and privacy](docs/browser.md).

## Windows access beta

Open **Settings → Access and passkeys** for session-only Windows Hello or a FIDO2 USB key with PRF. Quick mode accepts either the password or a verified key. Strict mode needs the password and one of two enrolled keys. The experimental website passkey provider needs a signed, installed MSIX and compatible Windows 11. The ZIP runs without provider registration.

**Make a verified encrypted backup first.** Both editions share the vault directory. USB enrollment or storing a first passkey changes the file format and prevents 1.2.1 from opening that file. [Access and recovery guide in Spanish](docs/acceso.md) · [Technical notes in English](docs/design.md).

## Get started

1. Download the Windows ZIP and `SHA256SUMS.txt` from the same release. Compare the digest of the downloaded archive with the one in the checksum file.
2. Extract **the entire folder** to a location writable only by your user. Run `Nacar.exe`. Install the [Microsoft Edge WebView2 Runtime](https://developer.microsoft.com/microsoft-edge/webview2/) if it is missing.
3. Choose English or Spanish with the globe button. Set a unique master passphrase of at least 14 characters.
4. Save an encrypted backup from **Settings**. Test restoration with sample data before importing real entries. Restoring replaces the current vault and archives its previous encrypted file.
5. For browser autofill, follow the [extension guide](docs/browser.md). The desktop vault works without the extension.

For v2.0.0-beta.4, use PowerShell in your download folder to check the file.

```powershell
Get-FileHash .\Nacar-v2.0.0-beta.4-windows-x64.zip -Algorithm SHA256
Get-Content .\SHA256SUMS.txt
```

Verify the GitHub build attestation using a recent GitHub CLI with `gh attestation verify Nacar-v2.0.0-beta.4-windows-x64.zip --repo roberthgnz/nacar --source-ref refs/tags/v2.0.0-beta.4`. This verifies the GitHub workflow origin. Windows Authenticode signing is separate.

The checksum compares file contents. Both files come from GitHub and neither is digitally signed.

## What's included

| Area | Features |
| --- | --- |
| Vault | Logins, cards, notes, favorites, nested folders, trash, five previous passwords per login |
| Desktop | Native Win32 menus, resizable panes, sortable table, quick access, command palette |
| Credentials | Password generator, local weak and reused password checks, six-digit TOTP with SHA-1 and a 30-second period |
| Browser | Optional Chromium extension for Chrome, Edge and Brave with exact HTTPS origin matching |
| Preferences | English and Spanish, system, light and dark themes, configurable idle lock |
| Migration | Chrome and Edge CSV import, encrypted backups and restore |

Press **Ctrl+K** for actions, **Ctrl+Alt+K** for quick access when available, and **Ctrl+L** to lock. The vault stays in `%LOCALAPPDATA%\Nacar\boveda.nacar` even if you move or remove the program. Only the language and theme settings are stored in `preferences.json` outside the vault.

The downloadable build runs locally without a service account, cloud sync or Google sign-in. Developers can [build the optional Google integration with their own Firebase project](docs/google.md). Linked vaults require the original project. Keep the application that created them.

## Build from source

Use Windows x64, modern stable Rust with the MSVC toolchain, Visual Studio Build Tools with **Desktop development with C++**, and the Windows SDK. The UI is embedded at compile time. No Node installation or Firebase configuration is needed for the default build.

```powershell
git clone https://github.com/roberthgnz/nacar.git
Set-Location nacar
git switch --detach v2.0.0-beta.4
cargo test --locked --release
cargo build --locked --release
```

For a complete portable ZIP with the browser bridge, extension, licenses and SHA-256 checksum, use Python 3.11+ and run `python scripts/release.py`. Output goes into `dist/`. See [development and release checks](CONTRIBUTING.md).

To package that ZIP without installing anything, run `.\scripts\msix.ps1` from Windows PowerShell with the Windows SDK installed. It calls MakeAppx, compares the payload, manifest and provider CLSID with the build, and writes versioned checksums. The beta package version is `1.99.0.4`, below the planned stable `2.0.0.0`. The development publisher is `CN=Nacar`. For a distribution build, supply `-Publisher` matching the actual signing certificate and follow [Microsoft's signing guidance](https://learn.microsoft.com/en-us/windows/msix/package/sign-msix-package-guide). Recompute checksums after signing. No signing material is included.

## Design and limits

Nácar uses Tao and Win32 for the window and desktop integration. Wry hosts the bundled UI in WebView2. The vault uses Argon2id and XChaCha20-Poly1305. [Packaging and cryptographic details](docs/design.md) describe what the app stores and what it cannot protect.

This project uses a custom vault format. It does not import KDBX files or provide cloud synchronization or system-wide auto-type. The browser approval flow took inspiration from [KeePassXC](https://github.com/keepassxreboot/keepassxc). Nácar is an independent implementation.

## License

[GNU General Public License version 3 only](LICENSE), SPDX `GPL-3.0-only`. Third-party components retain their own licenses. The public ZIP includes their license notices. See [third-party sources](licenses/README.md).
