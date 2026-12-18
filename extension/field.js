"use strict";
(() => {
  if (
    window.top !== window ||
    location.protocol !== "https:" ||
    location.username ||
    location.password
  )
    return;
  const t = (key) => chrome.i18n.getMessage(key);
  const host = document.createElement("div");
  const root = host.attachShadow({ mode: "closed" });
  const css = document.createElement("style");
  css.textContent = `
    *{box-sizing:border-box;font:14px/1.35 "Segoe UI",sans-serif;letter-spacing:normal;color:inherit;text-align:start}
    #panel{--bg:#fff;--line:#dedee5;--ink:#21232a;--sub:#626672;--hover:#f1f2f5;--accent:#aa3e22;
      background:var(--bg);color:var(--ink);box-shadow:0 6px 25px #0f172a24;border:1px solid var(--line);border-radius:12px;
      overflow:auto;max-height:min(350px,60vh);max-width:calc(100vw - 16px);direction:ltr}
    @media(prefers-color-scheme:dark){#panel{--bg:#242428;--line:#3e3e44;--ink:#fafafa;--sub:#b9bac3;--hover:#343439;--accent:#ff9e7f}}
    #panel.menu{width:294px;padding:5px}
    button{display:flex;align-items:center;gap:10px;width:100%;margin:0;border:0;border-radius:8px;cursor:pointer;background:transparent;padding:9px 10px}
    button:hover,button:focus-visible{background:var(--hover)}button:focus-visible{outline:2px solid var(--accent);outline-offset:-2px}
    button.primary{font-weight:600}button.link{font-size:13px;color:var(--sub)}
    .row{display:flex;align-items:center;gap:8px;padding:7px 10px 10px;border-bottom:1px solid var(--line);margin-bottom:4px}
    .row b{font-weight:600;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
    .dot{display:grid;place-items:center;flex:none;width:23px;height:23px;background:var(--hover);color:var(--accent);font-weight:600;font-size:12px;border-radius:7px}
    .small{width:18px;height:18px;border-radius:6px;color:white;background:linear-gradient(145deg,#f36e45,#d03537)}
    .msg{padding:10px;display:block;color:var(--sub);overflow-wrap:anywhere;max-width:290px;font-size:13px}
    .chip{padding:6px 10px;gap:7px;font-size:13px;font-weight:600}
    .foot{border-top:1px solid var(--line);margin-top:4px;padding-top:4px}
  `;
  const panel = document.createElement("div");
  panel.id = "panel";
  panel.setAttribute("aria-label", "Nácar");
  panel.setAttribute("aria-live", "polite");
  root.append(css, panel);
  let target,
    session,
    timer,
    busy = false,
    focusSeq = 0,
    mode = "together";
  const send = (action, fields = {}) =>
    chrome.runtime.sendMessage({ action, ...fields });
  function visible(f) {
    if (
      !(f instanceof HTMLInputElement) ||
      f.ownerDocument !== document ||
      !f.isConnected ||
      f.matches(":disabled") ||
      f.readOnly ||
      !f.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true })
    )
      return false;
    const rect = f.getBoundingClientRect();
    const l = Math.max(0, rect.left),
      r = Math.min(innerWidth, rect.right);
    const top = Math.max(0, rect.top),
      bottom = Math.min(innerHeight, rect.bottom);
    if (r - l < 35 || bottom - top < 10) return false;
    return (
      document
        .elementsFromPoint((l + r) / 2, (top + bottom) / 2)
        .find((el) => el !== host) === f
    );
  }
  const password = (f) => visible(f) && f.type === "password";
  const newPassword = (f) =>
    password(f) && f.autocomplete.toLowerCase().includes("new-password");
  const user = (f) =>
    visible(f) &&
    ["text", "email", "tel"].includes(f.type) &&
    !/(search|otp|one-time-code|credit|cc-|captcha|verification)/i.test(
      [f.autocomplete, f.name, f.id, f.type].join(" "),
    );
  const login = (f) =>
    user(f) &&
    (/(mail|login|user|account|phone|usuario|correo|identifier)/i.test(
      [f.autocomplete, f.name, f.id, f.type, f.placeholder].join(" "),
    ) ||
      (f.form && Array.from(f.form.elements).some(password)));
  const fields = () => [...document.querySelectorAll("input")];
  const safe = (form) =>
    nacarAllowsForm(
      form,
      document.querySelectorAll(
        "button[formaction],input[formaction],button[formmethod],input[formmethod]",
      ),
      location.origin,
      document.baseURI,
    );
  function close() {
    clearTimeout(timer);
    focusSeq++;
    session = null;
    busy = false;
    panel.replaceChildren();
    host.remove();
  }
  function move() {
    if (!host.isConnected) return;
    const r = target?.getBoundingClientRect();
    const w = host.offsetWidth,
      h = host.offsetHeight;
    const top = r
      ? r.bottom + h + 6 > innerHeight
        ? r.top - h - 6
        : r.bottom + 6
      : 20;
    const left = r ? r.right - w : innerWidth - w - 12;
    host.style.setProperty(
      "top",
      Math.max(6, Math.min(innerHeight - h - 6, top)) + "px",
      "important",
    );
    host.style.setProperty(
      "left",
      Math.max(6, Math.min(innerWidth - w - 6, left)) + "px",
      "important",
    );
  }
  function mount(menu = false, delay = 0) {
    clearTimeout(timer);
    panel.className = menu ? "menu" : "";
    host.style.cssText =
      "all:initial!important;display:block!important;position:fixed!important;z-index:2147483647!important;isolation:isolate!important";
    if (!host.isConnected) document.documentElement.append(host);
    move();
    if (delay) timer = setTimeout(close, delay);
  }
  function node(tag, text, cls = "") {
    const el = document.createElement(tag);
    el.className = cls;
    el.textContent = text;
    return el;
  }
  function button(label, fn, cls = "", glyph = "") {
    const el = node("button", label, cls);
    el.type = "button";
    if (glyph)
      el.prepend(node("span", glyph, glyph === "N" ? "dot small" : "dot"));
    el.addEventListener("pointerdown", (e) => e.preventDefault());
    el.addEventListener("click", (e) => {
      if (
        !e.isTrusted ||
        busy ||
        !host.isConnected ||
        !el.isConnected ||
        document.visibilityState !== "visible"
      )
        return;
      fn();
    });
    return el;
  }
  function note(label, delay = 3600) {
    panel.replaceChildren(node("span", label, "msg"));
    mount(false, delay);
  }
  function chip(label = "Nácar") {
    const save = label !== "Nácar";
    const b = button(
      label + (save ? "" : "  ▾"),
      () => open(save),
      "chip",
      "N",
    );
    b.title = t("shortcutTip");
    b.setAttribute("aria-haspopup", "dialog");
    panel.replaceChildren(b);
    mount();
  }
  function snapshot(f) {
    if (!password(f) && !login(f)) return null;
    const form = f.form;
    const group = fields().filter((x) => x.form === form);
    const candidates = group.filter(password);
    const p = password(f) ? f : candidates[0];
    const before = group
      .slice(0, p ? group.indexOf(p) : group.length)
      .reverse();
    const u = login(f) ? f : before.find(login) || before.find(user);
    // Never use an existing password to populate a registration/change form.
    const registration = candidates.length > 1 || candidates.some(newPassword);
    const href = location.href;
    const action = form?.action;
    const valid = () =>
      host.isConnected &&
      f.isConnected &&
      f.form === form &&
      document.visibilityState === "visible" &&
      location.href === href &&
      (!u || (user(u) && u.form === form)) &&
      (!p || (password(p) && p.form === form)) &&
      (registration ||
        (!newPassword(p) &&
          fields().filter((x) => x.form === form && password(x)).length ===
            candidates.length)) &&
      form?.action === action &&
      safe(form);
    return { u, p, registration, valid, nonce: crypto.randomUUID() };
  }
  function set(f, value) {
    Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    ).set.call(f, value);
    f.dispatchEvent(new Event("input", { bubbles: true }));
    f.dispatchEvent(new Event("change", { bubbles: true }));
  }
  function menu(result, s) {
    if (!s.valid()) return close();
    const title = node("div", "", "row");
    const site = node("b", location.host);
    site.title = location.origin;
    title.append(node("span", "N", "dot small"), site);
    panel.replaceChildren(title);
    if (s.registration) {
      panel.append(button(t("newLogin"), () => run("manage"), "primary", "+"));
    } else if (result.locked) {
      panel.append(node("div", t("locked"), "msg"));
      if (result.hello)
        panel.append(
          button(t("hello"), () => run("hello", result.hello), "primary", "◎"),
        );
      panel.append(button(t("unlock"), () => run("choose"), "", "↗"));
    } else {
      if (!result.accounts.length) panel.append(node("div", t("empty"), "msg"));
      result.accounts.forEach(({ code, label }, i) => {
        panel.append(
          button(label, () => run("pick", code), "primary", String(i + 1)),
        );
      });
      const aliases = new Set(result.accounts.map((account) => account.label));
      if (result.more || aliases.size < result.accounts.length)
        panel.append(button(t("allAccounts"), () => run("choose"), "link"));
      panel.append(button(t("manage"), () => run("manage"), "link", "+"));
    }
    const foot = node("div", "", "foot");
    foot.append(
      button(
        t("settings"),
        () => {
          close();
          send("settings").catch(() => {});
        },
        "link",
        "⚙",
      ),
    );
    panel.append(foot);
    mount(true, 28000);
    panel.querySelector("button")?.focus({ preventScroll: true });
  }
  async function run(action, code) {
    const s = session;
    if (!s || busy || !s.valid()) return close();
    busy = true;
    note(
      t(
        action === "list"
          ? "loading"
          : action === "hello"
            ? "verifyHello"
            : "approve",
      ),
      55000,
    );
    try {
      const reply = await send(action, {
        nonce: s.nonce,
        usernameOnly: !s.p,
        code,
      });
      if (session !== s) return;
      if (reply?.error) {
        session = null;
        return note(reply.error);
      }
      if (!s.valid() || reply?.origin !== location.origin) return close();
      if (action === "list" || action === "hello") return menu(reply, s);
      if (action === "manage") {
        session = null;
        return note(t("continueApp"));
      }
      if (
        s.registration ||
        typeof reply.user !== "string" ||
        (s.p && typeof reply.password !== "string")
      )
        return close();
      if (s.u && reply.user) set(s.u, reply.user);
      if (s.p) {
        if (session !== s || !s.valid()) return close();
        set(s.p, reply.password);
      }
      session = null;
      note(t(s.p ? "filled" : "usernameFilled"), 1900);
    } catch {
      if (session === s) {
        session = null;
        note(t("reload"));
      }
    } finally {
      if (session === s || !session) busy = false;
    }
  }
  function open(save = false) {
    if (busy) return;
    if (!host.isConnected) chip();
    const s = snapshot(target);
    if (!s) return note(t("missingField"));
    if (!s.valid()) return note(t("unsafeForm"));
    session = s;
    if (save) return run("manage");
    if (s.registration) return menu({}, s);
    run("list");
  }
  document.addEventListener(
    "focusin",
    async (e) => {
      if (!e.isTrusted || e.target === host) return;
      close();
      if (!password(e.target) && !login(e.target)) return;
      target = e.target;
      const seq = focusSeq;
      try {
        mode = (await send("mode")).mode;
        if (
          seq === focusSeq &&
          mode !== "migrate" &&
          target === document.activeElement
        )
          chip();
      } catch {}
    },
    true,
  );
  // Never read a typed password. A trusted edit only changes the local invitation.
  document.addEventListener(
    "input",
    (e) => {
      if (
        e.isTrusted &&
        !busy &&
        !session &&
        host.isConnected &&
        e.target === target &&
        password(target) &&
        mode === "primary"
      )
        chip(t("saveHint"));
    },
    true,
  );
  document.addEventListener(
    "pointerdown",
    (e) => {
      if (e.target !== host && (session || e.target !== target)) close();
    },
    true,
  );
  document.addEventListener(
    "keydown",
    (e) => {
      if (!e.isTrusted || !host.isConnected) return;
      if (e.key === "Escape") {
        close();
        return;
      }
      if (e.target !== host || !["ArrowDown", "ArrowUp"].includes(e.key))
        return;
      e.preventDefault();
      const rows = [...panel.querySelectorAll("button")];
      rows[
        (rows.indexOf(root.activeElement) +
          (e.key === "ArrowDown" ? 1 : -1) +
          rows.length) %
          rows.length
      ]?.focus();
    },
    true,
  );
  window.addEventListener("scroll", move, true);
  window.addEventListener("resize", move);
  window.addEventListener("pagehide", close);
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) close();
  });
  chrome.runtime.onMessage.addListener((m, sender, answer) => {
    if (sender.id !== chrome.runtime.id || sender.tab) return;
    if (m.action === "probe") {
      answer({
        valid: !!session && session.nonce === m.nonce && session.valid(),
      });
      return;
    }
    if (m.action === "reset") {
      close();
      return;
    }
    if (m.action !== "show" || busy) return;
    const f = document.activeElement;
    target =
      password(f) || login(f)
        ? f
        : fields().find(password) || fields().find(login);
    open();
  });
})();
