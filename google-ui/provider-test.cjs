// Optional smoke test. Use a disposable browser with no authenticated account.
const { chromium } = require("playwright");
(async () => {
  const options = { headless: true };
  if (process.env.NACAR_TEST_CHROME)
    options.executablePath = process.env.NACAR_TEST_CHROME;
  const browser = await chromium.launch(options);
  try {
    const page = await browser.newPage();
    page.setDefaultTimeout(20000);
    page.on("pageerror", (e) => console.log("Page error", e.name));
    page.on("console", (m) => {
      if (m.text().includes("Content Security Policy"))
        console.log("CSP warning", m.text().slice(-125));
    });
    await page.goto(process.env.NACAR_LOCAL_PAGE, {
      waitUntil: "domcontentloaded",
    });
    const pop = page.waitForEvent("popup");
    await page.getByRole("button", { name: "Continuar con Google" }).click();
    const auth = await pop;
    await auth.waitForURL((u) => u.hostname === "accounts.google.com", {
      timeout: 30000,
      waitUntil: "domcontentloaded",
    });
    const u = new URL(auth.url());
    console.log(
      "Origin:",
      u.origin,
      "Path:",
      u.pathname,
      "Title:",
      (await auth.title()).slice(0, 55),
    );
    const body = await auth.locator("body").innerText({ timeout: 8000 });
    if (
      /blocked|denegado|error 40|invalid_client|access_denied|no se puede acceder|bloqueado/i.test(
        body,
      )
    )
      throw Error("OAuth configuration error");
    if (
      !(await auth.locator("input[type=email]").count()) &&
      !/account|cuenta|iniciar sesión|sign in/i.test(body)
    )
      throw Error("No sign-in");
    console.log("Google login reached. No credentials entered.");
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e.name, e.message.split("\n")[0].replace(/https?:.*/, "[URL]"));
  process.exit(1);
});
