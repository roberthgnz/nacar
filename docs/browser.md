# Browser autofill

The optional Manifest V3 extension runs in the top-level document of HTTPS pages. It can read and modify those pages. Only install it from a copy you trust.

1. Keep `Nacar.exe`, `puente.exe` and the `extension` folder together. Open Nácar, unlock and choose **Browser → Enable Windows connector**.
2. Open `chrome://extensions`, `edge://extensions` or `brave://extensions`. Enable Developer mode, select **Load unpacked**, then choose the `extension` folder. This is a manually installed extension.
3. Reload an HTTPS login page. Focus a login field and click Nácar, use the toolbar action, or press **Alt+Shift+K** if available.
4. Read the origin displayed in the desktop app. Confirm only the expected site and account. A site with access to the filled field can read the value. The extension does not submit the form.

A saved URL for `https://www.facebook.com` does not match `https://facebook.com`. Add both only when you trust both. Matching uses scheme, host and effective port. Paths are not security boundaries. Frames, registration fields and forms known to send to another origin are excluded. Some sites use custom controls and may require manual copying.

## Maintenance

The connector is registered for the current Windows user, using the native messaging host name `local.nacar.assistant`. Its manifest is generated next to the executable. Developer builds and installed copies can share that registration. Avoid enabling multiple copies.

Before moving or removing the program, disable the connector in Nácar and remove the extension in the browser. After an update, reload the unpacked extension and then refresh already open tabs. The extension follows browser language and color preferences.
