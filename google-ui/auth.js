import { initializeApp } from "firebase/app";
import {
  initializeAuth,
  browserPopupRedirectResolver,
  inMemoryPersistence,
  GoogleAuthProvider,
  signInWithPopup,
  signOut,
} from "firebase/auth";

const language = document.documentElement.lang;
const tr = (es, en) => (language === "en" ? en : es);
const scheme = matchMedia("(prefers-color-scheme: dark)");
scheme.addEventListener("change", () => {
  if (document.documentElement.dataset.mode === "system")
    document.documentElement.dataset.theme = scheme.matches ? "dark" : "light";
});
const state = location.hash.slice(1);
history.replaceState(null, "", "/");
const button = document.querySelector("button");
const status = document.querySelector("p");
const title = document.querySelector("h1");

function finish(message, description) {
  title.textContent = message;
  status.textContent = description;
  button.hidden = true;
}

async function begin() {
  if (!/^[a-f0-9]{64}$/.test(state)) throw new Error("state");
  const config = await (await fetch("/config", { cache: "no-store" })).json();
  const app = initializeApp(config);
  const auth = initializeAuth(app, {
    persistence: inMemoryPersistence,
    popupRedirectResolver: browserPopupRedirectResolver,
  });
  auth.languageCode = language;
  const provider = new GoogleAuthProvider();
  provider.setCustomParameters({ prompt: "select_account", hl: language });
  button.disabled = false;
  button.addEventListener("click", async () => {
    button.disabled = true;
    status.textContent = tr(
      "Completa el acceso en la ventana de Google.",
      "Complete sign-in in the Google window.",
    );
    try {
      const result = await signInWithPopup(auth, provider);
      const idToken = await result.user.getIdToken();
      const reply = await fetch("/complete", {
        method: "POST",
        credentials: "omit",
        cache: "no-store",
        redirect: "error",
        headers: { "Content-Type": "application/json", "X-Nacar-State": state },
        body: JSON.stringify({ idToken }),
      });
      if (!reply.ok) throw new Error("verify");
      finish(
        tr("Identidad confirmada", "Identity confirmed"),
        tr(
          "Vuelve a Nácar para continuar. Puedes cerrar esta pestaña.",
          "Return to Nácar to continue. You can close this tab.",
        ),
      );
    } catch (e) {
      const messages = {
        "auth/popup-blocked": tr(
          "Permite las ventanas emergentes para esta página y vuelve a intentarlo.",
          "Allow pop-ups for this page and try again.",
        ),
        "auth/popup-closed-by-user": tr(
          "Se cerró la ventana de Google. Vuelve a intentarlo.",
          "The Google window was closed. Try again.",
        ),
        "auth/unauthorized-domain": tr(
          "Firebase no ha autorizado esta dirección local.",
          "Firebase hasn’t authorized this local address.",
        ),
        "auth/operation-not-allowed": tr(
          "El acceso con Google está desactivado en Firebase.",
          "Google sign-in is disabled in Firebase.",
        ),
        "auth/network-request-failed": tr(
          "Comprueba la conexión e inténtalo otra vez.",
          "Check your connection and try again.",
        ),
      };
      if (e.code && messages[e.code]) {
        status.textContent = messages[e.code];
        button.disabled = false;
      } else {
        finish(
          tr("No se pudo completar el acceso", "Sign-in failed"),
          tr(
            "Cierra esta pestaña y vuelve a intentarlo desde la aplicación.",
            "Close this tab and try again from the app.",
          ),
        );
      }
    } finally {
      await signOut(auth).catch(() => {});
    }
  });
}
begin().catch(() =>
  finish(
    tr("Solicitud caducada", "Request expired"),
    tr(
      "Inicia una nueva solicitud desde Nácar.",
      "Start a new request from Nácar.",
    ),
  ),
);
