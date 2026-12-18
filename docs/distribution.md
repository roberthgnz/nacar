# Windows distribution

The [Windows workflow](../.github/workflows/windows.yml) keeps verification, signing, validation, provenance and publication separate. Both external services default to off. Never repurpose an existing tag. Do not copy a signing key into GitHub.

## Local checks

From a clean Windows x64 checkout with Python 3.12, PowerShell 7, Windows SDK, Node 24 and the Rust prerequisites in the README, run these commands in order. Stop at any error.

```powershell
python scripts/check_source.py
node --test tests/*.test.cjs
python scripts/release.py
python scripts/test_distribution.py
./scripts/msix.ps1
./scripts/msix.ps1 -Channel store-test
```

The last commands verify the ZIP and use MakeAppx to package it. Neither registers an app nor modifies system trust. Development MSIX files and the Store test identity are for inspection only. Test updates with fictional data, including reconnecting the browser bridge when its install path changes. Remove any prior connector before switching channels. Do not install multiple variants against the same vault.

## GitHub controls

Keep the PR and Windows verify rule on main. Protect `v*` tags against moves and deletion and restrict creation to admins. Restrict both deployment environments below to these tags with maintainer review. Check MFA, commit ancestry and every workflow change before approving a deployment. Never approve a PR build or credentials for a fork.

### SignPath

1. After Foundation acceptance, connect only this repository to the [SignPath GitHub integration](https://docs.signpath.io/trusted-build-systems/github). Configure GitHub.com as the trusted builder. Limit the policy to this repository and release tags, require manual approval and timestamping. Load [the artifact configuration](../packaging/signpath.xml). Confirm nested MSIX signing with the provider. This consumes GitHub's ZIP wrapper containing exactly one file called `Nacar.msix`.
2. Set repository variables `SIGNPATH_PUBLISHER` to the exact certificate subject and `SIGNPATH_CERT_SHA256` to the 64 hex digits of the verified leaf certificate's SHA-256 fingerprint. Obtain both independently from SignPath. Review and update both upon renewal. Check MSIX update compatibility before changing a publisher.
3. In the **windows-signing** environment set variables `SIGNPATH_ORGANIZATION_ID`, `SIGNPATH_PROJECT_SLUG`, `SIGNPATH_POLICY_SLUG` and `SIGNPATH_CONFIG_SLUG`. Store the submit-only CI token as environment secret `SIGNPATH_API_TOKEN`. Do not grant approval to CI. Confirm test signing with the provider before enabling production.
4. Set the repository variable `SIGNPATH_ENABLED` to `true` only after onboarding and a successful provider test. Update versions, notices and release guidance first. Tag a tested commit matching Cargo as `vX.Y.Z` or `vX.Y.Z-beta.N`. Review the GitHub environment and SignPath request separately. Signing waits up to two hours. An approved and validated run automatically creates a GitHub release. Beta tags create prereleases. With signing off, tags generate unsigned CI artifacts and provenance only.
5. Check published downloads and timestamps independently. Never replace a failed signing result with an unsigned upload. On failure check the request status before retrying to avoid duplicate approvals. For suspected compromise disable the flag, revoke the token, pause signing, notify the provider and follow the security process. Reissue fixes under a new version.

## Microsoft Store

Use the [listing and certification notes](store.md). After reserving the name, copy Partner Center identity values into repository variables `STORE_IDENTITY_NAME`, `STORE_PUBLISHER`, `STORE_PUBLISHER_DISPLAY_NAME` and `STORE_DISPLAY_NAME`. These appear in the public package. Use the Windows workflow manually on the new protected tag with **package** to retrieve the `partner-center` artifact. Do not submit a test identity or an unpacked ZIP distribution. Verify the manifest and the Windows App Certification Kit results in an isolated test environment before submitting. Submit the first product in Partner Center and wait for certification.

For updates of the published free product, link a dedicated Entra application to Partner Center with the required [submission permissions](https://learn.microsoft.com/windows/apps/publish/msstore-dev-cli/github-actions). Configure a GitHub federated credential with issuer `https://token.actions.githubusercontent.com`, audience `api://AzureADTokenExchange` and the exact **microsoft-store** environment subject shown for this repository. Confirm the actual subject format for your repository, including immutable IDs where required. Restrict the credential to that environment. No client secret is needed.

Set `STORE_TENANT_ID`, `STORE_CLIENT_ID`, `STORE_SELLER_ID` and `STORE_PRODUCT_ID` as variables in **microsoft-store**. After a successful first submission, enable repository variable `STORE_UPDATES_ENABLED=true`. With no pending submission, choose **update** for a reviewed stable tag. Review the package and approve the environment only when ready to submit. This sends an actual update to Microsoft. Confirm the result in Partner Center. Do not edit API-created submissions in the portal. Beta tags cannot submit production updates.
