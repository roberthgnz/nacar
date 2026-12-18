"use strict";
(() => {
  if (window.top !== window || location.protocol !== "https:") return;
  const host = document.createElement("div"),
    root = host.attachShadow({ mode: "closed" });
  const button = document.createElement("button");
  button.type = "button";
  button.title = chrome.i18n.getMessage("shortcutTip");
  button.style.cssText =
    "all:initial;box-sizing:border-box;cursor:pointer;background:#222225;color:#fafafa;font:600 12px/1.36 Segoe UI,sans-serif;display:block;padding:7px 12px;border:1px solid #ffffff2d;border-radius:10px;box-shadow:0 4px 17px #06262438;max-width:290px;text-align:center";
  const scheme = matchMedia("(prefers-color-scheme: dark)");
  function updateTheme() {
    button.style.backgroundColor = scheme.matches ? "#222326" : "#ffffff";
    button.style.color = scheme.matches ? "#fafafa" : "#202630";
    button.style.borderColor = scheme.matches ? "#ffffff2d" : "#17294633";
  }
  scheme.addEventListener("change", updateTheme);
  updateTheme();
  root.append(button);
  let target,
    busy = false,
    timer;
  const visible = (f) =>
    f instanceof HTMLInputElement &&
    f.isConnected &&
    !f.disabled &&
    !f.readOnly &&
    f.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true }) &&
    f.getBoundingClientRect().width >= 35 &&
    f.getBoundingClientRect().height >= 10;
  const password = (f) =>
    visible(f) &&
    f.type === "password" &&
    !f.autocomplete.includes("new-password");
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
  function move() {
    if (!host.isConnected) return;
    const r = target?.getBoundingClientRect();
    const w = host.offsetWidth,
      h = host.offsetHeight;
    const left = r
      ? Math.max(6, Math.min(innerWidth - w - 6, r.right - w))
      : innerWidth - w - 20;
    const top = r
      ? Math.max(
          6,
          r.bottom + h + 6 > innerHeight ? r.top - h - 5 : r.bottom + 5,
        )
      : 20;
    host.style.setProperty("top", top + "px", "important");
    host.style.setProperty("left", left + "px", "important");
  }
  function show(text, delay = 0) {
    clearTimeout(timer);
    button.textContent = text;
    host.style.cssText =
      "all:initial!important;display:block!important;position:fixed!important;z-index:2147483647!important";
    if (!host.isConnected) document.documentElement.append(host);
    move();
    if (delay) timer = setTimeout(() => host.remove(), delay);
  }
  const safe = (form) =>
    nacarAllowsForm(
      form,
      document.querySelectorAll(
        "button[formaction],input[formaction],button[formmethod],input[formmethod]",
      ),
      location.origin,
      document.baseURI,
    );
  function set(f, value) {
    Object.getOwnPropertyDescriptor(
      HTMLInputElement.prototype,
      "value",
    ).set.call(f, value);
    f.dispatchEvent(new Event("input", { bubbles: true }));
    f.dispatchEvent(new Event("change", { bubbles: true }));
  }
  async function ask() {
    if (busy) return;
    let t = target;
    if (!password(t) && !login(t)) {
      target = null;
      show(chrome.i18n.getMessage("missingField"), 3600);
      return;
    }
    const group = fields().filter((f) => f.form === t.form);
    const p = password(t) ? t : group.find(password);
    const before = group
      .slice(0, p ? group.indexOf(p) : group.length)
      .reverse();
    const u = login(t) ? t : before.find(login) || before.find(user);
    const form = t.form;
    const validTargets = () =>
      t.isConnected &&
      t.form === form &&
      (!u || (user(u) && u.form === form)) &&
      (!p || (password(p) && p.form === form)) &&
      safe(form);
    if (!validTargets()) {
      show(chrome.i18n.getMessage("unsafeForm"), 4100);
      return;
    }
    const url = location.href;
    busy = true;
    show(chrome.i18n.getMessage("choose"));
    try {
      const reply = await chrome.runtime.sendMessage({ action: "choose" });
      if (reply?.error) {
        show(reply.error, 4500);
        return;
      }
      if (
        !reply ||
        reply.origin !== location.origin ||
        location.href !== url ||
        document.visibilityState !== "visible" ||
        !validTargets()
      ) {
        show(chrome.i18n.getMessage("pageChanged"), 3500);
        return;
      }
      if (u && reply.user) set(u, reply.user);
      if (
        p &&
        (!validTargets() ||
          location.href !== url ||
          document.visibilityState !== "visible")
      ) {
        show(chrome.i18n.getMessage("pageChanged"), 3500);
        return;
      }
      if (p) {
        set(p, reply.password);
        show(chrome.i18n.getMessage("filled"), 1600);
      } else show(chrome.i18n.getMessage("usernameFilled"), 2500);
    } catch {
      show(chrome.i18n.getMessage("reload"), 4000);
    } finally {
      busy = false;
    }
  }
  button.addEventListener("pointerdown", (e) => e.preventDefault());
  button.addEventListener("click", (e) => {
    if (e.isTrusted) ask();
  });
  document.addEventListener(
    "focusin",
    (e) => {
      if (busy || !e.isTrusted || e.target === host) return;
      if (password(e.target) || login(e.target)) {
        target = e.target;
        show("◆  Nácar");
      } else host.remove();
    },
    true,
  );
  document.addEventListener(
    "pointerdown",
    (e) => {
      if (!busy && e.target !== host && e.target !== target) host.remove();
    },
    true,
  );
  document.addEventListener(
    "keydown",
    (e) => {
      if (e.key === "Escape" && !busy) host.remove();
    },
    true,
  );
  window.addEventListener("scroll", move, true);
  window.addEventListener("resize", move);
  chrome.runtime.onMessage.addListener((m, sender) => {
    if (m?.action !== "show" || sender.id !== chrome.runtime.id || busy) return;
    const f = document.activeElement;
    target =
      password(f) || login(f)
        ? f
        : fields().find(password) || fields().find(login);
    ask();
  });
})();
