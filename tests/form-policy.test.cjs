const test = require("node:test");
const assert = require("node:assert/strict");
const allowed = require("../extension/form-policy.js");
const origin = "https://login.example.org";
const form = (method, action = origin) => ({
  getAttribute: () => method,
  action,
});
const control = (form, attrs) => ({
  form,
  hasAttribute: (name) => Object.hasOwn(attrs, name),
  getAttribute: (name) => attrs[name],
  formAction: attrs.formaction,
});
const check = (f, controls = []) => allowed(f, controls, origin, origin + "/");
test("allow only explicit POST on a same-origin HTTPS form", () => {
  for (const method of [null, "", "get", "GET", "dialog", "other", " post "])
    assert.equal(check(form(method)), false);
  assert.equal(check(form("PoSt", "/session")), true);
  assert.equal(check(form("post", { name: "action" })), false);
  assert.equal(check(form("POST", "https://other.example.org")), false);
  assert.equal(check(form("post", "http://login.example.org")), false);
  assert.equal(
    check(form("post", "https://login.example.org:443/session")),
    true,
  );
});
test("check all associated overrides, even outside the form", () => {
  const f = form("post");
  for (const attrs of [
    { formmethod: "get" },
    { formmethod: "" },
    { formaction: "https://other.example.org" },
  ]) {
    assert.equal(check(f, [control(f, attrs)]), false);
    assert.equal(check(f, [control(form("post"), attrs)]), true);
  }
  assert.equal(
    check(f, [control(f, { formmethod: "POST", formaction: "/ok" })]),
    true,
  );
});
test("recheck the destination after the user approves", () => {
  const f = form("post");
  assert.equal(check(f), true);
  f.action = "https://other.example.org";
  assert.equal(check(f), false);
  assert.equal(check(null), true);
});
