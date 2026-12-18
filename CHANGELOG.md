# Changelog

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
