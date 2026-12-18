const test = require("node:test");
const assert = require("node:assert/strict");
const modes = require("../extension/modes.js");

function profile({ permission = true, policy = false, initial = true } = {}) {
  const state = {
    stored: {},
    granted: false,
    preference: undefined,
    requests: 0,
  };
  const pref = {
    get: async () => ({
      value: state.preference ?? initial,
      levelOfControl: policy
        ? "not_controllable"
        : state.preference !== undefined
          ? "controlled_by_this_extension"
          : "controllable_by_this_extension",
    }),
    set: async ({ value, scope }) => {
      assert.equal(state.granted, true);
      assert.equal(scope, "regular");
      assert.equal(value, false);
      state.preference = value;
    },
    clear: async () => {
      state.preference = undefined;
    },
  };
  global.chrome = {
    storage: {
      local: {
        get: async () => state.stored,
        set: async (value) => {
          state.stored = value;
        },
      },
    },
    privacy: { services: { passwordSavingEnabled: pref } },
    permissions: {
      request: async (args) => {
        assert.deepEqual(args, { permissions: ["privacy"] });
        state.requests++;
        return (state.granted = permission);
      },
      remove: async () => {
        state.granted = false;
        return true;
      },
      contains: async () => state.granted,
    },
  };
  return state;
}
test("coexistence starts with no browser changes or permission request", async () => {
  const state = profile();
  assert.equal(await modes.current(), "together");
  await modes.select("migrate");
  assert.equal(await modes.current(), "migrate");
  await modes.select("together");
  assert.equal(state.requests, 0);
  assert.equal(state.preference, undefined);
});
test("primary mode releases the Chrome setting instead of overriding the previous value", async () => {
  for (const initial of [true, false]) {
    const state = profile({ initial });
    await modes.select("primary");
    assert.equal(await modes.current(), "primary");
    assert.equal(state.preference, false);
    assert.deepEqual(state.stored, { mode: "primary" });
    await modes.select(initial ? "migrate" : "together");
    assert.equal(state.granted, false);
    assert.equal(state.preference, undefined);
    assert.equal(
      (await chrome.privacy.services.passwordSavingEnabled.get({})).value,
      initial,
    );
  }
});
test("denied or managed settings never imply successful control", async () => {
  for (const options of [{ permission: false }, { policy: true }]) {
    const state = profile(options);
    await assert.rejects(modes.select("primary"));
    assert.equal(await modes.current(), "together");
    assert.equal(state.granted, false);
    assert.equal(state.preference, undefined);
  }
});
test("revoked permission disables primary behavior", async () => {
  const state = profile();
  await modes.select("primary");
  state.granted = false;
  assert.equal(await modes.current(), "together");
});

test("selecting coexistence persists it even after policy blocks primary", async () => {
  const state = profile();
  await modes.select("primary");
  const pref = chrome.privacy.services.passwordSavingEnabled;
  const before = pref.get;
  pref.get = async () => ({ value: true, levelOfControl: "not_controllable" });
  assert.equal(await modes.current(), "together");
  await modes.select("together");
  pref.get = before;
  assert.equal(state.granted, false);
  assert.equal(state.preference, undefined);
  assert.equal(state.stored.mode, "together");
  assert.equal(await modes.current(), "together");
});
