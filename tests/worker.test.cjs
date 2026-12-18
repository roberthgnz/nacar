const test = require("node:test");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const site = "https://login.example.org";
const doc = "4bc80606-9eca-407d-b0ae-1b421885b970";
const browser = {
  id: "test",
  frameId: 0,
  tab: { id: 3, active: true },
  documentId: doc,
  url: site + "/login",
  origin: site,
  documentLifecycle: "active",
};
function setup(mode = "together") {
  let handler;
  const state = { native: [], valid: true, active: true };
  const chrome = {
    i18n: { getMessage: (id) => id },
    storage: {
      local: { setAccessLevel: async () => {} },
      onChanged: { addListener() {} },
    },
    action: { onClicked: { addListener() {} } },
    tabs: {
      get: async () => ({ id: 3, active: state.active }),
      sendMessage: async (tab, m, target) => {
        assert.equal(tab, 3);
        assert.equal(target.documentId, doc);
        assert.equal(target.frameId, 0);
        assert.equal(m.action, "probe");
        return { valid: state.valid };
      },
    },
    runtime: {
      id: "test",
      onMessage: {
        addListener(f) {
          handler = f;
        },
      },
      sendNativeMessage: async (host, m) => {
        assert.equal(host, "local.nacar.assistant");
        state.native.push({ ...m });
        return state.reply(m);
      },
    },
  };
  vm.runInNewContext(
    fs.readFileSync(require.resolve("../extension/worker.js"), "utf8"),
    {
      chrome,
      importScripts() {},
      URL,
      nacarModes: { current: async () => mode },
    },
  );
  state.call = (message, sender = browser) =>
    new Promise((resolve) => {
      if (!handler({ nonce: doc, usernameOnly: false, ...message }, sender, resolve)) resolve(null);
    });
  return state;
}
test("reject non-top, foreign, inactive and missing contexts without contacting the vault", async () => {
  const state = setup();
  for (const change of [
    { frameId: 1 },
    { id: "foreign" },
    { documentId: "" },
    { origin: "https://other.example.org" },
    { tab: { id: 3, active: false } },
    { documentLifecycle: "cached" },
    { url: "http://login.example.org/" },
  ]) {
    assert.equal(
      await state.call({ action: "list" }, { ...browser, ...change }),
      null,
    );
  }
  assert.equal(state.native.length, 0);
  const paused = setup("migrate");
  assert.ok((await paused.call({ action: "list" })).error);
  assert.equal(paused.native.length, 0);
});
test("send only typed requests to the native host and strip secrets from summaries", async () => {
  const state = setup();
  state.reply = () => ({
    origin: site,
    accounts: [{ code: "x", label: "a•••b", password: "secret" }],
    password: "unsafe",
  });
  const result = await state.call({
    action: "list",
    site: "https://wrong.test",
    password: "forbidden",
  });
  assert.deepEqual(state.native[0], {
    op: "list",
    site,
    document: doc,
    username_only: false,
  });
  assert.equal(JSON.stringify(result).includes("password"), false);
  state.reply = () => ({ origin: site, user: "a", password: "secret" });
  assert.equal(
    (await state.call({ action: "choose", usernameOnly: true })).password,
    undefined,
  );
});
test("a stale or inactive request cannot deliver the approved result", async () => {
  for (const flag of ["active", "valid"]) {
    const state = setup();
    state.reply = () => {
      state[flag] = false;
      return { origin: site, user: "a", password: "secret" };
    };
    const result = await state.call({ action: "pick", code: "a".repeat(32) });
    assert.equal(state.native.length, 1);
    assert.ok(result.error);
    assert.equal(result.password, undefined);
  }
});

test("missing or ambiguous field scope never requests a password", async () => {
  const state = setup();
  for (const usernameOnly of [undefined, null, "true", 0, 1]) {
    const result = await state.call({ action: "choose", usernameOnly });
    assert.ok(result.error);
    assert.equal(result.password, undefined);
  }
  assert.equal(state.native.length, 0);
});
