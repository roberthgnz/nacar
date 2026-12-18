"use strict";
importScripts("modes.js");
const t = (key) => chrome.i18n.getMessage(key);
const failure = (key) => ({ error: t(key) });
const nativeErrors = new Map([
  ["Cancelado", "canceled"],
  ["Navegador sin verificar.", "verificationFailed"],
  ["Abre la app de escritorio de Nácar e inténtalo de nuevo.", "openApp"],
  [
    "Activa la integración de Nácar y cierra las solicitudes anteriores.",
    "enableConnector",
  ],
]);
chrome.storage.local
  .setAccessLevel({ accessLevel: "TRUSTED_CONTEXTS" })
  .catch(() => {});
const actions = [
  "mode",
  "settings",
  "list",
  "hello",
  "choose",
  "pick",
  "manage",
];
function context(sender) {
  if (
    sender.id !== chrome.runtime.id ||
    sender.frameId !== 0 ||
    !sender.tab?.active ||
    !Number.isInteger(sender.tab.id) ||
    !sender.documentId ||
    sender.documentLifecycle !== "active"
  )
    return null;
  try {
    const url = new URL(sender.url);
    if (
      url.protocol !== "https:" ||
      url.username ||
      url.password ||
      url.origin !== sender.origin ||
      (sender.tab.url && new URL(sender.tab.url).origin !== url.origin)
    )
      return null;
    return url.origin;
  } catch {
    return null;
  }
}
// A site change, hidden document, form substitution, or closed picker invalidates the response.
async function current(sender, site, nonce) {
  const tab = await chrome.tabs.get(sender.tab.id);
  if (
    !tab.active ||
    tab.discarded ||
    tab.pendingUrl ||
    (tab.url && new URL(tab.url).origin !== site)
  )
    return false;
  const reply = await chrome.tabs.sendMessage(
    tab.id,
    { action: "probe", nonce },
    { documentId: sender.documentId, frameId: 0 },
  );
  return reply?.valid === true;
}
async function request(m, sender, site) {
  const op = m.action;
  if (op === "settings") {
    await chrome.runtime.openOptionsPage();
    return { opened: true };
  }
  const mode = await nacarModes.current();
  if (op === "mode") return { mode };
  if (
    mode === "migrate" ||
    typeof m.usernameOnly !== "boolean" ||
    typeof m.nonce !== "string" ||
    !/^[a-f0-9-]{36}$/.test(m.nonce) ||
    !(await current(sender, site, m.nonce))
  )
    return failure("pageChanged");
  const wire = {
    op,
    site,
    document: sender.documentId,
    username_only: m.usernameOnly,
  };
  if (op === "hello" || op === "pick") {
    if (typeof m.code !== "string" || !/^[a-f0-9]{32}$/.test(m.code))
      return failure("canceled");
    wire.code = m.code;
  }
  const res = await chrome.runtime.sendNativeMessage(
    "local.nacar.assistant",
    wire,
  );
  if (res?.error)
    return failure(nativeErrors.get(res.error) || "checkConnector");
  if (
    res?.origin !== site ||
    mode !== (await nacarModes.current()) ||
    !(await current(sender, site, m.nonce))
  )
    return failure("pageChanged");
  if (op === "list" || op === "hello") {
    if (res.locked === true)
      return { origin: site, locked: true, hello: res.hello };
    if (!Array.isArray(res.accounts) || res.accounts.length > 12)
      return failure("checkConnector");
    return {
      origin: site,
      accounts: res.accounts.map(({ code, label }) => ({ code, label })),
      more: res.more === true,
    };
  }
  if (op === "manage")
    return res.opened === true ? { origin: site, opened: true } : failure("checkConnector");
  if (
    typeof res.user !== "string" ||
    (!wire.username_only && typeof res.password !== "string")
  )
    return failure("checkConnector");
  return wire.username_only
    ? { origin: site, user: res.user }
    : { origin: site, user: res.user, password: res.password };
}
chrome.runtime.onMessage.addListener((message, sender, answer) => {
  const site = context(sender);
  if (!site || !actions.includes(message?.action)) return;
  request(message, sender, site).then(answer, () =>
    answer(failure("checkConnector")),
  );
  return true;
});
chrome.action.onClicked.addListener(async (tab) => {
  try {
    if ((await nacarModes.current()) === "migrate")
      return await chrome.runtime.openOptionsPage();
    await chrome.tabs.sendMessage(tab.id, { action: "show" }, { frameId: 0 });
    await chrome.action.setBadgeText({ tabId: tab.id, text: "" });
  } catch {
    await chrome.runtime.openOptionsPage();
  }
});

// Invalidate visible menus on mode changes. There is no data in this notification.
chrome.storage.onChanged.addListener(async (changes, area) => {
  if (area !== "local" || !changes.mode) return;
  for (const tab of await chrome.tabs.query({})) {
    if (Number.isInteger(tab.id))
      chrome.tabs
        .sendMessage(tab.id, { action: "reset" }, { frameId: 0 })
        .catch(() => {});
  }
});
