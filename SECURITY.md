# Security policy

## Reporting a vulnerability

Use [GitHub private vulnerability reporting](https://github.com/roberthgnz/nacar/security/advisories/new). Please do not disclose security-sensitive details in public issues or pull requests. If the private form is unavailable, open a public issue requesting a private channel without any technical details.

Include the version or commit, operating system, affected component, expected behavior, observed impact and a minimal reproduction with synthetic data. Never attach a real vault, password, recovery code, TOTP secret, token, exported CSV or personal screenshot.

The latest public Windows release and current main branch are the focus for fixes. No independent audit or guaranteed response time is claimed.

## Scope and trust boundaries

- **At rest.** A master passphrase protects an encrypted local file. Anyone with a copy can try guesses offline. A compromised device, malicious local user process, keylogger or screen capture can expose secrets while in use.
- **While unlocked.** The application holds the decrypted vault and derived key in memory. Rust clears selected buffers. WebView2, clipboard managers, crash dumps, paging and other applications can retain copies. Automatic clipboard clearing is best effort.
- **Browser.** The extension has broad access to HTTPS pages to find login fields. Inspect the desktop origin prompt every time. A compromised site, browser profile or extension can capture credentials. Local process path checks and an extension ID do not establish cryptographic trust.
- **Recovery.** Old copies still open with their old password. The app cannot detect rollback of the entire file. A lost master password cannot be reset. A CSV export from another manager is plaintext.
- **Optional Google builds.** A Google login is a check enforced by the application. It contributes no key material. Anyone who knows the master password can decrypt a copy independently. See [Google build notes](docs/google.md).
- **Distribution.** The Windows ZIP is unsigned. Verify the GitHub build attestation, compare the SHA-256 digest and review the source at the matching tag. A checksum stored alongside an archive does not protect against compromise of the publisher's account.

Do not use the first public build as your only copy of critical credentials. See [the design notes](docs/design.md) for additional details.
