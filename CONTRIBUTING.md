# Contributing to Nácar

English and Spanish are welcome. Use issues for reproducible bugs and design proposals. Use the [private reporting channel](SECURITY.md) for security issues. Only share synthetic data.

## Development

Use Windows x64, stable Rust MSVC with rustfmt and Clippy, Visual Studio C++ Build Tools, a Windows SDK and Microsoft Edge WebView2 Runtime. Python 3.11+ is needed for packaging and source checks. Use Node.js 24 for extension tests. Use a disposable Windows profile or VM for testing. A development build can access the same vault path and browser registration as an installed copy.

```powershell
cargo fmt --check
cargo clippy --locked --release --all-targets -- -D warnings
cargo test --release --locked
cargo build --release --locked
python scripts/check_source.py
node --test tests/*.test.cjs
```

The optional [Google build](docs/google.md) uses a separate Cargo feature. Never commit your local web settings or generated bundle. Keep Rust and npm lockfiles current when changing dependencies.

## Windows access checks

The standard tests skip physical enrollment. Use a disposable profile and a dedicated test key only with their owner's consent. The following two commands are interactive. Run them separately.

```powershell
cargo test --locked --release hello::tests::interactive_session -- --ignored --exact
cargo test --locked --release usb::tests::interactive_usb -- --ignored --exact
```

The first command can create or reuse the user's persistent Passport KSP key for Nácar. The second writes a resident `Nacar-test` credential for `vault.nacar.invalid` to the USB key and uses a temporary synthetic vault. Enter PINs only in Windows. Never reset a security key to remove a test credential.

Before broad distribution, use synthetic vaults to verify the following flows.

- Open a 1.2.1 file, compare its bytes, edit an ordinary favorite and check the change with 1.2.1. Test the first USB enrollment and first passkey on separate copies. Check that the older reader refuses the new formats.
- Test cancellation, idle expiry, session lock and a restart with Hello enabled. Verify the prompt when revealing a password and when approving browser autofill.
- Enroll two distinct PRF keys for strict mode. Check each separately, cancel enrollment of the backup, reject a duplicate and test restoration after a password change.
- After `python scripts/release.py`, use `.\scripts\msix.ps1` for offline package validation. Test provider registration only in a dedicated environment with a properly signed package. Check creation, sign-in, cancellation, wrong RP and account filtering, cache refresh, deletion and deregistration. Keep a second way to access the test account.

## Changes

- Use a focused branch, add tests for behavior changes and explain migration implications for stored data.
- Keep the default build independent of network services. Document new permissions or external requests.
- Translate interface strings in `ui/en.json` and both extension catalogs where applicable. Never look up user data in the translation table.
- Check keyboard navigation, lock and restore flows, English and Spanish, and light and dark modes. Verify system theme behavior.
- For autofill, test an approved origin and a similar but different host with fictional accounts.
- Review your staged diff for secrets, screenshots and personal paths before pushing.

By submitting contributions you agree to license them under the project's GPL-3.0-only terms.

## Release checklist

1. Update Cargo.toml, Cargo.lock, both extension version fields, the MSIX identity version, the portable guide and changelog together. Review new dependencies and licenses.
2. Run `python scripts/check_source.py` and `python scripts/release.py` from a clean checkout. The latter runs formatting, lint, tests and a local-only release build, remaps developer paths and assembles an explicit file list in `dist/`.
3. Extract the ZIP and use a disposable profile to test creation, lock, unlock, edit, encrypted backup, restore, quick access and extension approval. Review the license notices and confirm the default binary contains no provider configuration.
4. Tag the exact tested commit. Download the tagged Windows workflow artifact, verify its attestation and test it before uploading its unchanged ZIP and `SHA256SUMS.txt` together. Document any unsigned binaries and known limitations.
5. Download the published artifacts independently, verify the hash and confirm that the tag resolves to the intended commit.
