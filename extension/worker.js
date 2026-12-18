"use strict";
const nativeErrors = new Map([
  ["Cancelado", "canceled"],
  ["Navegador sin verificar.", "verificationFailed"],
  ["Abre la app de escritorio de Nácar e inténtalo de nuevo.", "openApp"],
  [
    "Activa la integración de Nácar y cierra las solicitudes anteriores.",
    "enableConnector",
  ],
]);
// Credentials are returned to this exact requesting document, never broadcast to a tab.
chrome.runtime.onMessage.addListener((message, sender, answer) => {
  if (
    message?.action !== "choose" ||
    sender.id !== chrome.runtime.id ||
    sender.frameId !== 0 ||
    !sender.tab?.active ||
    !sender.documentId ||
    sender.documentLifecycle !== "active"
  )
    return;
  (async () => {
    const origin = new URL(sender.url).origin;
    if (
      !origin.startsWith("https://") ||
      origin !== sender.origin ||
      new URL(sender.tab.url).origin !== origin
    )
      return { error: chrome.i18n.getMessage("originChanged") };
    const result = await chrome.runtime.sendNativeMessage(
      "local.nacar.assistant",
      { origin },
    );
    if (result?.error) {
      const key = nativeErrors.get(result.error) || "checkConnector";
      return { error: chrome.i18n.getMessage(key) };
    }
    const tab = await chrome.tabs.get(sender.tab.id);
    if (
      !tab.active ||
      (tab.url && new URL(tab.url).origin !== origin) ||
      result?.origin !== origin
    )
      return { error: chrome.i18n.getMessage("pageChanged") };
    return result;
  })().then(answer, () =>
    answer({ error: chrome.i18n.getMessage("checkConnector") }),
  );
  return true;
});
chrome.action.onClicked.addListener(async (tab) => {
  try {
    await chrome.tabs.sendMessage(tab.id, { action: "show" }, { frameId: 0 });
  } catch {
    await chrome.action.setBadgeBackgroundColor({
      tabId: tab.id,
      color: "#ad5020",
    });
    await chrome.action.setBadgeText({ tabId: tab.id, text: "!" });
    await chrome.action.setTitle({
      tabId: tab.id,
      title: chrome.i18n.getMessage("loadHttps"),
    });
    setTimeout(
      () =>
        chrome.action.setBadgeText({ tabId: tab.id, text: "" }).catch(() => {}),
      3500,
    );
  }
});
