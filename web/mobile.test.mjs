// Run against the site assembled by the Pages job. The visible panel changes
// only when Bevy has sampled the action and reported its new state.
import assert from "node:assert/strict";
import { chromium } from "playwright-core";

const browser = await chromium.launch({
  executablePath: process.env.CHROME_BIN,
  args: ["--enable-unsafe-swiftshader", "--use-angle=swiftshader"]
});
try {
  const page = await browser.newPage({
    viewport: { width: 780, height: 360 },
    deviceScaleFactor: 3, isMobile: true, hasTouch: true
  });
  const errors = [];
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", msg => { if (msg.type() === "error") console.error(msg.text()); });
  page.setDefaultTimeout(60000);
  await page.route("**/game_bg.wasm", route => route.fulfill({ status: 503 }));
  await page.goto("http://127.0.0.1:8317/");
  await page.getByText(/Impossible de démarrer/).waitFor();
  await page.unroute("**/game_bg.wasm");
  await page.getByRole("button", { name: "Réessayer" }).tap();
  await page.locator("#status").waitFor({ state: "hidden" });
  await page.tap("#home [data-key=options]");
  await page.tap("#options [data-key=back]");
  await page.tap("#home [data-key=restart]");
  await page.tap("#confirm [data-key=back]");
  await page.tap("#home [data-key=start]");
  await page.tap("[data-key=aim]");
  assert.equal(await page.getAttribute("[data-key=aim]", "aria-pressed"), "true");
  assert.equal(await page.evaluate(() => document.pointerLockElement === null), true);
  await page.tap("[data-key=pause]");
  await page.getByText("Reprendre", { exact: true }).tap();
  await page.locator("#play").waitFor();
  assert.equal(await page.getAttribute("[data-key=aim]", "aria-pressed"), "false");
  assert.deepEqual(errors, []);
} finally {
  await browser.close();
}
