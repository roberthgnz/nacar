# Security policy

## Reporting a vulnerability

Use [GitHub private vulnerability reporting](https://github.com/roberthgnz/nacar/security/advisories/new). Please do not disclose security-sensitive details in public issues or pull requests. If the private form is unavailable, open a public issue requesting a private channel without any technical details.

Include the version or commit, operating system, affected component, expected behavior, observed impact and a minimal reproduction with synthetic data. Never attach a real vault, password, recovery code, TOTP secret, token, exported CSV or personal screenshot.

The latest public Windows release and current main branch are the focus for fixes. No independent audit or guaranteed response time is claimed.

## Scope and trust boundaries

- **At rest.** By default the master passphrase protects an encrypted local file. Anyone with a password-only or quick-mode copy can test guesses offline. Strict USB mode requires additional key material. A compromised device, malicious local user process, keylogger or screen capture can expose secrets while in use.
- **While unlocked.** The application holds the decrypted vault and derived key in memory. Rust clears selected buffers. WebView2, clipboard managers, crash dumps, paging and other applications can retain copies. Automatic clipboard clearing is best effort.
- **Browser.** The extension has broad access to HTTPS pages to find login fields. Inspect the desktop origin prompt every time. A compromised site, browser profile or extension can capture credentials. Local process path checks and an extension ID do not establish cryptographic trust.
- **Windows access beta.** Hello is an optional shortcut within one session. USB quick mode adds an alternative unlock route. Strict mode requires the password and one of two enrolled keys. A malicious or cloned authenticator is outside the trust model. Old backups can bypass new requirements for the data in those backups.
- **Passkeys.** Windows receives public account metadata when the provider is registered. Backups contain encrypted website signing keys. Revoking a credential at the site is essential. The COM integration still needs end-to-end testing in a trusted, installed build.
- **Browser modes.** Coexistence leaves browser preferences alone. The extension stores the mode per profile, requests privacy access only for the primary mode and uses it to suppress browser save prompts. A closed shadow root is not a trusted security surface. Masked usernames and account counts can reveal information. Verify the origin and complete the final approval in the desktop app. A successful Hello prompt unlocks the vault for this session, even if you subsequently cancel autofill.
- **Migration.** CSV files contain plaintext secrets. Use a private, unsynced location, check the selected rows, verify the import and remove the CSV. Importing does not revoke or synchronize the source credentials.
- **Recovery.** Old copies retain their original protection. The app cannot detect rollback of the entire file. A lost master password cannot be reset. A CSV export from another manager is plaintext.
- **Optional Google builds.** A Google login is a check enforced by the application. It contributes no key material. Anyone with the required decryption factors can decrypt a copy independently. See [Google build notes](docs/google.md).
- **Distribution.** The Windows ZIP is unsigned. For a tagged public build verify the GitHub build attestation, compare the SHA-256 digest and review the source at the matching tag. A checksum stored alongside an archive does not protect against compromise of the publisher's account.

Do not use a beta build as your only copy of critical credentials. See [the design notes](docs/design.md) for additional details.
