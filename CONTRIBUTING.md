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

1. Update Cargo.toml, Cargo.lock, extension metadata, MSIX identity, in-app version, portable guide and changelog together. Review new dependencies and licenses.
2. Follow the [distribution procedure](docs/distribution.md) and [code signing policy](docs/signing.md). Check the public build for private paths, credentials and provider configuration.
3. Exercise lock, recovery, origin checks, connector disconnection and upgrades in an isolated profile with fictional data. Keep interactive hardware checks separate.
4. Tag the exact reviewed commit. Review the build, inputs and target channel before approving signing. Never reuse version tags.
5. Verify the published downloads, provenance, checksums and signing status independently.
