"use strict";
// This content script runs in the extension's isolated world before field.js.
function nacarAllowsForm(form, controls, origin, base) {
  // Script-only inputs have no browser form submission. The caller separately
  // checks that their association hasn't changed since desktop approval.
  if (!form) return true;
  try {
    const post = (value) =>
      typeof value === "string" && value.toLowerCase() === "post";
    const sameSite = (url) => {
      // Form named properties can shadow the native action getter.
      if (typeof url !== "string") return false;
      const target = new URL(url, base);
      return (
        target.protocol === "https:" &&
        target.origin === origin &&
        !target.username &&
        !target.password
      );
    };
    if (!post(form.getAttribute("method")) || !sameSite(form.action))
      return false;
    for (const control of controls) {
      if (control.form !== form) continue;
      if (
        control.hasAttribute("formmethod") &&
        !post(control.getAttribute("formmethod"))
      )
        return false;
      if (control.hasAttribute("formaction") && !sameSite(control.formAction))
        return false;
    }
    return true;
  } catch {
    return false;
  }
}
if (typeof module !== "undefined" && module.exports)
  module.exports = nacarAllowsForm;
