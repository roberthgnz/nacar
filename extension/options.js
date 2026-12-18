"use strict";
const t = (key) => chrome.i18n.getMessage(key);
const $ = (s) => document.querySelector(s);
document.documentElement.lang = chrome.i18n.getUILanguage();
document.title = "Nácar · " + t("settings");
document.querySelectorAll("[data-i]").forEach((el) => {
  el.textContent = t(el.dataset.i);
});
const buttons = [...document.querySelectorAll("[data-mode]")];
async function render() {
  const mode = await nacarModes.current();
  for (const b of buttons)
    b.setAttribute("aria-pressed", String(mode === b.dataset.mode));
  $("#guide").hidden = mode !== "migrate";
  if (
    (await chrome.storage.local.get("mode")).mode === "primary" &&
    mode !== "primary"
  )
    $("#status").textContent = t("restricted");
}
for (const b of buttons)
  b.onclick = async (e) => {
    // Coexistence can be a temporary fallback after policy or permission
    // changes. Let the user explicitly persist it and release any override.
    if (!e.isTrusted || (b.dataset.mode !== "together" &&
        b.getAttribute("aria-pressed") === "true")) return;
    buttons.forEach((el) => (el.disabled = true));
    try {
      await nacarModes.select(b.dataset.mode);
      $("#status").textContent = t("modeSaved");
    } catch {
      $("#status").textContent = t("restricted");
    } finally {
      buttons.forEach((el) => (el.disabled = false));
      await render();
    }
  };
$("#open").onclick = async (e) => {
  if (!e.isTrusted || (await nacarModes.current()) !== "migrate") return;
  try {
    const answer = await chrome.runtime.sendNativeMessage(
      "local.nacar.assistant",
      { op: "migrate", site: "", username_only: false },
    );
    $("#status").textContent = t(
      answer?.opened ? "wizardOpened" : "unlockFirst",
    );
  } catch {
    $("#status").textContent = t("unlockFirst");
  }
};
chrome.storage.onChanged.addListener(render);
chrome.permissions.onRemoved.addListener(render);
render();
