# Optional Google sign-in

The public release and default Cargo build have no Firebase configuration. The optional provider requires your own Firebase project, network access and a separately built web bundle. Never distribute another person's Firebase settings.

## Configure a development build

1. Register a web app in your Firebase project. In [Firebase Authentication](https://firebase.google.com/docs/auth/web/google-signin), enable Google sign-in and authorize the loopback host `127.0.0.1`. Review consent, account access, quotas and [Firebase API key restrictions](https://firebase.google.com/docs/projects/api-keys). The app uses the Identity Toolkit and Secure Token APIs.
2. Copy `firebase.example.json` to `firebase.local.json` at the repository root. Replace the four example values with the corresponding **public web app** settings. Use the default `<projectId>.firebaseapp.com` auth domain. Build-time validation rejects unknown fields. Never include a service account, private key, OAuth client secret, refresh token or password.
3. Build the client SDK with Node.js 24.12 or later and npm, then compile the Rust feature.

```powershell
Set-Location google-ui
npm ci --ignore-scripts
node build.cjs
Set-Location ..
cargo test --locked --release --features google
cargo build --locked --release --features google
```

The example configuration is suitable for offline tests only. Keep the executable from your configured build separate from the local edition. Running the local release script builds the default edition again. The ignored config and bundled JavaScript must stay out of version control. The four public settings are embedded in a Google-enabled executable and are readable by its users.

## Before linking

Save an encrypted, unlinked backup. A linked vault requires the original project and account. Losing provider access can prevent normal unlocking. To return to the local edition, open the linked vault in its original build, unlink in Settings using the master password and make a fresh backup. Older linked backups still require that provider.

The desktop opens a temporary loopback page in the system browser. The browser uses in-memory Firebase Auth persistence. A random state value and exact origin check protect the callback. The app calls [accounts:lookup](https://firebase.google.com/docs/reference/rest/auth#section-get-account-info) and cross-checks the identity, project, time, sign-in provider and verified email. Newly linked vaults store the project ID with the UID in the encrypted data. Legacy linked vaults without an embedded project ID must be unlinked using their original app before migration. This build refuses ambiguous legacy bindings.

The provider can receive sign-in metadata, including IP and account identifiers. The sign-in flow does not send the vault or master password. This check is enforced by the desktop app and does not change the encryption key. The local-only build omits the provider and browser bundle.

The ignored `browser_oauth` smoke test is optional. It requires a working development project, a clean Chromium installation and Playwright for Node. Set `NACAR_TEST_RUNNER` to the absolute path of `google-ui/provider-test.cjs` and `NACAR_TEST_CHROME` to the test browser. Run `cargo test --locked --release --features google --bin nacar browser_oauth -- --ignored`. It stops before entering credentials.
