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
node --test tests/form-policy.test.cjs
```

The optional [Google build](docs/google.md) uses a separate Cargo feature. Never commit your local web settings or generated bundle. Keep Rust and npm lockfiles current when changing dependencies.

## Changes

- Use a focused branch, add tests for behavior changes and explain migration implications for stored data.
- Keep the default build independent of network services. Document new permissions or external requests.
- Translate interface strings in `ui/en.json` and both extension catalogs where applicable. Never look up user data in the translation table.
- Check keyboard navigation, lock and restore flows, English and Spanish, and light and dark modes. Verify system theme behavior.
- For autofill, test an approved origin and a similar but different host with fictional accounts.
- Review your staged diff for secrets, screenshots and personal paths before pushing.

By submitting contributions you agree to license them under the project's GPL-3.0-only terms.

## Release checklist

1. Update Cargo.toml, Cargo.lock, extension/manifest.json, the in-app version and changelog together. Review new dependencies and licenses.
2. Run `python scripts/check_source.py` and `python scripts/release.py` from a clean checkout. The latter runs formatting, lint, tests and a local-only release build, remaps developer paths and assembles an explicit file list in `dist/`.
3. Extract the ZIP and use a disposable profile to test creation, lock, unlock, edit, encrypted backup, restore, quick access and extension approval. Review the license notices and confirm the default binary contains no provider configuration.
4. Tag the exact tested commit. Download the tagged Windows workflow artifact, verify its attestation and test it before uploading its unchanged ZIP and `SHA256SUMS.txt` together. Document any unsigned binaries and known limitations.
5. Download the published artifacts independently, verify the hash and confirm that the tag resolves to the intended commit.
