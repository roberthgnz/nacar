# Browser autofill

The optional Manifest V3 extension runs in the top-level document of HTTPS pages. It can read and modify those pages. Only install it from a copy you trust.

1. Keep `Nacar.exe`, `puente.exe` and the `extension` folder together. Open Nácar, unlock and choose **Browser → Enable Windows connector**.
2. Open `chrome://extensions`, `edge://extensions` or `brave://extensions`. Enable Developer mode, select **Load unpacked**, then choose the `extension` folder. This is a manually installed extension.
3. Reload an HTTPS login page. Focus a login field and click Nácar, use the toolbar action, or press **Alt+Shift+K** if available.
4. Read the origin displayed in the desktop app. Confirm only the expected site and account. A site with access to the filled field can read the value. The extension does not submit the form.

Use a signed, standard Windows installation of Chrome, Edge or Brave. The bridge checks the executable location and asks Windows to verify its signature using cached trust information. Portable and unsigned browsers are unsupported. For a form, the extension requires explicit POST and matching same-origin destinations, including submit button overrides. Script-only inputs have no native form action. A site can always read its own inputs.

A saved URL for `https://www.facebook.com` does not match `https://facebook.com`. Add both only when you trust both. Matching uses scheme, host and effective port. Paths are not security boundaries. Frames, registration fields and forms known to send to another origin are excluded. Some sites use custom controls and may require manual copying.

## Per-profile modes

Right-click the extension icon and choose **Options**. You can also use **Nácar preferences** in the field menu. This selection is local to the browser profile. It does not change the vault format.

- **Use both managers** is the default. The browser keeps its own settings. Press the Nácar button to request suggestions.
- **Use Nácar first** asks for the optional [Chrome privacy permission](https://developer.chrome.com/docs/extensions/reference/api/privacy). It sets only `passwordSavingEnabled` to false. Browser suggestions can still appear. A trusted edit in a password field shows a save invitation. Choose a new or existing account in the desktop app and enter or generate the password there. The extension never captures the typed password. Switching modes releases the override so the previous browser choice takes effect. If a browser policy blocks control, resolve the warning in extension options.
- **Migration** pauses the extension's autofill and shows a CSV walkthrough. Select another mode after you finish. The connector can open the desktop wizard. Without a connector, open **Browser → Migrate passwords** directly in Nácar.

Use the [official Google Password Manager export](https://support.google.com/chrome/answer/13068232?hl=en) and keep its plaintext CSV out of synced folders. Review every proposed change. Use a single header for each field and the same column count in every row. If you enabled extra Hello confirmations, the preview and the import each require one. Exact duplicates are skipped. Conflicts default to skip. You may add a separate entry or replace only the password of an unambiguous single-site account. The update retains the existing notes, TOTP, folders and password history. A batch supports up to 10,000 rows and 32 MiB. Verify the import and remove the plaintext file. CSV transfer does not include passkeys or ongoing synchronization.

## Account picker and Windows Hello

When you request accounts, the extension sends the HTTPS origin and a document identifier to the desktop. It displays up to twelve masked usernames in a closed shadow root. The page can spoof an overlay, so always verify the full origin and account in the separate desktop window. The desktop validates the selection with a one-use handle that expires after 30 seconds. A new menu supersedes the last one. Use the arrow keys, Enter and Escape to navigate. Username-only steps receive only the username.

To use Hello, first enable it in **Settings → Access and passkeys** for the session, then lock with **Ctrl+L**. Choose **Unlock with Windows Hello** in the field menu. Confirm in Windows, select an account and approve in the desktop app. Google-linked vaults go through the desktop account check. Strict USB mode cannot use Hello to unlock. A website never needs your master password, PIN or biometric data. The website can read credentials you choose to fill.

## Maintenance

The connector is registered for the current Windows user, using the native messaging host name `local.nacar.assistant`. Its manifest is generated next to the executable. Developer builds and installed copies can share that registration. Avoid enabling multiple copies.

Before moving or removing the program, return to **Use both managers**, disable the connector in Nácar and remove the extension in the browser. After an update, enable the new Windows connector, reload the unpacked extension from the new folder and then refresh already open tabs. The desktop, relay and browser must share the same Windows logon and terminal session. The extension follows browser language and color preferences.
