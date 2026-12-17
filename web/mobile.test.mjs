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
  const requests = [];
  page.on("request", request => requests.push(request.url()));
  page.on("pageerror", error => errors.push(error.message));
  page.on("console", msg => { if (msg.type() === "error") console.error(msg.text()); });
  page.setDefaultTimeout(60000);
  const root = "http://127.0.0.1:8317/";
  // If the new release is also missing, stop after one automatic retry.
  await page.route("**/game_bg.wasm", route => route.fulfill({ status: 404 }));
  await page.goto(root);
  await page.getByText(/Impossible de démarrer/).waitFor();
  assert.equal(requests.filter(url => url.endsWith("/game_bg.wasm")).length, 2);
  await page.unroute("**/game_bg.wasm");
  await page.route("**/game_bg.wasm", route => route.fulfill({ status: 503 }));
  await page.goto(root);
  await page.getByText(/Impossible de démarrer/).waitFor();
  assert.equal(page.url(), root);
  await page.unroute("**/game_bg.wasm");

  // Simulate cached HTML after Pages has replaced the previous release.
  const release = await page.getAttribute("base", "href");
  assert.match(release, /^\.\/build-\d+-\d+\/$/);
  const base = new URL(release, root).href;
  await page.route(root, async route => {
    const response = await route.fetch();
    const body = (await response.text()).replace(release, "./obsolete/");
    await route.fulfill({ response, body });
  }, { times: 1 });
  requests.length = 0;
  await page.getByRole("button", { name: "Réessayer" }).tap();
  await page.locator("#home").waitFor();
  assert.equal(await page.isHidden("#status"), true);
  assert.equal(page.url(), root);
  assert.ok(requests.includes(root + "obsolete/game.js"));
  assert.equal(requests.filter(url => url.startsWith(root + "?ecluses_retry=")).length, 1);
  for (const file of ["game.css", "game.js", "touch.js", "game_bg.wasm"]) {
    assert.ok(requests.includes(base + file), file);
    assert.ok(!requests.includes(root + file), file);
  }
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
