"use strict";
const $ = (s) => document.querySelector(s),
  main = $("main"),
  dialog = $("dialog"),
  logo = $("#logo").innerHTML;
const esc = (s) =>
  String(s ?? "").replace(
    /[&<>"']/g,
    (c) =>
      ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[
        c
      ],
  );
const paths = {
  face: "M3 9V5a2 2 0 0 1 2-2h4m6 0h4a2 2 0 0 1 2 2v4m0 6v4a2 2 0 0 1-2 2h-4m-6 0H5a2 2 0 0 1-2-2v-4M8 9v1m8-1v1m-8 5q4 4 8 0",
  usb: "M7 10h10v9a3 3 0 0 1-3 3h-4a3 3 0 0 1-3-3zM9 10V2h6v8M12 15v2",
  passkey: "M5 6a4 4 0 1 0 8 0 4 4 0 0 0-8 0M2 21v-2q0-5 7-5h1M15 12a3 3 0 1 0 6 0 3 3 0 0 0-6 0M18 15v7m0-3h3",
  light:
    "M16 12a4 4 0 1 1-8 0 4 4 0 1 1 8 0M12 2v2m0 16v2M2 12h2m16 0h2M5 5l1.5 1.5m11 11L19 19M5 19l1.5-1.5m11-11L19 5",
  dark: "M20.7 14.4A9 9 0 0 1 9.6 3.3a9 9 0 1 0 11.1 11.1Z",
  system: "M4 4h16q2 0 2 2v9q0 2-2 2H4q-2 0-2-2V6q0-2 2-2M12 17v4M8 21h8",
  panes: "M3 4h18v16H3z M9 4v16",
  mini: "M3 5h18v14H3z M6 9h12m-12 4h5",
  minus: "M5 12h14",
  key: "M14 13a6 6 0 1 0-3-3L2 19v3h4l1-3h3v-3z M16 7h.01",
  grid: "M3 3h7v7H3z M14 3h7v7h-7z M3 14h7v7H3z M14 14h7v7h-7z",
  star: "m12 2 3.2 6.4 7 1-5.1 5 1.2 7-6.3-3.3-6.3 3.3 1.2-7-5.1-5 7-1z",
  note: "M6 3h12q2 0 2 2v10l-6 6H6q-2 0-2-2V5q0-2 2-2M14 21v-6h6M8 8h8M8 12h4",
  card: "M4 5h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V7q0-2 2-2M2 10h20M6 15h4",
  trash: "M3 6h18M6 6l1 15h10l1-15M9 6V3h6v3m-5 4v7m4-7v7",
  lock: "M6 10h12q2 0 2 2v7q0 2-2 2H6q-2 0-2-2v-7q0-2 2-2M7 10V7a5 5 0 0 1 10 0v3M12 14v3",
  shield: "M12 2 3.5 5v6q0 7 8.5 11 8.5-4 8.5-11V5z M8.7 12l2.2 2.2 4.7-5",
  wand: "m3 18 12-12 3 3L6 21zM12 9l3 3M5 3v5M2.5 5.5h5M19 14v6m-3-3h6M19 2v3m-1.5-1.5h3",
  globe:
    "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M2 12h20M12 2q-8 10 0 20 8-10 0-20",
  settings: "M3 6h4m4 0h10M3 18h10m4 0h4M7 3v6h4V3zM13 15v6h4v-6z",
  search: "M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0M16 16l5 5",
  plus: "M12 4v16M4 12h16",
  close: "M5 5l14 14M19 5 5 19",
  arrow: "M3 12h17m-7-7 7 7-7 7",
  eye: "M2 12q10-16 20 0-10 16-20 0M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0",
  hide: "M3 3l18 18M9 5Q17 3 22 12l-3 4M5 7l-3 5q6 10 14 6",
  copy: "M10 9h9q2 0 2 2v8q0 2-2 2h-9q-2 0-2-2v-8q0-2 2-2M15 5V3H4Q2 3 2 5v10h2",
  edit: "M4 16 17 3l4 4L8 20l-5 1z M14 6l4 4",
  open: "M10 4H5Q3 4 3 6v13q0 2 2 2h13q2 0 2-2v-5M14 3h7v7M21 3 10 14",
  refresh:
    "M3 11a9 9 0 0 1 16-5l2 3m0-6v6h-6M21 13a9 9 0 0 1-16 5l-2-3m0 6v-6h6",
  folder: "M2 5h8l2 3h10v12H2zM2 10h20",
  download: "M12 3v12m-5-5 5 5 5-5M3 16v5h18v-5",
  up: "M12 16V4m-5 5 5-5 5 5M3 16v5h18v-5",
  check: "m4 12 5 5L20 6",
  info: "M22 12a10 10 0 1 1-20 0 10 10 0 1 1 20 0M12 11v5M12 7v.2",
  tag: "M3 3h9l10 10-9 9L3 12zM8 8h.1",
};
const I = (k) =>
  `<svg aria-hidden="true" class="ico ic-${k}" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round"><path d="${paths[k]}"/></svg>`;
const icon = (op, k, title, attrs = "") =>
  `<button type="button" class="icon" data-a="${op}" title="${title}" aria-label="${title}" ${attrs}>${I(k)}</button>`;
const btn = (a, t, k = "", cls = "sec") =>
  `<button type="button" class="${cls}" data-a="${a}">${k ? I(k) : ""}${t}</button>`;
let compact = false,
  shortcut = true;
let db,
  exists,
  connected,
  request,
  section = "all",
  selected = "",
  tag = "",
  mode = "",
  rid = 0,
  toastTimer,
  hideTimer,
  otpTimer,
  lastTouch = 0,
  genID = 0;
dialog.addEventListener("input", () => {
  const el = dialog.querySelector(".err");
  if (el) el.textContent = "";
});
const preview = !!document.querySelector("body>div:first-child");
// English is embedded before this script. Only UI strings are looked up.
const root = document.documentElement;
let language = root.lang,
  themeMode = root.dataset.mode;
const tr = (message) =>
  language === "en" && Object.hasOwn(english, message)
    ? english[message]
    : message;
const systemTheme = matchMedia("(prefers-color-scheme: dark)");
function previewTheme() {
  return systemTheme.matches ? "dark" : "light";
}
function refreshPreview() {
  if (!preview) return;
  document.querySelector("body > div:first-child").textContent =
    language === "en"
      ? "PREVIEW   ·   Sample data, changes are temporary   ·   Never enter real passwords"
      : "VISTA PREVIA   ·   Datos ficticios, sin persistencia   ·   No introduzcas contraseñas reales";
}
systemTheme.addEventListener("change", () => {
  if (preview && themeMode === "system") root.dataset.theme = previewTheme();
});
function appearanceButton() {
  return `<button type="button" class="appearanceBtn" data-a="appearance" title="${tr("Idioma y tema")}" aria-label="${tr("Idioma y tema")}">${I("globe")}<span>${language === "es" ? "Español" : "English"}</span>${I(themeMode)}</button>`;
}
function appearanceRows() {
  const themes = [
    ["system", tr("Sistema")],
    ["light", tr("Claro")],
    ["dark", tr("Oscuro")],
  ];
  return `<div class="spread part"><label for="language"><b>${tr("Idioma")}</b></label>
    <select id="language"><option lang="es" value="es" ${language === "es" ? "selected" : ""}>Español</option><option lang="en" value="en" ${language === "en" ? "selected" : ""}>English</option></select></div>
    <div class="spread part"><b id="themeLabel">${tr("Tema")}</b>
    <div class="themeSwitch" role="radiogroup" aria-labelledby="themeLabel">
      ${themes.map(([id, text]) => `<label><input type="radio" name="theme" value="${id}" ${id === themeMode ? "checked" : ""}><span>${I(id)}${text}</span></label>`).join("")}
    </div></div>`;
}
function appearance() {
  modal(
    "appearance",
    tr("Idioma y tema"),
    `<div class="panel">${appearanceRows()}</div>`,
  );
  $("#language").focus();
}
function renderLanguage() {
  refreshPreview();
  const kind = mode,
    top = dialog.scrollTop;
  toast("");
  if (db) {
    const scroll = $(".entries")?.scrollTop || 0;
    const treeScroll = $(".tree")?.scrollTop || 0;
    home($("#q")?.value || "");
    $(".entries").scrollTop = scroll;
    if ($(".tree")) $(".tree").scrollTop = treeScroll;
  } else {
    // Move the existing input nodes without copying password values into HTML.
    const fields = [...main.querySelectorAll(".auth input[name]")];
    auth(!!$("#restore"));
    for (const field of fields) {
      const target = main.querySelector(
        '.auth input[name="' + field.name + '"]',
      );
      if (!target) continue;
      field.placeholder = target.placeholder;
      field.type = "password";
      target.replaceWith(field);
    }
  }
  if (kind === "settings") settings();
  if (kind === "appearance") appearance();
  if (kind === "settings" || kind === "appearance") {
    dialog.scrollTop = top;
    $("#language").focus({ preventScroll: true });
  }
}
dialog.addEventListener("change", async (e) => {
  const element = e.target;
  if (!element.matches('#language,input[name="theme"]')) return;
  const next = {
    language: $("#language").value,
    theme: dialog.querySelector('[name="theme"]:checked').value,
  };
  try {
    const response = preview
      ? { effective: next.theme === "system" ? previewTheme() : next.theme }
      : await call("preferences", { preferences: next });
    const changed = language !== next.language;
    root.lang = language = next.language;
    root.dataset.mode = themeMode = next.theme;
    root.dataset.theme = response.effective;
    if (changed) renderLanguage();
    else if (!db && $(".appearanceBtn"))
      $(".appearanceBtn").outerHTML = appearanceButton();
  } catch (error) {
    if ($("#language")) $("#language").value = language;
    const previous = dialog.querySelector(
      '[name="theme"][value="' + themeMode + '"]',
    );
    if (previous) previous.checked = true;
    failure(error);
  }
});

const pending = new Map(),
  types = () => ({
    login: tr("Inicio de sesión"),
    note: tr("Nota segura"),
    card: tr("Tarjeta"),
  }),
  kindIcon = { login: "key", note: "note", card: "card" };
const call = (op, args = {}) =>
  new Promise((resolve, reject) => {
    pending.set(++rid, { resolve, reject });
    window.ipc.postMessage(JSON.stringify({ ...args, op, rid }));
  });
const toast = (t) => {
  clearTimeout(toastTimer);
  $(".toast").textContent = t;
  toastTimer = setTimeout(() => ($(".toast").textContent = ""), 2900);
};
function failure(e) {
  const el = dialog.open ? $("dialog .err") : $(".auth .err");
  if (el) {
    el.textContent = e.message;
    el.scrollIntoView({ block: "nearest" });
  } else toast(e.message);
}
// A reveal must never prolong an earlier one. Blur and tab switches
// also hide a revealed master password, even before the vault is open.
let peekTimer;
function maskInputs() {
  clearTimeout(peekTimer);
  document.querySelectorAll("input[data-revealed]").forEach((input) => {
    input.type = "password";
    delete input.dataset.revealed;
    const button = input.nextElementSibling;
    if (button?.dataset.a === "peek") button.innerHTML = I("eye");
  });
}
function maskDetail() {
  clearTimeout(hideTimer);
  document.querySelectorAll(".detail [data-shown]").forEach((el) => {
    el.textContent = "••••••••••••";
    delete el.dataset.shown;
    const button = el.closest(".part")?.querySelector('[data-a="reveal"]');
    if (button) button.innerHTML = I("eye");
  });
}
window.addEventListener("blur", () => {
  maskInputs();
  maskDetail();
});
let dirty = false;
dialog.addEventListener("input", (e) => {
  if (mode === "editor" && e.target.matches("[name]")) dirty = true;
});
let importReview=null;
function clearModal() {
  if(importReview){
    call("cancelImport",{token:importReview.token}).catch(()=>{});
    importReview=null;
  }
  maskInputs();
  dirty = false;
  dialog.close();
  dialog.removeAttribute("data-palette");
  dialog.innerHTML = "";
  mode = "";
  genID++;
}
function close() {
  if (mode === "signRequest" && signRequest) {
    call("declinePasskey", { token: signRequest.token }).catch(() => {});
    signRequest = null;
  }
  if (mode === "account") resetGoogle();
  if (mode === "editor" && dirty) {
    const warning = $("#discard");
    if (warning) {
      warning.remove();
      $("#save").hidden = false;
      $("#save").style.display = "";
      $("#dialogName").textContent = dialog.dataset.previous;
      return;
    }
    dialog.dataset.previous = $("#dialogName").textContent;
    $("#dialogName").textContent = tr("¿Descartar cambios?");
    $("#save").style.display = "none";
    dialog
      .querySelector(".modal")
      .insertAdjacentHTML(
        "beforeend",
        `<div id="discard" class="stack"><p>${tr("Si cierras este editor, perderás los cambios sin guardar.")}</p><div class="actions">` +
          btn("close", tr("Seguir editando"), "", "sec") +
          btn("discard", tr("Descartar"), "", "red") +
          "</div></div>",
      );
    $("#discard button").focus();
    return;
  }
  if (mode === "ask" && request) {
    call("cancel", { token: request.token });
    request = null;
  }
  clearModal();
  if (signRequest && db) showSignRequest();
  else if (request && db) choose();
  else if (db) $("#q")?.focus();
  else $(".auth input")?.focus();
}
function modal(name, title, content) {
  maskInputs();
  maskDetail();
  dirty = false;
  mode = name;
  dialog.dataset.kind = name;
  dialog.removeAttribute("data-palette");
  dialog.setAttribute("aria-labelledby", "dialogName");
  dialog.innerHTML = `<div class="modal"><div class="spread head"><h2 id="dialogName">${title}</h2>${icon("close", "close", tr("Cerrar"))}</div>${content}<div class="err" role="alert"></div></div>`;
  const err = dialog.querySelector(".err");
  const row = dialog.querySelector("form>.actions");
  if (row) row.before(err);
  if (!dialog.open) dialog.showModal();
  dialog.scrollTop = 0;
  dialog.querySelector("[autofocus]")?.focus();
}
dialog.addEventListener("cancel", (e) => {
  e.preventDefault();
  close();
});
window.receive = (m) => {
  if (m.event === "browserUnlocked") {
    apply(m.state);
    return;
  }
  if (m.event === "migration") {
    if(db && (!dialog.open || mode==="browser")) migrationGuide();
    else toast(tr("Abre Navegador para iniciar la migración."));
    return;
  }
  if (m.event === "passkey" || m.event === "passkeyExpired") {
    signRequest = m.request || null;
    if (!signRequest && mode === "signRequest") clearModal();
    if (db) showSignRequest();
    else if ($("#waiting")) $("#waiting").textContent = signRequest ? tr("Solicitud de ") + signRequest.rp : "";
    return;
  }
  if (m.event === "theme") {
    if (themeMode === "system") root.dataset.theme = m.theme;
    return;
  }
  if (m.event === "proofExpired") {
    resetGoogle();
    if (mode === "account") accountForm();
    refreshGoogle();
    failure(Error(tr("El acceso de Google caducó. Inicia sesión otra vez.")));
    return;
  }
  if (m.event === "layout") {
    setMode(m.compact);
    return;
  }
  if (m.event === "lock") {
    for (const p of pending.values()) p.reject(Error(tr("Bóveda bloqueada")));
    pending.clear();
    apply(m.state);
    return;
  }
  if (m.event === "request") {
    request = m.request;
    if (db && !dialog.open) choose();
    else if (!db && $("#waiting"))
      $("#waiting").textContent = tr("Solicitud de ") + request.site;
    return;
  }
  if (m.event === "expired") {
    request = null;
    if (mode === "ask") clearModal();
    if ($("#waiting")) $("#waiting").textContent = "";
    toast(tr("La solicitud ha caducado"));
    return;
  }
  let p = pending.get(m.rid);
  if (!p) return;
  pending.delete(m.rid);
  if (m.ok) p.resolve(m.result);
  else p.reject(Error(tr(m.error)));
};
function apply(s) {
  security = {syncPending:s.syncPending,hello:s.hello,usb:s.usb,usbReady:s.usbReady,passkeys:s.passkeys,provider:s.provider};
  signRequest = s.passkeyRequest || null;
  googleEnabled = s.googleEnabled === true;
  linked = !!s.linked;
  loginSeq++;
  googleEmail = "";
  signing = false;
  if (s.shortcut !== undefined) shortcut = s.shortcut;
  db = s.data;
  exists = s.exists;
  connected = s.connected;
  request = s.request;
  clearModal();
  toast("");
  clearInterval(otpTimer);
  clearTimeout(hideTimer);
  if (!db) {
    commands = [];
    collapsed.clear();
    section = "all";
    selected = tag = "";
    auth();
    return;
  }
  if (s.selected) {
    section = "all";
    tag = db.items.find((i) => i.id === s.selected)?.tag || "";
    selected = s.selected;
  }
  if (typeof s.folder === "string") {
    section = "all";
    tag = s.folder;
    collapsed.clear();
  }
  const query = !s.selected && !s.folder && $("#q") ? $("#q").value : "";
  home(query);
  if (request) choose();
  else if (signRequest) showSignRequest();
}
const input = (
  name,
  label,
  placeholder = "",
  val = "",
  secret = false,
  autofocus = false,
) =>
  `<label><span>${label}</span><div class="box"><input ${autofocus ? "autofocus" : ""} name="${name}" placeholder="${esc(placeholder)}" value="${esc(val)}" type="${secret ? "password" : "text"}" autocomplete="off" autocapitalize="off" spellcheck="false">${secret ? icon("peek", "eye", tr("Mostrar u ocultar")) : ""}</div></label>`;

let googleEnabled = false,
  linked = false,
  googleEmail = "",
  signing = false,
  loginSeq = 0;
function resetGoogle() {
  loginSeq++;
  signing = false;
  googleEmail = "";
  if (!preview) call("cancelGoogle").catch(() => {});
}
function googleButton() {
  if (!googleEnabled) return "";
  if (signing)
    return `<div class="googleRow"><span>${tr("Esperando al navegador…")}</span>${btn("googleCancel", tr("Cancelar"), "", "link")}</div>`;
  if (googleEmail)
    return `<div class="googleRow"><span class="cut" title="${esc(googleEmail)}">${I("check")} ${esc(googleEmail)}</span>${btn("googleCancel", tr("Cambiar"), "", "link")}</div>`;
  return `<button type="button" class="googleSign" data-a="google">${tr("Continuar con Google")}</button>`;
}
function refreshGoogle() {
  const area = $("#googleArea");
  if (!area) return;
  area.innerHTML = googleButton();
  const submit = $(
    "#unlock .pri,#create .pri,#restore .pri,#accountChange .pri",
  );
  if (submit)
    submit.disabled =
      signing ||
      (!googleEmail &&
        ((!!$("#unlock") && linked) ||
          (!!$("#accountChange") && !db?.googleEmail)));
  document.querySelectorAll('[data-a="helloUnlock"],[data-a="usbUnlock"]').forEach(el => {el.disabled = signing || (linked && !googleEmail)});
  if ($("#create .hint span"))
    $("#create .hint span").textContent = googleEmail
      ? tr(
          "Para abrir esta bóveda necesitarás esta cuenta, internet y la clave maestra. Guárdala en un lugar seguro.",
        )
      : tr(
          "La clave maestra es imprescindible. Google es opcional y no puede recuperar tus datos.",
        );
}
async function signGoogle() {
  if (signing || !googleEnabled) return;
  const seq = ++loginSeq;
  signing = true;
  googleEmail = "";
  refreshGoogle();
  const err = dialog.open ? $("dialog .err") : $(".auth .err");
  if (err) err.textContent = "";
  try {
    const result = await call("google");
    if (seq !== loginSeq) return;
    googleEmail = result.email;
    if (mode === "account") accountForm();
    else $("[name=pass]")?.focus();
  } catch (e) {
    if (seq === loginSeq) failure(e);
  } finally {
    if (seq === loginSeq) {
      signing = false;
      refreshGoogle();
    }
  }
}
function accountForm() {
  const unlink = !!db.googleEmail;
  modal(
    "account",
    unlink ? tr("Desvincular Google") : tr("Vincular Google"),
    `<form class="stack" id="accountChange" autocomplete="off">
 <p>${unlink ? tr("La cuenta dejará de ser necesaria en este equipo. Las copias anteriores seguirán vinculadas.") : tr("Al activar esta opción, Nácar pedirá esta cuenta y tu clave maestra al desbloquear. Necesitarás conexión a internet.")}</p>
 ${unlink ? `<div class="notice">${esc(db.googleEmail)}</div>` : '<div id="googleArea"></div>'}
 ${unlink || googleEmail ? input("pass", tr("Confirma tu clave maestra"), tr("Clave actual"), "", true, true) + actions(unlink ? tr("Desvincular") : tr("Vincular cuenta")) : ""}
 </form>`,
  );
  refreshGoogle();
}

function auth(restore = false) {
  const create = !exists && !restore;
  main.innerHTML = `
 <section class="auth">${appearanceButton()}<div><div id="floatbuttons">${icon("mini", "panes", tr("Volver al gestor"))}${icon("min", "minus", tr("Minimizar"))}</div><div class="authIcon">${I("lock")}</div><div class="eyebrow">${create ? tr("Primeros pasos") : restore ? tr("Recuperación") : tr("Bóveda local")}</div><h1>${create ? tr("Crea tu bóveda") : restore ? tr("Restaura tu bóveda") : tr("Desbloquear bóveda")}</h1>
 <p>${create ? tr("Elige una frase maestra de al menos 14 caracteres. Prueba con cinco palabras al azar.") : restore && !googleEnabled ? tr("Usa la clave maestra de una copia local sin vincular.") : linked && !googleEnabled ? tr("Esta bóveda necesita la versión con Google y el proyecto Firebase original.") : restore ? tr("Si tu copia está vinculada, inicia sesión con Google. Usa la clave maestra de esa copia.") : linked ? tr("Confirma tu cuenta de Google y escribe tu clave maestra.") : tr("Escribe tu clave maestra para desbloquear Nácar.")}</p><p id="waiting">${request || signRequest ? tr("Solicitud de ") + esc(request?.site || signRequest.rp) : ""}</p>
 ${restore && exists ? `<div class="notice">${tr("Al elegir una copia válida se sustituirá la bóveda de este equipo. El archivo actual se conservará cifrado como anterior-… en la carpeta de datos.")}</div>` : ""}<form id="${create ? "create" : restore ? "restore" : "unlock"}" class="stack" autocomplete="off">
 ${googleEnabled && (linked || create || restore) ? `<div id="googleArea"></div>` : ""}
 ${!create && !restore ? (security.hello ? btn("helloUnlock","Windows Hello","face") : "") + (security.usb === "quick" ? btn("usbUnlock",tr("Usar llave USB"),"usb") : security.usb === "strict" ? '<div class="notice">'+tr("Conecta una de las dos llaves registradas.")+'</div>' : "") : ""}
 ${input("pass", tr("Clave maestra"), create ? tr("Mínimo 14 caracteres") : tr("Tu clave maestra"), "", true, true)}
 ${create ? input("repeat", tr("Confirmar clave"), tr("Repite tu clave maestra"), "", true) + `<div class="hint">${I("info")}<span>${tr("Guárdala en un lugar seguro. Si la olvidas, no podremos recuperar tus datos.")}</span></div>` : ""}
 <div class="err" role="alert"></div><button class="pri">${create ? tr("Crear bóveda") : restore ? tr("Elegir copia cifrada") : tr("Desbloquear")}${I("arrow")}</button></form>
 ${btn(restore ? "back" : "restore", restore ? tr("Volver") : tr("Restaurar una copia"), restore ? "" : "folder", "link")}
 <div class="row foot">${I("shield")} Argon2id &nbsp;·&nbsp; XChaCha20-Poly1305</div></div></section>`;
  if (!googleEnabled && linked && !restore) {
    $("#unlock").hidden = true;
    $("#unlock").style.display = "none";
    $(".appearanceBtn").focus();
    return;
  }
  refreshGoogle();
  if (linked && !restore) $("#googleArea button")?.focus();
  else $(".auth input").focus();
}
const sections = () => ({
  all: ["grid", tr("Todo")],
  favorite: ["star", tr("Favoritos")],
  login: ["key", tr("Inicios de sesión")],
  note: ["note", tr("Notas seguras")],
  card: ["card", tr("Tarjetas")],
  health: ["shield", tr("Seguridad")],
  trash: ["trash", tr("Papelera")],
});
const belongs = (x, k) =>
  k === "trash"
    ? x.deleted
    : !x.deleted &&
      (k === "all" ||
        k === x.kind ||
        (k === "favorite" && x.favorite) ||
        (k === "health" && (x.weak || x.reuse)));
function home(q = "") {
  const nav = (k) =>
    `<button data-a="section" data-k="${k}" class="${k === section && !tag ? "active" : ""}">${I(sections()[k][0])}${sections()[k][1]}</button>`;
  main.innerHTML = `<header class="topline"><div class="menubar desktopbar"><button data-a="file">${tr("Archivo")}</button><button data-a="view">${tr("Ver")}</button><button data-a="tools">${tr("Herramientas")}</button></div><div class="mobilebar"><div class="grow drag"></div><button data-a="mini">${tr("Abrir gestor")}</button>${icon("min", "minus", tr("Minimizar"))}</div><div class="search">${I("search")}<input type="search" id="q" value="${esc(q)}" placeholder="${tr("Buscar en la bóveda")}" aria-label="${tr("Buscar")}" autocomplete="off"></div><div class="topactions">${btn("new", tr("Nuevo"), "plus", "newbtn")}${icon("lock", "lock", tr("Bloquear bóveda"))}</div></header><aside><div class="sideTitle">${tr("Mi bóveda")}</div>${["all", "favorite", "login", "note", "card", "trash"].map(nav).join("")}${tree()}<div class="push"></div><div class="slabel">${tr("Utilidades")}</div>${nav("health")}${btn("generator", tr("Generador"), "wand", "")}${btn("browser", tr("Navegador"), "globe", "")}<div class="sidefoot">${btn("settings", tr("Ajustes"), "settings", "")}</div></aside><div role="separator" aria-label="${tr("Ancho del árbol")}" class="treeGrip"></div>
 <div class="workspace"><div class="columns"><section class="list"><div class="listHead"></div><div class="entries"></div></section><div role="separator" aria-label="${tr("Altura de detalles")}" class="grip"></div><section class="detail"></section></div><footer><button id="quick" data-a="quick"></button>${btn("palette", tr("Acciones"), "", "")}</footer></div>`;
  $("#q").oninput = () => {
    updateList();
  };
  updateList();
  $("#q").focus();
}
function avatar(x, big = false) {
  const hues = [
    "#2a423e,#9ce0d4",
    "#2e3953,#a8c8ff",
    "#543a2e,#ffb894",
    "#403450,#ceb3fa",
    "#513342,#ffaec3",
    "#354635,#acdb96",
  ];
  let [bg, fg] =
    hues[
      Array.from(x.title).reduce((a, c) => a + c.codePointAt(0), 0) %
        hues.length
    ].split(",");
  const known = {
    facebook: "#1877ee",
    github: "#404047",
    netflix: "#a71728",
    spotify: "#12814e",
    linkedin: "#146db6",
    microsoft: "#3a78bd",
    figma: "#7644c9",
    proton: "#6653c7",
  }[x.title.toLowerCase().split(" ")[0]];
  if (known && typeof known === "string") {
    bg = known;
    fg = "#fff";
  }
  return `<span class="avatar ${big ? "big" : ""}" style="background:${bg};color:${fg}">${x.kind === "login" ? (known === "#1877ee" ? '<b style="font:bold 1.48em Arial;align-self:end;line-height:1">f</b>' : esc(Array.from(x.title)[0]?.toUpperCase())) : I(kindIcon[x.kind])}</span>`;
}
const normalize = (s) =>
  s
    .toLowerCase()
    .normalize("NFD")
    .replace(/\p{Diacritic}/gu, "");
const account = (x, ask = false) =>
  `<button class="${ask ? "account" : "entry" + (x.id === selected ? " selected" : "")}" data-a="${ask ? "fill" : "select"}" data-id="${esc(x.id)}">${avatar(x)}<div><b>${esc(x.title)}</b><small>${esc(x.user || x.urls.split("\n")[0] || types()[x.kind])}</small></div>${ask ? I("arrow") : x.favorite ? ' <span class="gold">' + I("star") + "</span>" : ""}</button>`;

let widths = [25, 24, 20, 16, 15];
let sortCol = "title",
  order = 1,
  collapsed = new Set();
function pathsInVault() {
  const paths = new Set(db.folders || []);
  for (const x of db.items)
    if (x.tag) {
      let name = "";
      for (const p of x.tag.split("/")) {
        name = name ? name + "/" + p : p;
        paths.add(name);
      }
    }
  return [...paths].sort((a, b) => a.localeCompare(b, language));
}
function tree() {
  const paths = pathsInVault();
  const branch = (base, depth) =>
    paths
      .filter(
        (path) => path.slice(0, Math.max(0, path.lastIndexOf("/"))) === base,
      )
      .map((path) => {
        const children = paths.some((name) => name.startsWith(path + "/")),
          fold = collapsed.has(path);
        const count = db.items.filter(
          (x) => !x.deleted && (x.tag === path || x.tag.startsWith(path + "/")),
        ).length;
        return `<div class="treeLine ${path === tag ? "active" : ""}" style="padding-left:${depth * 12}px">
 ${children ? `<button class="twisty" data-a="fold" aria-label="${tr("Expandir o contraer")}" data-t="${esc(path)}">${fold ? "▸" : "▾"}</button>` : '<span class="space"></span>'}
 <button class="folder" data-a="tag" data-t="${esc(path)}" title="${esc(path)}">${I("folder")}<span class="cut">${esc(path.split("/").pop())}</span></button></div>${children && !fold ? branch(path, depth + 1) : ""}`;
      })
      .join("");
  return `<div class="slabel spread">${tr("Carpetas")} ${icon("newFolder", "plus", tr("Nueva carpeta"))}</div><div class="tree">${branch("", 0) || btn("newFolder", tr("Nueva carpeta"), "folder", "")}</div>`;
}
function editFolder(op) {
  const previous = op === "renameFolder" ? tag : "";
  const initial = op === "subfolder" ? tag + "/" : previous;
  modal(
    "folder",
    previous ? tr("Renombrar o mover") : tr("Nueva carpeta"),
    `<form id="folderEdit" class="stack"><input type="hidden" name="old" value="${esc(previous)}">${input("name", tr("Ruta de la carpeta"), tr("Personal/Redes"), initial, false, true)}<p>${tr("Usa / para anidar carpetas. Al mover una carpeta, también se trasladan sus elementos y subcarpetas.")}</p>${actions()}</form>`,
  );
}
function table(items) {
  const cols = [
    ["title", tr("Nombre")],
    ["user", tr("Usuario")],
    ["urls", tr("Sitio web")],
    ["tag", tr("Carpeta")],
    ["modified", tr("Modificación")],
  ];
  const td = (v) =>
    `<td title="${esc(v)}"><span class="cut">${esc(v || "—")}</span></td>`;
  return `<table aria-label="${tr("Elementos")}"><colgroup>${widths.map((n) => '<col style="width:' + n + '%">').join("")}</colgroup>
 <thead><tr>${cols.map(([key, l], i) => `<th><button data-a="sort" data-k="${key}">${l} ${sortCol === key ? (order === 1 ? "↑" : "↓") : ""}</button>${i === 4 ? "" : '<div class="colGrip" data-i="' + i + '"></div>'}</th>`).join("")}</tr></thead>
 <tbody>${items
   .map(
     (
       x,
     ) => `<tr class="entry ${x.id === selected ? "selected" : ""}" data-a="select" data-id="${esc(x.id)}" aria-selected="${x.id === selected}">
 <td><div class="row">${avatar(x)}<span class="cut" title="${esc(x.title)}">${esc(x.title)}</span>${x.favorite ? '<span class="gold">' + I("star") + "</span>" : ""}${x.weak || x.reuse ? `<span class="alert" title="${tr("Revisar seguridad")}">!</span>` : ""}</div></td>
 ${td(x.user)}${td(
   (x.urls || "")
     .split("\n")[0]
     .replace(/^https:\/\//, "")
     .split("/")[0],
 )}${td(x.tag)}${td(new Date(x.modified * 1000).toLocaleDateString(language === "en" ? "en-US" : "es-ES", { dateStyle: "short" }))}</tr>`,
   )
   .join("")}</tbody></table>`;
}
function updateList() {
  const q = normalize($("#q").value.trim());
  let items = db.items.filter(
    (x) =>
      belongs(x, section) &&
      (!tag || tag === x.tag || x.tag.startsWith(tag + "/")) &&
      normalize([x.title, x.user, x.urls, x.tag].join(" ")).includes(q),
  );
  items.sort(
    (a, b) =>
      order *
      (sortCol === "modified"
        ? a.modified - b.modified
        : String(a[sortCol]).localeCompare(String(b[sortCol]), language, {
            numeric: true,
          })),
  );
  if (!items.some((x) => x.id === selected)) selected = items[0]?.id || "";
  $(".listHead").hidden = !(tag || section === "health" || q);
  $(".listHead").innerHTML =
    `<div class="row grow"><h2 class="cut">${esc(tag || sections()[section][1])}</h2><span class="qty">${items.length}</span></div>
 ${section === "health" ? `<small>${tr("Claves cortas, comunes o repetidas")}</small>` : ""}
 <div class="row tableActions">${tag ? icon("subfolder", "plus", tr("Nueva subcarpeta")) + icon("renameFolder", "edit", tr("Renombrar o mover carpeta")) + icon("removeFolder", "trash", tr("Eliminar carpeta vacía")) : ""}${icon("toggleDetail", "panes", tr("Mostrar u ocultar detalles · Ctrl D"))}</div>`;
  $(".entries").innerHTML = compact
    ? items.map((x) => account(x)).join("")
    : table(items);
  if (!items.length && compact)
    $(".entries").insertAdjacentHTML(
      "beforeend",
      `<div class="empty muted">${I(q ? "search" : sections()[section][0])}${q ? tr("Sin coincidencias") : section === "health" ? tr("Sin avisos") : tr("Sin elementos")}${!q ? btn("new", tr("Añadir elemento"), "plus", "sec") : ""}</div>`,
    );
  detail();
}
const current = () => db?.items.find((x) => x.id === selected);
function detail() {
  clearInterval(otpTimer);
  clearTimeout(hideTimer);
  const x = current(),
    d = $(".detail");
  d.scrollTop = 0;
  $("#quick").innerHTML =
    x && !x.deleted
      ? x.kind === "note"
        ? tr("Copiar nota")
        : x.kind === "card"
          ? tr("Copiar número")
          : tr("Copiar contraseña")
      : "";
  $(".columns").classList.toggle("blank", !x && !compact);
  if (!x) {
    let first = !db.items.length && section === "all" && !$("#q").value;
    let healthy = section === "health" && !$("#q").value;
    d.innerHTML = `<div class="empty"><div class="artwork"><span class="tile"></span><span class="tile"></span><span class="tile">${I(healthy ? "shield" : first ? "key" : sections()[section][0])}</span></div><h2>${first ? tr("Tu bóveda está lista") : healthy ? tr("Sin alertas locales") : tr("Nada por aquí")}</h2><p>${first ? tr("Añade tu primera cuenta o importa contraseñas de tu navegador desde un archivo CSV.") : healthy ? tr("No se han detectado contraseñas cortas, comunes o repetidas con las reglas locales.") : tr("Prueba otra búsqueda o cambia el filtro.")}</p><div class="row">${first ? btn("addLogin", tr("Añadir cuenta"), "plus", "pri") + btn("import", tr("Importar CSV"), "up") : btn("reset", tr("Ver todo"), "grid")}</div>${first ? btn("browser", tr("Configurar autocompletado"), "globe", "link") : ""}</div>`;
    return;
  }
  const secret = (field, title, idx = 0) =>
    `<div class="row part"><div class="grow"><small>${title}</small><div class="value mono" id="${field}${idx}">••••••••••••</div></div>${icon("reveal", "eye", tr("Mostrar u ocultar"), `data-field="${field}" data-index="${idx}"`)}${icon("copy", "copy", tr("Copiar"), `data-field="${field}" data-index="${idx}"`)}</div>`;
  d.innerHTML = `<div class="inner"><div class="spread tools"><div class="actions">${x.deleted ? btn("recover", tr("Restaurar"), "refresh") : `<span class="${x.favorite ? "gold" : ""}">${icon("favorite", "star", tr("Favorito"))}</span>${icon("trash", "trash", tr("Mover a la papelera"))}${btn("edit", tr("Editar"), "edit")}`}</div></div>
 <div class="row title"><div class="grow"><h2>${esc(x.title)}</h2><div class="badges">${x.deleted ? `<span class="tag warn">${tr("En la papelera")}</span>` : x.kind === "login" ? (x.weak ? `<span class="tag warn">${tr("Revisar clave")}</span>` : "") + (x.reuse ? `<span class="tag warn">${tr("Reutilizada")}</span>` : "") : ""}</div></div></div>
 <div class="panel">${x.user ? `<div class="row part"><div class="grow"><small>${x.kind === "card" ? tr("Titular") : tr("Usuario o correo")}</small><div class="value">${esc(x.user)}</div></div>${icon("copy", "copy", tr("Copiar usuario"), 'data-field="user"')}</div>` : ""}
 ${x.kind === "note" ? "" : secret("password", x.kind === "login" ? tr("Contraseña") : tr("Número de tarjeta"))}
 ${x.otp ? `<div class="row part"><div class="grow"><small>${tr("Código de verificación")}</small><span class="mono" id="otp"></span></div><small id="seconds"></small>${icon("copy", "copy", tr("Copiar código"), 'data-field="code"')}</div>` : ""}
 ${x.kind === "note" ? secret("notes", tr("Contenido")) : ""}
 </div>
 ${
   x.urls
     ? `<div class="panel">${x.urls
         .split("\n")
         .map(
           (u, i) =>
             `<div class="row part"><div class="grow"><small>${tr("Sitio web")}</small><span class="value">${esc(u)}</span></div>${icon("open", "open", tr("Abrir sitio"), `data-index="${i}"`)}</div>`,
         )
         .join("")}</div>`
     : ""
 }
 ${x.notes && x.kind !== "note" ? `<div class="panel">${secret("notes", tr("Notas"))}</div>` : ""}
 ${x.history ? `<details class="panel"><summary class="part">${tr("Claves anteriores (")}${x.history})</summary>${Array.from({ length: x.history }, (_, i) => secret("history", tr("Anterior ") + (i + 1), i)).join("")}${btn("forget", tr("Borrar historial"), "", "danger")}</details>` : ""}
 <div class="spread bottom">${x.deleted ? btn("erase", tr("Eliminar"), "trash", "danger") : ""}</div></div>`;
  if (x.otp) {
    let step = -1;
    async function tick() {
      let t = Math.floor(Date.now() / 1000);
      if (!$("#otp")) return;
      $("#seconds").textContent = 30 - (t % 30) + " s";
      if (step !== Math.floor(t / 30)) {
        step = Math.floor(t / 30);
        let c = await call("secret", { id: x.id, field: "code" });
        if (current() === x && $("#otp"))
          $("#otp").textContent = c.slice(0, 3) + " " + c.slice(3);
      }
    }
    tick().catch(failure);
    otpTimer = setInterval(() => tick().catch(failure), 1000);
  }
}
function choose() {
  if (!request || !db) return;
  const rows = request.ids
    .map((id) => db.items.find((x) => x.id === id))
    .filter(Boolean);
  if (request.manage) {
    const list=rows.map(x=>account(x,true).replace('data-a="fill"','data-a="manageBrowser"')).join("");
    modal("ask",tr("Guardar o actualizar"),`<div class="stack">
      <div class="siteName"><small>${tr("Comprueba el sitio antes de continuar")}</small><b dir="ltr">${esc(request.site)}</b></div>
      <p>${tr("Escribe o genera la contraseña en Nácar. La extensión no lee lo que escribes.")}</p>
      ${btn("manageBrowser",tr("Crear cuenta para este sitio"),"plus","pri")}
      ${list ? '<p>'+tr("Actualizar una cuenta existente")+'</p>'+list : ""}
      ${btn("close",tr("Cancelar"))}</div>`);
    return;
  }
  modal(
    "ask",
    tr("Autocompletar"),
    `<div class="stack"><div><p>${tr("Comprueba el sitio antes de continuar")}</p><div class="site">${esc(request.site)}</div></div>${rows.length ? `<p>${request.usernameOnly ? tr("Solo se enviará el nombre de usuario.") : tr("Elige una cuenta para enviar su usuario y contraseña a esta página.")}</p>${rows.map((x) => account(x, true)).join("")}` : `<p>${tr("No hay cuentas para este origen exacto. Añade una cuenta o edita los sitios de una existente.")}</p>${btn("fromBrowser", tr("Crear cuenta para este sitio"), "plus", "pri")}`}${btn("close", tr("Cancelar"))}</div>`,
  );
}
const actions = (title = tr("Guardar")) =>
  `<div class="actions">${btn("close", tr("Cancelar"), "", "")}<button class="pri">${title}</button></div>`;

function newItem() {
  const hints = {
    login: tr("Usuario, contraseña y verificación"),
    note: tr("Texto privado o códigos de recuperación"),
    card: tr("Datos de una tarjeta de pago"),
  };
  modal(
    "new",
    tr("Nuevo elemento"),
    `<div class="choices">${Object.entries(types())
      .map(
        ([k, t]) =>
          `<button class="itemChoice" data-a="add" data-k="${k}"><span class="choiceArt">${I(kindIcon[k])}</span><span class="grow"><b>${t}</b><small>${hints[k]}</small></span><span class="next">›</span></button>`,
      )
      .join("")}</div>`,
  );
}
const textarea = (k, label, val, ph = "", rows = 2) =>
  `<label class="textBlock"><span>${label}</span><textarea name="${k}" rows="${rows}" placeholder="${ph}">${esc(val)}</textarea></label>`;
function editor(kind, x = {}) {
  const login = kind === "login",
    card = kind === "card";
  const title = {
    login: tr("Nuevo inicio de sesión"),
    note: tr("Nueva nota"),
    card: tr("Nueva tarjeta"),
  };
  const field = login
    ? `<div class="passwordLine">${input("password", tr("Contraseña"), tr("Escribe o genera una clave"), x.password, true)}${icon("inline", "wand", tr("Generar contraseña"))}<div id="inline"></div></div>`
    : card
      ? input(
          "password",
          tr("Número"),
          tr("Número de la tarjeta"),
          x.password,
          true,
        )
      : "";
  const folder =
    input("tag", tr("Carpeta"), tr("Sin carpeta"), x.tag ?? tag).replace(
      'name="tag"',
      'name="tag" list="folders"',
    ) +
    '<datalist id="folders">' +
    pathsInVault()
      .map((t) => '<option value="' + esc(t) + '">')
      .join("") +
    "</datalist>";
  const tabs = login
    ? `<div class="tabs">${[tr("Cuenta"), tr("Notas"), tr("Verificación")].map((t, i) => `<button type="button" data-a="edTab" data-i="${i}" aria-pressed="${i === 0}">${t}</button>`).join("")}</div>`
    : "";
  modal(
    "editor",
    x.id
      ? {
          login: tr("Editar cuenta"),
          card: tr("Editar tarjeta"),
          note: tr("Editar nota"),
        }[kind]
      : title[kind],
    `<form id="save" autocomplete="off">
 <input type="hidden" name="kind" value="${esc(kind)}"><input type="hidden" name="id" value="${esc(x.id || "")}">
 ${tabs}<div class="editorBody">
 <section class="editTab">
 ${input("title", tr("Nombre"), login ? tr("Ej. Facebook") : card ? tr("Ej. Tarjeta personal") : tr("Título de la nota"), x.title, false, true)}
 ${login || card ? input("user", login ? tr("Usuario") : tr("Titular"), login ? tr("Correo o nombre de usuario") : tr("Nombre del titular"), x.user) : ""}${field}
 ${login ? textarea("urls", tr("Sitios HTTPS"), x.urls, "https://www.facebook.com", 2) + `<small class="under">${tr("Una dirección por línea. Solo se usará el dominio exacto.")}</small>` : textarea("notes", card ? tr("Notas privadas") : tr("Contenido"), x.notes, card ? tr("Información adicional") : tr("Escribe tu nota…"), 5)}
 <div class="rule"></div>${folder}
 <label class="checkrow"><input type="checkbox" name="favorite" ${x.favorite ? "checked" : ""}>${tr("Marcar como favorito")}</label>
 </section>
 ${login ? `<section class="editTab standalone" hidden>${textarea("notes", tr("Notas privadas"), x.notes, tr("Añade información de esta cuenta…"), 8)}</section><section class="editTab standalone" hidden><p>${tr("Genera códigos de seis dígitos en este equipo a partir de la clave de configuración del sitio.")}</p>${input("otp", tr("Clave TOTP"), tr("Secreto en Base32"), x.otp, true)}<small>${tr("Compatible con SHA-1 y periodos de 30 segundos. Guarda los códigos de recuperación por separado.")}</small></section>` : ""}
 </div>${actions(x.id ? tr("Guardar cambios") : tr("Guardar"))}</form>`,
  );
}
function showTab(n) {
  maskInputs();
  dialog.querySelectorAll(".editTab").forEach((el, i) => (el.hidden = i !== n));
  dialog
    .querySelectorAll(".tabs button")
    .forEach((el, i) => el.setAttribute("aria-pressed", String(i === n)));
  dialog
    .querySelector(
      ".editTab:not([hidden]) input,.editTab:not([hidden]) textarea",
    )
    ?.focus();
}
function generator(inline = false) {
  const body = `<div class="stack genStack"><div class="generator"><div class="generated"></div><div class="spread"><b id="length">${tr("24 caracteres")}</b>${icon("refresh", "refresh", tr("Volver a generar"))}</div><input aria-label="${tr("Longitud")}" type="range" min="12" max="96" value="24" id="len"><div class="spread">${[tr("Mayúsculas"), tr("Dígitos"), tr("Símbolos")].map((t, i) => `<label><input id="${["upper", "digits", "symbols"][i]}" type="checkbox" checked>${t}</label>`).join("")}</div></div><div class="actions">${inline ? btn("use", tr("Usar contraseña"), "check", "pri") : btn("useNew", tr("Crear cuenta"), "plus") + btn("copyGen", tr("Copiar"), "copy", "pri")}</div></div>`;
  if (inline) {
    $("#inline").innerHTML = body;
    $("#inline").scrollIntoView({ block: "nearest" });
  } else modal("generator", tr("Generar contraseña"), body);
  $(".generator").oninput = () => generate().catch(failure);
  generate().catch(failure);
}
async function generate() {
  let len = +$("#len").value,
    gen = ++genID;
  $("#length").textContent = len + tr(" caracteres");
  let s = await call("generate", {
    len,
    upper: $("#upper").checked,
    digits: $("#digits").checked,
    symbols: $("#symbols").checked,
  });
  if (gen === genID && $(".generated"))
    $(".generated").innerHTML = [...s]
      .map((c) =>
        /\d/.test(c)
          ? `<span>${c}</span>`
          : /[a-z]/i.test(c)
            ? c
            : `<i>${esc(c)}</i>`,
      )
      .join("");
}
let security = {}, signRequest = null;
const methodRow = (op, k, title, caption) =>
  `<button type="button" class="methodRow" data-a="${op}">${I(k)}<span><b>${title}</b><small>${caption}</small></span>${I("arrow")}</button>`;
function accessPanel() {
  const active = security.hello ? tr("Activo en esta sesión") : tr("Usar PIN, huella o rostro");
  const usb = security.usb === "strict" ? tr("Clave maestra y llave") :
    security.usb === "quick" ? tr("Clave maestra o llave") : tr("Añadir una llave FIDO2");
  const count = security.passkeys?.length || 0;
  modal("access", tr("Acceso y passkeys"), `<div class="stack">
    <div class="methodList">
      ${methodRow("helloPanel","face","Windows Hello",security.usb === "strict" ? tr("Bloqueado por el modo estricto") : active)}
      ${methodRow("usbPanel","usb",tr("Llaves de seguridad"),usb)}
      ${methodRow("keysPanel","passkey",tr("Passkeys de sitios web"),count ? count + tr(" guardadas en esta bóveda") : tr("Configurar el proveedor de Windows"))}
    </div>
    ${btn("settings",tr("Volver a ajustes"),"","link")}
  </div>`);
}
function guarded(op, title, description, submit, fields = "") {
  modal("guarded", title, `<form id="${op}" class="stack" autocomplete="off">
    <p>${description}</p>${fields}
    ${input("pass",tr("Clave maestra"),"","",true,true)}
    ${actions(submit)}</form>`);
}
function helloPanel() {
  if (security.usb === "strict") {
    modal("access", "Windows Hello", `<div class="stack"><p>${tr("El modo estricto requiere la llave física en cada apertura.")}</p>${btn("access",tr("Volver"))}</div>`);
    return;
  }
  if (security.hello) {
    guarded("disableHello","Windows Hello",tr("Se eliminará el acceso rápido de esta sesión."),tr("Desactivar"));
    return;
  }
  guarded("enableHello","Windows Hello",
    tr("Usa el PIN, la huella o el rostro al volver a abrir la bóveda. El acceso caduca tras 8 horas o al cerrar Nácar."),
    tr("Activar ahora"),`<label class="safetyCheck"><input type="checkbox" name="confirm"/><span>${tr("Pedir Hello al editar, guardar cuentas, mostrar o copiar contraseñas y notas, autocompletar, revisar o importar CSV y guardar copias.")}</span></label>`);
}
function usbPanel() {
  const choices = [
    ["quick",tr("Acceso rápido"),tr("Usa tu clave maestra o una llave con verificación de usuario.")],
    ["strict",tr("Modo estricto"),tr("Exige clave maestra y una de dos llaves registradas. Si pierdes las dos, perderás el acceso.")],
  ];
  if (security.usb !== "off") choices.push(["off",tr("Quitar las llaves"),tr("Volver a la protección por clave maestra.")]);
  if (!security.usbReady) {
    modal("access",tr("Llaves de seguridad"),`<p>${tr("Se necesita WebAuthn con PRF en Windows y una llave FIDO2 USB compatible.")}</p>`);
    return;
  }
  guarded("setUsb",tr("Llaves de seguridad"),
    tr("Prepara una copia cifrada. Windows pedirá registrar y verificar cada llave varias veces. Las copias anteriores mantienen el acceso anterior."),
    tr("Continuar"),
    `<div class="methodList">${choices.map(([value,title,info],i)=>`<label class="methodRow"><input type="radio" name="policy" value="${value}" required ${security.usb==="off"&&i===0?"checked":""}/><span><b>${title}</b><small>${info}</small></span></label>`).join("")}</div>
    <div class="notice">${tr("Al cambiar de método se reemplazan las llaves registradas. La protección USB requiere esta versión de Nácar o una posterior.")}</div>`);
}
function keysPanel() {
  const state = security.provider, stored = security.passkeys || [];
  const registered = ["on","disabled"].includes(state);
  const label = {
    portable: tr("El proveedor requiere una edición MSIX firmada y de confianza. En la edición portátil puedes consultar y eliminar passkeys."),
    unavailable: tr("Windows no pudo iniciar el proveedor. Reinicia Nácar."),
    unsupported: tr("El proveedor necesita una versión actualizada de Windows 11 con WebAuthn 9."),
    off: tr("Activa Nácar para crear y usar passkeys en Windows. Cada solicitud requiere tu aprobación y Windows Hello."),
    disabled: tr("Activa Nácar en las opciones avanzadas de passkeys de Windows."),
    on: tr("Nácar está activo en Windows. Confirma el dominio y la cuenta antes de aprobar."),
  }[state];
  modal("keys", tr("Passkeys de sitios web"),`<div class="stack">
    <p>${label || ""}</p>
    ${registered && security.syncPending ? '<div class="notice">'+tr("Actualiza las cuentas en Windows para que las sugerencias coincidan con esta bóveda.")+'</div>' : ""}
    ${state==="off" ? btn("providerOn",tr("Registrar en Windows"),"passkey","pri") : ""}
    ${registered ? btn("providerSettings",tr("Abrir opciones de Windows"),"open")+btn("providerSync",tr("Actualizar cuentas en Windows"),"refresh") : ""}
    ${stored.length ? `<div class="methodList">${stored.map(c=>`<div class="methodRow">${I("passkey")}<span><b>${esc(c.rp)}</b><small>${esc(c.name)}</small></span>${icon("removePasskey","trash",tr("Eliminar"),`data-id="${esc(c.id)}"`)}</div>`).join("")}</div>` : ""}
    ${registered ? btn("providerOff",tr("Desregistrar proveedor"),"","link") : ""}
    ${btn("access",tr("Volver"),"","link")}
  </div>`);
}
function showSignRequest() {
  if (!signRequest || !db || dialog.open) return;
  const {name,rp,accounts,error} = signRequest;
  const title = name ? tr("Crear passkey") : tr("Usar passkey");
  const choices = error ? `<p>${tr(error)}</p>` : name
    ? `<p>${esc(name)}</p><p>${tr("La primera passkey actualiza el formato de la bóveda. Las versiones antiguas no podrán abrirla.")}</p>${btn("approvePasskey",tr("Crear con Windows Hello"),"face","pri")}`
    : accounts.map(c=>`<button type="button" class="account" data-a="approvePasskey" data-id="${esc(c.id)}">${I("passkey")}<b>${esc(c.name)}</b></button>`).join("");
  modal("signRequest",title,`<div class="stack"><div class="siteName"><small>${tr("Dominio solicitado")}</small><b dir="ltr">${esc(rp)}</b></div>${choices}${btn("close",tr("Cancelar"),"","sec")}</div>`);
}

function settings() {
  modal(
    "settings",
    tr("Ajustes"),
    `<div class="stack"><div class="panel">${appearanceRows()}${db.googleEmail ? `<div class="part"><small>${tr("Cuenta de Google")}</small><span class="cut">${esc(db.googleEmail)}</span></div>` : ""}<div class="spread part"><div><b>${tr("Bloqueo automático")}</b><p>${tr("Sin actividad en Nácar")}</p></div><select id="minutes" aria-label="${tr("Minutos")}">${[1, 2, 5, 10, 15, 30].map((n) => `<option value="${n}" ${n === db.minutes ? "selected" : ""}>${n} min</option>`).join("")}</select></div><div class="spread part"><b>${tr("Portapapeles")}</b><small>${tr("Borrado en 25 s")}</small></div></div>
 ${preview ? "" : btn("access",tr("Acceso y passkeys"),"passkey")+btn("browser",tr("Navegador"),"globe")}${!googleEnabled ? "" : btn("account", db.googleEmail ? tr("Desvincular Google") : tr("Vincular Google"), "shield")}${btn("rotate", tr("Cambiar clave maestra"), "key")}${btn("backup", tr("Guardar copia cifrada"), "download")}${btn("import", tr("Importar desde CSV"), "up")}${btn("folder", tr("Abrir carpeta de datos"), "folder")}
 <p>${tr("La bóveda se guarda en este equipo. Conserva una copia cifrada fuera del PC. Puedes restaurarla desde la pantalla de bloqueo.")}</p><small>Nácar 2.0 · Beta 2 · Windows x64</small></div>`,
  );
  $("#minutes").onchange = async (e) => {
    try {
      apply(await call("minutes", { minutes: +e.target.value }));
      toast(tr("Tiempo actualizado"));
    } catch (e) {
      failure(e);
    }
  };
}
function migrationGuide(){
  modal("migration",tr("Migrar contraseñas"),`<div class="stack">
    <div class="siteName"><small>Google Password Manager · Microsoft Edge · Brave</small><b>${tr("Importar desde CSV")}</b></div>
    <ol class="guide"><li>${tr("En el gestor del navegador, abre Configuración y exporta las contraseñas.")}</li>
    <li>${tr("Elige el archivo en Nácar. Revisa los duplicados y decide cómo resolver cada conflicto.")}</li>
    <li>${tr("Verifica las cuentas y elimina el CSV. Si pausaste el autocompletado, vuelve a elegir tu modo en la extensión.")}</li></ol>
    <div class="notice">${tr("El CSV contiene contraseñas en texto claro. Evita las carpetas sincronizadas. No se importan passkeys.")}</div>
    <div class="actions">${btn("close",tr("Cancelar"))}${btn("csv",tr("Elegir archivo"),"folder","pri")}</div></div>`);
}
function reviewImport(plan){
  importReview=plan;
  const choices=plan.conflicts.map(()=>"keep");
  let page=0;
  const draw=()=>{
    const pageSize=4;
    const first=page*pageSize;
    const rows=plan.conflicts.slice(first,first+pageSize).map((x,i)=>`
      <label class="resolve"><span><b dir="ltr">${esc(x.site||tr("Sin sitio HTTPS"))}</b><small dir="auto">${esc(x.user||tr("Sin usuario"))}</small></span>
        <select data-row="${first+i}">
          <option value="keep">${tr("Omitir")}</option>
          <option value="add">${tr("Añadir aparte")}</option>
          ${x.update?'<option value="update">'+tr("Actualizar clave")+'</option>':""}
        </select></label>`).join("");
    modal("review",tr("Revisar importación"),`<div class="stack">
      <div class="importCounts">${[[plan.added,tr("Nuevas")],[plan.duplicates,tr("Duplicadas")],[plan.conflicts.length,tr("Conflictos")],[plan.skipped,tr("No válidas")]].map(([n,k])=>'<span><b>'+n+'</b>'+k+'</span>').join("")}</div>
      ${plan.disabled?'<p>'+plan.disabled+' '+tr("sin autocompletar por URL no válida o sin HTTPS.")+'</p>':""}
      ${rows?`<p>${tr("Los conflictos se omiten por defecto. Actualizar cambia solo la contraseña y conserva el historial.")}</p><div class="methodList">${rows}</div>`:""}
      ${plan.conflicts.length>pageSize?`<div class="spread"><button type="button" id="prev" ${page===0?"disabled":""}>${tr("Anterior")}</button><small>${page+1} / ${Math.ceil(plan.conflicts.length/pageSize)}</small><button type="button" id="next" ${first+pageSize>=plan.conflicts.length?"disabled":""}>${tr("Siguiente")}</button></div>`:""}
      <div class="actions">${btn("close",tr("Cancelar"))}${btn("applyImport",tr("Importar"),"up","pri")}</div></div>`);
    const applyButton=$('[data-a="applyImport"]');
    const sync=()=>{
      const count=plan.added+choices.filter(x=>x!=="keep").length;
      applyButton.disabled=count===0;
      applyButton.textContent=tr("Importar")+" ("+count+")";
    };
    dialog.querySelectorAll("select[data-row]").forEach(el=>{
      el.value=choices[el.dataset.row];
      el.onchange=()=>{choices[el.dataset.row]=el.value;sync()};
    });
    sync();
    if($("#prev"))$("#prev").onclick=()=>{page--;draw()};
    if($("#next"))$("#next").onclick=()=>{page++;draw()};
  };
  plan.decisions=choices;
  draw();
}
function browser(){
  modal("browser",tr("Navegador"),`<div class="stack">
    <div class="spread"><div class="statusLine ${connected?"":"inactive"}">${I(connected?"check":"globe")} ${connected?tr("Conector activo en Windows"):tr("Conector inactivo")}</div>
    ${connected?btn("disable",tr("Desactivar"),"","link"):btn("register",tr("Activar conector de Windows"),"","pri")}</div>
    <div class="methodList">
      ${methodRow("browserSetup","globe",tr("Instalar la extensión"),"Chrome · Edge · Brave")}
      ${methodRow("browserModes","settings",tr("Modo del navegador"),tr("Coexistencia por defecto. Se elige en cada perfil."))}
      ${methodRow("import","up",tr("Migrar contraseñas"),tr("Revisar el CSV y resolver duplicados"))}
    </div>
    <p>${tr("Elige una cuenta junto al campo y confirma el sitio en Nácar. Windows Hello estará disponible si lo activaste en esta sesión.")}</p>
    ${btn("access",tr("Acceso y passkeys"),"face","link")}
  </div>`);
}
function browserModes(){
  modal("browserModes",tr("Modo del navegador"),`<div class="stack">
    <p>${tr("En tu navegador, haz clic derecho en el icono de Nácar y elige Opciones. También puedes abrir Preferencias de Nácar desde el desplegable.")}</p>
    <div class="methodList">
    <div class="methodRow">${I("globe")}<span><b>${tr("Coexistencia")}</b><small>${tr("Mantiene el gestor del navegador. Es la opción inicial.")}</small></span></div>
    <div class="methodRow">${I("key")}<span><b>${tr("Nácar como principal")}</b><small>${tr("Con tu permiso, sustituye los avisos de guardado. Las sugerencias del navegador pueden seguir apareciendo.")}</small></span></div>
    ${methodRow("import","up",tr("Migración"),tr("Pausa el autocompletado desde las opciones de la extensión e importa un CSV en Nácar."))}
    </div>${btn("browser",tr("Volver"))}</div>`);
}
function browserSetup() {
  modal(
    "browser",
    tr("Autocompletar en el navegador"),
    connected
      ? `<div class="stack"><div class="statusLine">${I("check")} ${tr("Conector activo en Windows")}</div><div class="browserTabs tabs">${["Chrome", "Edge", "Brave"].map((n, i) => `<button data-a="browserTab" data-i="${i}" aria-pressed="${i === 0}">${n}</button>`).join("")}</div><ol><li>${tr("Abre")} <b id="page">chrome://extensions</b> ${tr("y activa el modo de desarrollador.")}</li><li>${tr("Elige")} <b>${tr("Cargar descomprimida")}</b> ${tr("y selecciona la carpeta")} <b>extension</b>.</li><li>${tr("Recarga el sitio HTTPS. Pulsa Nácar junto al campo, elige una cuenta y confirma el sitio en la app.")}</li></ol>${btn("extFolder", tr("Mostrar carpeta de la extensión"), "folder", "pri")}${btn("disable", tr("Desactivar conector"), "", "link")}</div>`
      : `<div class="stack"><p>${tr("Conecta Chrome, Edge o Brave para completar inicios de sesión con la cuenta que elijas en Nácar.")}</p><div class="notice">${tr("Primero se registrará el conector en tu usuario de Windows. Después tendrás que cargar la extensión en tu navegador.")}</div>${btn("register", tr("Activar conector de Windows"), "", "pri")}</div>`,
  );
}
function confirmAction(op, title, explain, label, red = false) {
  modal(
    "confirm",
    title,
    `<div class="stack"><p>${explain}</p><div class="actions">${btn("close", tr("Cancelar"), "", "")}${btn(op, label, "", red ? "red" : "pri")}</div></div>`,
  );
}
async function act(b) {
  const { a, k, field, index } = b.dataset,
    id = selected;
  if (mode === "menu") clearModal();
  switch (a) {
    case "file":
    case "tools":
    case "view":
      await menu(a);
      break;
    case "rail":
      main.classList.toggle("rail");
      break;
    case "mini":
      await layout();
      break;
    case "min":
      if (preview) setMode(false);
      else await call("min");
      break;
    case "search":
      $("#q").focus();
      break;
    case "username":
      quick(true);
      break;
    case "health":
      section = "health";
      tag = "";
      home();
      break;
    case "tag":
      section = "all";
      tag = b.dataset.t;
      home();
      break;
    case "palette":
      palette();
      break;
    case "quick":
      quick();
      break;
    case "discard":
      dirty = false;
      close();
      break;
    case "close":
      close();
      break;
    case "sort":
      order = sortCol === k ? -order : 1;
      sortCol = k;
      updateList();
      break;
    case "toggleDetail":
      main.classList.toggle("noDetail");
      break;
    case "fold": {
      let t = b.dataset.t;
      if (collapsed.has(t)) collapsed.delete(t);
      else collapsed.add(t);
      home($("#q").value);
      break;
    }
    case "newFolder":
    case "subfolder":
    case "renameFolder":
      editFolder(a);
      break;
    case "removeFolder":
      confirmAction(
        "deleteFolder",
        tr("¿Eliminar carpeta?"),
        tr("Solo se eliminan carpetas vacías."),
        tr("Eliminar"),
        true,
      );
      break;
    case "deleteFolder":
      apply(await call("folderEdit", { old: tag, remove: true }));
      break;
    case "peek": {
      let f = b.previousElementSibling;
      const reveal = f.type === "password";
      maskInputs();
      if (reveal) {
        f.type = "text";
        f.dataset.revealed = "1";
        b.innerHTML = I("hide");
        peekTimer = setTimeout(maskInputs, 20000);
      }
      break;
    }
    case "restore":
      resetGoogle();
      auth(true);
      break;
    case "back":
      resetGoogle();
      auth();
      break;
    case "section":
    case "reset":
      section = k || "all";
      selected = tag = "";
      home();
      break;
    case "select":
      selected = b.dataset.id;
      $(".entry.selected")?.setAttribute("aria-selected", "false");
      b.setAttribute("aria-selected", "true");
      $(".entry.selected")?.classList.remove("selected");
      b.classList.add("selected");
      detail();
      break;
    case "new":
      newItem();
      break;
    case "addLogin":
    case "add":
      editor(k || "login");
      break;
    case "manageBrowser": {
      if(!request?.manage)break;
      const x=await call(a,{token:request.token,id:b.dataset.id||""});
      request=null;
      if(db) {
        editor("login",x);
        dialog.querySelector(x.id?'[name=password]':'[name=user]').focus();
      }
      break;
    }
    case "fromBrowser": {
      let urls = request.site;
      await call("cancel", { token: request.token });
      request = null;
      editor("login", { urls, title: new URL(urls).hostname });
      break;
    }
    case "edit": {
      let x = await call("edit", { id });
      if (db) editor(x.kind, x);
      break;
    }
    case "fill":
      await call("fill", { token: request.token, id: b.dataset.id });
      request = null;
      clearModal();
      toast(tr("Cuenta enviada al navegador"));
      break;
    case "copy":
    case "copyGen":
      await call(
        a === "copy" ? "copy" : "copyGenerated",
        a === "copy"
          ? { id, field, index: +index || 0 }
          : { text: $(".generated").textContent },
      );
      if (dialog.open) {
        b.textContent = tr("Copiada · 25 s");
        setTimeout(
          () => b.isConnected && (b.innerHTML = I("copy") + tr("Copiar")),
          2000,
        );
      } else toast(tr("Copiado · Se borrará en 25 s"));
      break;
    case "reveal": {
      const el = $("#" + field + index);
      if (el.dataset.shown) {
        delete el.dataset.shown;
        el.textContent = "••••••••••••";
        b.innerHTML = I("eye");
        break;
      }
      const v = await call("secret", { id, field, index: +index });
      // A delayed reply (including a native Hello prompt) must not reveal a
      // secret behind another window, dialog or account.
      if (!el.isConnected || dialog.open || !document.hasFocus() ||
          document.visibilityState !== "visible" || current()?.id !== id) return;
      maskDetail();
      el.dataset.shown = "1";
      el.textContent = v;
      b.innerHTML = I("hide");
      clearTimeout(hideTimer);
      hideTimer = setTimeout(maskDetail, 20000);
      break;
    }
    case "open":
      await call(a, { id, index: +index });
      break;
    case "generator":
      generator();
      break;
    case "edTab":
      showTab(+b.dataset.i);
      break;
    case "inline":
      if ($("#inline").childElementCount) {
        $("#inline").innerHTML = "";
      } else generator(true);
      break;
    case "refresh":
      await generate();
      break;
    case "use":
      dirty = true;
      $("[name=password]").value = $(".generated").textContent;
      $("#inline").innerHTML = "";
      break;
    case "useNew":
      editor("login", { password: $(".generated").textContent });
      break;
    case "browserTab": {
      dialog
        .querySelectorAll(".browserTabs button")
        .forEach((el) => el.setAttribute("aria-pressed", String(el === b)));
      $("#page").textContent =
        ["chrome", "edge", "brave"][+b.dataset.i] + "://extensions";
      break;
    }
    case "browser":
      browser();
      break;
    case "google":
      await signGoogle();
      break;
    case "googleCancel":
      resetGoogle();
      if (mode === "account") accountForm();
      refreshGoogle();
      break;
    case "account":
      accountForm();
      break;
    case "appearance":
      return appearance();
    case "access":
      accessPanel();
      break;
    case "helloPanel":
      helloPanel();
      break;
    case "usbPanel":
      usbPanel();
      break;
    case "keysPanel":
      apply(await call("status"));
      if (db && !signRequest) keysPanel();
      break;
    case "helloUnlock":
    case "usbUnlock":
      maskInputs();
      if ($("#unlock [name=pass]")) $("#unlock [name=pass]").value = "";
      apply(await call(a));
      break;
    case "providerSync":
    case "providerOn":
    case "providerOff":
      guarded(a, tr("Proveedor de Windows"), a !== "providerOff"
        ? tr("Windows conservará dominios, nombres e identificadores de cuenta para mostrar sugerencias. Las claves privadas permanecen cifradas en Nácar.")
        : tr("Windows dejará de ofrecer Nácar. Las passkeys se conservarán en la bóveda."), tr("Continuar"));
      break;
    case "providerSettings":
      await call(a);
      break;
    case "removePasskey": {
      const credential = security.passkeys.find(c=>c.id === b.dataset.id);
      if (credential) guarded("deletePasskey",tr("Eliminar passkey"),esc(credential.rp)+" · "+esc(credential.name)+"<br>"+tr("Comprueba que tienes otra forma de iniciar sesión en el sitio antes de eliminar esta passkey."),tr("Eliminar"),`<input type="hidden" name="id" value="${esc(credential.id)}">`);
      break;
    }
    case "approvePasskey": {
      if (!signRequest?.token || mode!=="signRequest") break;
      try {
        apply(await call(a,{token:signRequest.token,id:b.dataset.id || ""}));
        toast(security.syncPending ? tr("Actualiza las cuentas en Windows para que las sugerencias coincidan con esta bóveda.") : tr("Solicitud de passkey completada"));
      } catch(error) {
        apply(await call("status"));
        throw error;
      }
      break;
    }
    case "settings":
      settings();
      break;
    case "register":
    case "disable":
      apply(await call("register", { on: a === "register" }));
      browser();
      break;
    case "folder":
    case "extFolder":
      await call("folder", { extension: a === "extFolder" });
      break;
    case "rotate":
      modal(
        "rotate",
        tr("Cambiar clave maestra"),
        `<form class="stack" id="rotate" autocomplete="off">${security.usb && security.usb !== "off" ? `<div class="notice">${tr("Vuelve a registrar las llaves al cambiar la clave.")}</div>` : ""}${input("old", tr("Clave actual"), "", "", true, true)}${input("pass", tr("Nueva clave"), tr("Mínimo 14 caracteres"), "", true)}${input("repeat", tr("Confirmar clave"), "", "", true)}<p>${tr("Las copias anteriores conservan la clave con la que se crearon.")}</p>${actions(tr("Cambiar clave"))}</form>`,
      );
      break;
    case "backup":
      await call(a);
      close();
      toast(tr("Copia cifrada guardada"));
      break;
    case "import":
      migrationGuide();
      break;
    case "browserSetup":
      browserSetup();
      break;
    case "browserModes":
      browserModes();
      break;
    case "csv": {
      const plan=await call("previewImport");
      if(db && mode==="migration")reviewImport(plan);
      else await call("cancelImport",{token:plan.token});
      break;
    }
    case "applyImport": {
      if(!importReview || mode!=="review")break;
      const s=await call(a,{token:importReview.token,decisions:importReview.decisions});
      importReview=null;
      apply(s);
      const r=s.report;
      if(request||signRequest){toast(tr("Importación terminada"));break}
      modal("report",tr("Resultado de la importación"),`<div class="stack">
        <p>${r.added} ${tr("añadidas ·")} ${r.updated} ${tr("actualizadas ·")} ${r.skipped} ${tr("omitidas")}</p>
        ${r.disabled?'<p>'+r.disabled+' '+tr("sin autocompletar por URL no válida o sin HTTPS.")+'</p>':""}
        <div class="notice">${tr("Comprueba las cuentas y elimina el CSV en texto claro.")}</div>
        ${btn("close",tr("Entendido"),"","pri")}</div>`);
      break;
    }
    case "erase":
      confirmAction(
        "purge",
        tr("¿Eliminar para siempre?"),
        tr(
          "El elemento y su historial desaparecerán de esta bóveda. Esta acción es irreversible.",
        ),
        tr("Eliminar"),
        true,
      );
      break;
    case "forget":
      confirmAction(
        "forgetNow",
        tr("¿Borrar el historial?"),
        tr("Solo se conservará la clave actual."),
        tr("Borrar"),
        true,
      );
      break;
    case "lock":
    case "purge":
    case "forgetNow":
    case "favorite":
    case "trash":
    case "recover":
      apply(
        await call({ purge: "erase", forgetNow: "forget" }[a] || a, { id }),
      );
      if (a === "trash") toast(tr("Movido a la papelera"));
      break;
  }
}
document.addEventListener("click", (e) => {
  let b = e.target.closest("[data-a]");
  if (!b || !e.isTrusted) return;
  b.disabled = true;
  act(b)
    .catch(failure)
    .finally(() => (b.disabled = false));
});
document.addEventListener("submit", async (e) => {
  e.preventDefault();
  let form = e.target,
    op = form.getAttribute("id"),
    x = Object.fromEntries(new FormData(form)),
    b = form.querySelector("button:not([type=button])");
  if (!b || b.disabled || $("#discard")) return;
  try {
    if (["create", "rotate"].includes(op) && x.pass !== x.repeat)
      throw Error(tr("Las claves no coinciden."));
    delete x.repeat;
    if (["enableHello","disableHello","setUsb","deletePasskey","providerOn","providerOff","providerSync"].includes(op) && !x.pass)
      throw Error(tr("Escribe tu clave maestra."));
    if (op === "enableHello") x.confirm = !!x.confirm;
    if (op === "accountChange") x.unlink = !!db.googleEmail;
    if (op === "create") x.google = !!googleEmail;
    if (op === "restore") x.archive = exists;
    b.disabled = true;
    if (op === "save") {
      x.favorite = Boolean(x.favorite);
      if (
        !x.title.trim() ||
        (!x.password && x.kind !== "note") ||
        (x.kind === "note" && !x.notes.trim())
      ) {
        showTab(0);
        const name = !x.title.trim()
          ? "title"
          : x.kind === "note"
            ? "notes"
            : "password";
        form.querySelector("[name=" + name + "]").focus();
        throw Error(
          {
            title: tr("Añade un nombre."),
            password:
              x.kind === "card"
                ? tr("Escribe el número de la tarjeta.")
                : tr(
                    "Escribe una contraseña o pulsa la varita para generarla.",
                  ),
            notes: tr("La nota está vacía."),
          }[name],
        );
      }
    }
    const operation = call(op, op === "save" ? { item: x } : x);
    if (["enableHello","disableHello","setUsb","deletePasskey","providerOn","providerOff","providerSync","create","unlock","restore","rotate","accountChange"].includes(op)) {
      maskInputs();
      for (const field of form.querySelectorAll('input[type="password"]')) field.value = "";
      delete x.pass;
      delete x.old;
    }
    let result = await operation;
    apply(result);
    if (db && !signRequest && ["enableHello","disableHello","setUsb"].includes(op)) accessPanel();
    if (db && !signRequest && ["deletePasskey","providerOn","providerOff","providerSync"].includes(op)) keysPanel();
    if (op === "providerSync") toast(tr("Cuentas actualizadas"));
    if (op === "restore" && security.syncPending) toast(tr("Actualiza las cuentas en Windows para que las sugerencias coincidan con esta bóveda."));
    if (op === "accountChange")
      toast(x.unlink ? tr("Cuenta desvinculada") : tr("Cuenta vinculada"));
    if (op === "save" || op === "rotate") toast(tr("Cambios guardados"));
  } catch (e) {
    if (op === "save" && e.message.includes("TOTP")) showTab(2);
    else if (op === "save" && e.message.includes("HTTPS")) showTab(0);
    failure(e);
  } finally {
    b.disabled = false;
  }
});
for (let ev of ["pointerdown", "keydown", "wheel", "input"])
  document.addEventListener(
    ev,
    (e) => {
      if (db && e.isTrusted && Date.now() - lastTouch > 1000) {
        lastTouch = Date.now();
        call("touch").catch(() => {});
      }
    },
    { capture: true, passive: true },
  );
for (const event of ["contextmenu", "drop", "dragstart", "cut", "copy"])
  document.addEventListener(event, (e) => e.preventDefault());
call("status").then(apply).catch(failure);

function quick(user = false) {
  const x = current();
  if (!x || x.deleted) return;
  const field = user ? "user" : x.kind === "note" ? "notes" : "password";
  if (user && !x.user) return;
  call("copy", { id: x.id, field })
    .then(() => {
      toast(tr("Copiado · Se borrará en 25 s"));
      if (compact && !preview) call("min");
    })
    .catch(failure);
}
function navigate(by) {
  const rows = [...document.querySelectorAll(".entries .entry")];
  if (!rows.length) return;
  let index = rows.findIndex((b) => b.classList.contains("selected"));
  let b = rows[Math.max(0, Math.min(index + by, rows.length - 1))];
  act(b);
  b.scrollIntoView({ block: "nearest" });
  $("#q").focus();
}
let commands = [],
  pointer = 0;
function palette() {
  const x = current();
  commands = [];
  const add = (name, key, ico, action) =>
    commands.push({ name, key, ico, action });
  if (x && !x.deleted) {
    add(
      x.kind === "login"
        ? tr("Copiar contraseña")
        : x.kind === "note"
          ? tr("Copiar nota")
          : tr("Copiar número"),
      "↵",
      "copy",
      () => quick(),
    );
    if (x.user) add(tr("Copiar usuario"), "Ctrl ↵", "copy", () => quick(true));
    if (x.urls)
      add(tr("Abrir sitio"), "Ctrl O", "globe", () =>
        call("open", { id: x.id }),
      );
    add(tr("Editar elemento"), "Ctrl E", "edit", () =>
      act({ dataset: { a: "edit" } }),
    );
    add(
      x.favorite ? tr("Quitar de favoritos") : tr("Marcar favorito"),
      "",
      "star",
      () => act({ dataset: { a: "favorite" } }),
    );
  }
  add(
    compact ? tr("Abrir gestor") : tr("Acceso rápido"),
    "Ctrl Alt K",
    "mini",
    layout,
  );
  add(tr("Nuevo elemento"), "Ctrl N", "plus", newItem);
  add(tr("Generar contraseña"), "Ctrl G", "wand", () => generator());
  add(tr("Configurar navegador"), "", "globe", browser);
  add(tr("Ajustes"), "Ctrl ,", "settings", settings);
  add(tr("Bloquear bóveda"), "Ctrl L", "lock", () => call("lock").then(apply));
  for (let k in sections())
    add(tr("Ir a ") + sections()[k][1], "", "grid", () =>
      act({ dataset: { a: "section", k } }),
    );
  modal(
    "palette",
    tr("Acciones"),
    '<div class="search">' +
      I("search") +
      `<input type="search" autofocus id="command" placeholder="${tr("Buscar acción…")}" autocomplete="off"></div><div id="options"></div>`,
  );
  dialog.dataset.palette = "";
  const render = () => {
    const q = normalize($("#command").value);
    pointer = 0;
    const box = $("#options");
    box.replaceChildren();
    commands.forEach((c, i) => {
      if (!normalize(c.name).includes(q)) return;
      let b = document.createElement("button");
      b.innerHTML =
        I(c.ico) + esc(c.name) + (c.key ? "<kbd>" + c.key + "</kbd>" : "");
      b.onclick = () => {
        clearModal();
        Promise.resolve(c.action()).catch(failure);
      };
      box.append(b);
    });
    box.firstChild?.classList.add("on");
    if (!box.children.length) box.textContent = tr("Sin resultados");
  };
  $("#command").oninput = render;
  render();
}
document.addEventListener("keydown", (e) => {
  if (e.ctrlKey && e.altKey && e.key.toLowerCase() === "k" && preview) {
    e.preventDefault();
    layout();
    return;
  }
  if (!db && !dialog.open && e.ctrlKey && e.key === "," && !e.isComposing) {
    e.preventDefault();
    appearance();
    return;
  }
  if (!db || e.altKey || e.isComposing) return;
  let k = e.key.toLowerCase(),
    ctrl = e.ctrlKey;
  if (ctrl && k === "l") {
    e.preventDefault();
    call("lock").then(apply).catch(failure);
    return;
  }
  if (mode === "palette") {
    const rows = [...document.querySelectorAll("#options button")];
    if (!rows.length) return;
    if (k === "enter") {
      e.preventDefault();
      rows[pointer].click();
    }
    if (["arrowup", "arrowdown"].includes(k)) {
      e.preventDefault();
      rows[pointer].classList.remove("on");
      pointer =
        (pointer + (k === "arrowup" ? -1 : 1) + rows.length) % rows.length;
      rows[pointer].classList.add("on");
      rows[pointer].scrollIntoView({ block: "nearest" });
    }
    return;
  }
  if (dialog.open) {
    if (ctrl && k === "enter") {
      e.preventDefault();
      if (!$("#discard")) dialog.querySelector("form")?.requestSubmit();
    }
    return;
  }
  if (e.target.tagName === "SELECT") return;
  if (["arrowdown", "arrowup"].includes(k)) {
    e.preventDefault();
    navigate(k === "arrowup" ? -1 : 1);
    return;
  }
  if (k === "enter" && e.target.tagName !== "BUTTON") {
    e.preventDefault();
    quick(ctrl);
    return;
  }
  if (k === "escape") {
    e.preventDefault();
    if (compact && !$("#q").value) {
      if (preview) setMode(false);
      else call("min");
      return;
    }
    $("#q").value = "";
    $("#q").focus();
    tag = "";
    updateList();
    return;
  }
  if (!ctrl) {
    if (k.length === 1 && e.target.tagName !== "INPUT") $("#q").focus();
    return;
  }
  const cmd = {
    d: () => main.classList.toggle("noDetail"),
    b: () => main.classList.toggle("rail"),
    k: palette,
    f: () => {
      $("#q").focus();
      $("#q").select();
    },
    n: newItem,
    g: () => generator(),
    ",": settings,
    e: () => {
      if (current() && !current().deleted)
        act({ dataset: { a: "edit" } }).catch(failure);
    },
    o: () => {
      if (current()?.urls) call("open", { id: selected }).catch(failure);
    },
  };
  if (cmd[k]) {
    e.preventDefault();
    cmd[k]();
  }
});

function setMode(on) {
  compact = on;
  main.classList.toggle("compact", on);
  if (db && !dialog.open) {
    section = "all";
    selected = tag = "";
    home();
  } else if (!db) $("[name=pass]")?.focus();
}
function layout() {
  if (preview) {
    setMode(!compact);
    return;
  }
  return call("layout");
}
async function menu(group) {
  if (preview) {
    const items = {
      folders: ["subfolder", "renameFolder", "removeFolder"],
      file: ["new", "import", "backup", "settings", "lock"],
      view: ["search", "palette", "mini", "rail"],
      tools: ["generator", "browser", "health", "folder"],
      item: ["quick", "username", "edit", "favorite", "trash"],
      deleted: ["recover", "erase"],
    };
    const titles = {
      subfolder: tr("Nueva subcarpeta"),
      renameFolder: tr("Renombrar o mover"),
      removeFolder: tr("Eliminar carpeta vacía"),
      new: tr("Nuevo elemento"),
      import: tr("Importar CSV"),
      backup: tr("Guardar copia cifrada"),
      settings: tr("Ajustes"),
      lock: tr("Bloquear"),
      search: tr("Buscar"),
      palette: tr("Acciones"),
      mini: tr("Acceso rápido"),
      rail: tr("Categorías"),
      generator: tr("Generador"),
      browser: tr("Navegador"),
      health: tr("Seguridad"),
      folder: tr("Carpeta de datos"),
      quick: tr("Copiar"),
      username: tr("Copiar usuario"),
      edit: tr("Editar"),
      favorite: tr("Cambiar favorito"),
      trash: tr("Papelera"),
      recover: tr("Restaurar"),
      erase: tr("Eliminar"),
    };
    modal(
      "menu",
      tr("Menú"),
      items[group].map((a) => btn(a, titles[a], "", "full")).join(""),
    );
    return;
  }
  const a = await call("popup", { group });
  if (a && db) await act({ dataset: { a } });
}
document.addEventListener("contextmenu", (e) => {
  let folder = e.target.closest("button.folder");
  if (folder && !dialog.open) {
    act(folder);
    menu("folders").catch(failure);
    return;
  }
  let row = e.target.closest(".entries .entry");
  if (!row || dialog.open) return;
  act(row);
  menu(current().deleted ? "deleted" : "item").catch(failure);
});
document.addEventListener("dblclick", (e) => {
  if (e.target.closest(".entries .entry") && current() && !current().deleted)
    act({ dataset: { a: "edit" } }).catch(failure);
});
document.addEventListener("pointerdown", (e) => {
  if (e.target.closest(".drag") && compact && !preview) call("drag");
  if (e.target.matches(".colGrip")) {
    const g = e.target,
      i = +g.dataset.i,
      w = $("table").getBoundingClientRect().width,
      from = e.clientX,
      old = widths.slice();
    g.setPointerCapture(e.pointerId);
    g.onpointermove = (ev) => {
      const dx = Math.max(
        9 - old[i],
        Math.min(old[i + 1] - 9, ((ev.clientX - from) * 100) / w),
      );
      widths[i] = old[i] + dx;
      widths[i + 1] = old[i + 1] - dx;
      document
        .querySelectorAll("col")
        .forEach((c, j) => (c.style.width = widths[j] + "%"));
    };
    g.onlostpointercapture = () => (g.onpointermove = null);
    return;
  }
  if (!e.target.matches(".grip,.treeGrip")) return;
  const g = e.target;
  g.setPointerCapture(e.pointerId);
  g.onpointermove = (ev) => {
    const r = $(".columns").getBoundingClientRect();
    if (g.classList.contains("treeGrip"))
      main.style.setProperty(
        "--tree",
        Math.min(window.innerWidth - 585, Math.max(155, ev.clientX)) + "px",
      );
    else
      main.style.setProperty(
        "--inspector",
        Math.min(r.height - 125, Math.max(95, r.bottom - ev.clientY)) + "px",
      );
  };
  g.onlostpointercapture = () => (g.onpointermove = null);
});
