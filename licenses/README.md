# Third-party notices

Nácar's original code is released under [GPL-3.0-only](../LICENSE). The build uses the dependency versions in [Cargo.lock](../Cargo.lock). The portable packaging script collects license and notice files from the Windows dependency graph and includes them in `THIRD_PARTY_NOTICES.txt`.

- [webview2-rs](https://github.com/wravery/webview2-rs/blob/main/LICENSE) provides the Rust WebView2 bindings. The upstream MIT license is included here because it is absent from the crate archives.
- The [Microsoft WebView2 SDK 1.0.3800.47](https://www.nuget.org/packages/Microsoft.Web.WebView2/1.0.3800.47) supplies the Windows loader. Its LICENSE and NOTICE files are included here. The runtime itself is supplied separately by Microsoft.
- The optional Firebase web build uses [Firebase JS SDK](https://github.com/firebase/firebase-js-sdk) and [esbuild](https://github.com/evanw/esbuild). The local portable release omits the generated JavaScript bundle. If you distribute a custom build, review the licenses in the npm dependency tree and provide the applicable notices.

Product and website names belong to their respective owners. Their use in documentation or example entries does not imply endorsement.
