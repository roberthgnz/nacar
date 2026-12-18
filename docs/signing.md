# Code signing policy

**Status** · Preparing for SignPath Foundation review. No certificate has been granted. Existing portable releases through 1.2.1 and 2.0.0-beta.4 are unsigned. They will not be replaced. Check the notes of each release before installing.

[Download Nácar for Windows x64](https://github.com/roberthgnz/nacar/releases) · [Privacy policy](privacy.md) · [Security reports](../SECURITY.md)

Nácar is a GPL-3.0-only local Windows password manager. It encrypts logins, cards and notes, generates passwords and TOTP codes, and offers opt-in browser autofill with desktop confirmation. The public edition ships without a hosted account service. Verify backups before updating.

## Who may sign

- [@roberthgnz](https://github.com/roberthgnz) is the independent maintainer, committer, reviewer and signing approver. External contributions require maintainer review. No automated account can approve a signing request.
- All participants with repository write or signing access must use MFA on GitHub and, when provisioned, SignPath. Review access before enrolling anyone. The sole maintainer can approve a release they initiated. This is not a two-person control.
- Attribution for releases approved and signed through the program only — Free code signing provided by [SignPath.io](https://signpath.io/), certificate by [SignPath Foundation](https://signpath.org/). The Foundation would be the certificate holder and can revoke it under its [terms](https://signpath.org/terms).

## What is eligible

Only the local Windows x64 edition of this repository, built from reviewed source on GitHub-hosted runners. The signing configuration names only `Nacar.exe`, `puente.exe` and their enclosing MSIX. The portable ZIP reuses the verified signed executables. No private Firebase configuration, external prebuilt apps, user-supplied packages or local signing keys are accepted.

Before approving, check the tag, commit, test run, build scripts, dependency changes, publisher, filenames and version against the proposed release. A human must approve each request in SignPath. Unexpected requests must be rejected. Suspend signing and notify SignPath if there is evidence of misuse. Report concerns privately using the security link above.

## Check a download

1. Compare the SHA-256 hash with the matching release checksum. For tagged builds with provenance, use `gh attestation verify FILE --repo roberthgnz/nacar --source-ref refs/tags/TAG --signer-workflow roberthgnz/nacar/.github/workflows/windows.yml`. Replace FILE and TAG.
2. For a signed release, use Windows file properties or Windows SDK `signtool verify /pa /all /tw /v FILE` on both extracted programs or the MSIX. Look for a trusted signature, expected publisher and timestamp. Never import a test certificate to run a download.
3. For Microsoft Store distribution use the Store listing and its publisher identity. Store packages follow a separate certification process.

See the [Windows release procedure](distribution.md) for deployment controls and recovery.
