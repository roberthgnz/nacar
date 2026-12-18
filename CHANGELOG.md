# Changelog

## 2.0.0-beta.4

- Keep the beta.3 vault formats, six-digit TOTP codes and 30-second time steps. Check the updated HMAC and SHA-1 implementation against RFC test vectors.
- Use Windows system randomness through rand 0.10. Cancel operations when randomness is unavailable, including Hello setup, FIDO2 challenges, passkey registration, browser approvals and CSV previews.
- Reject biased password samples and invalid P-256 scalars. Cover failed random draws and independent WebAuthn challenges in automated tests.
- Update Windows bindings and pin the same checkout, Node and Python actions as the stable branch. Extension and MSIX versions advance to 1.99.0.4.

## 2.0.0-beta.3

First public Windows prerelease of the 2.0 series. It includes the beta.1 and beta.2 changes listed below.

- Reject shifted CSV fields and duplicate header aliases. Keep ambiguous URLs out of autofill.
- Extend optional Hello confirmation to password comparisons during CSV preview and login saves.
- Bind native messaging peers to the Windows logon and terminal session. Require explicit field scope in the new browser protocol.
- Clear pending requests on protection changes. Require Windows session monitoring at startup and check visibility before revealing a secret.
- Show full account labels in desktop approval dialogs. Refresh the unpacked extension and reload open tabs when updating.

## 2.0.0-beta.2 (unreleased)

- Add three per-profile extension modes. Coexistence is the default. The primary mode requests optional control over save prompts. Migration pauses autofill and offers a local CSV walkthrough.
- Add a masked account picker with one-use handles, session-based Windows Hello, exact-document checks and mandatory desktop approval. Username-only steps receive no password.
- Let users start a new login or update one in the desktop editor from the browser. The extension never reads typed passwords.
- Preview imports and resolve ambiguous rows before the encrypted file changes. Conflicts are skipped until selected.

## 2.0.0-beta.1 (unreleased)

- Add Windows Hello quick unlock for the current session and optional confirmation for sensitive actions.
- Support verified FIDO2 USB PRF credentials for quick access or strict two-factor unlock with a backup key.
- Add an experimental Windows 11 passkey provider, encrypted ES256 credentials and unsigned MSIX packaging. Registration and website sign-in still need testing with a trusted package.
- Keep V1 and V2 for ordinary edits. USB enrollment and website passkeys use V3 or V4. [Back up before migration](docs/acceso.md).

## 1.2.1

First public Windows x64 release. The v1.2.0 tag was a review candidate. No Windows binaries were published for that tag.

- Validated vault fields and IDs before restore, reduced editor data and automatically masked revealed secrets.
- Added browser signature and install path checks, form submission policy tests and artifact provenance.
- Local encrypted vault, password generator, login history, TOTP, secure notes and cards.
- Native menus, quick access, command palette, nested folders and resizable panes.
- English and Spanish with light, dark and Windows system themes.
- Optional browser autofill using a bundled, unpacked Chromium extension.
- CSV import and encrypted backup and restore.
- Optional Google sign-in behind the `google` Cargo feature. The prebuilt ZIP has no Firebase configuration.

The binaries are unsigned. The custom vault format and application have not had an independent security audit.
