"use strict";
// Only the worker and the extension's own options page load this file.
// Chrome owns the underlying preference. Clearing our layer restores the user's choice.
const nacarModes = (() => {
  const permission = { permissions: ["privacy"] };
  const granted = () => chrome.permissions.contains(permission);
  async function setting() {
    return (await granted())
      ? chrome.privacy?.services?.passwordSavingEnabled
      : null;
  }
  async function ownsPreference() {
    const state = await (await setting())?.get({});
    return (
      state?.levelOfControl === "controlled_by_this_extension" &&
      state.value === false
    );
  }
  async function current() {
    const { mode } = await chrome.storage.local.get("mode");
    if (mode === "migrate") return mode;
    if (mode === "primary" && (await ownsPreference())) return mode;
    return "together";
  }
  async function release() {
    const pref = await setting();
    // clear() only removes the value supplied by this extension, even under a policy.
    if (pref) await pref.clear({ scope: "regular" });
    // Some managed deployments retain this permission even after the setting is released.
    if (await granted())
      await chrome.permissions.remove(permission).catch(() => false);
  }
  async function select(mode) {
    if (!["primary", "together", "migrate"].includes(mode)) throw Error("mode");
    if (mode !== "primary") {
      await release();
      await chrome.storage.local.set({ mode });
      return;
    }
    // Must run in the click's user gesture, before any asynchronous work.
    if (!(await chrome.permissions.request(permission))) throw Error("denied");
    try {
      const pref = await setting();
      const state = await pref.get({});
      if (
        ![
          "controllable_by_this_extension",
          "controlled_by_this_extension",
        ].includes(state.levelOfControl)
      )
        throw Error("managed");
      await pref.set({ value: false, scope: "regular" });
      if (!(await ownsPreference())) throw Error("managed");
      await chrome.storage.local.set({ mode });
    } catch (error) {
      await release();
      throw error;
    }
  }
  return { current, select };
})();
if (typeof module !== "undefined" && module.exports)
  module.exports = nacarModes;
