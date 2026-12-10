const { chromium } = require("playwright");
const { spawn } = require("node:child_process");
const assert = require("node:assert/strict");
const server = spawn(
  "python3",
  ["-m", "http.server", "4173", "--bind", "127.0.0.1", "--directory", "dist"],
  { stdio: "ignore" },
);
(async () => {
  let browser;
  try {
    for (let i = 0; i < 50; i++) {
      try {
        if ((await fetch("http://127.0.0.1:4173/")).ok) break;
      } catch {}
      await new Promise((r) => setTimeout(r, 100));
    }
    browser = await chromium.launch({
      headless: true,
      executablePath:
        process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH || undefined,
      args: ["--no-sandbox"],
    });
    const page = await browser.newPage({
      viewport: { width: 1365, height: 1100 },
    });
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto("http://127.0.0.1:4173/");
    await page.waitForSelector(".soroban");
    const act = (name) => page.locator(`[data-action="${name}"]`).click();
    const value = () =>
      page
        .locator(".number")
        .innerText()
        .then((t) => Number(t.replace(/\s/g, "")));
    await act("check");
    assert.match(await page.locator(".feedback").innerText(), /おしい/);
    await page.locator('[data-rod="2"][data-bead="0"]').click();
    assert.equal(await value(), 5);
    await act("check");
    assert.match(await page.locator(".feedback").innerText(), /せいかい/);
    await act("check");
    assert.match(await page.locator(".progress b").innerText(), /1 もん/);
    await act("clear");
    await page.locator('[data-rod="2"][data-bead="0"]').click();
    await act("check");
    assert.match(await page.locator(".progress b").innerText(), /1 もん/);
    await act("clear");
    // SVG beads keep keyboard focus after re-rendering.
    await page.locator('[data-rod="2"][data-bead="3"]').focus();
    await page.keyboard.press("Enter");
    assert.equal(await value(), 3);
    await page.keyboard.press("Space");
    assert.equal(await value(), 2);
    // Downward swipe removes a group of lower beads.
    let box = await page.locator('[data-rod="2"][data-bead="1"]').boundingBox();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2);
    await page.mouse.down();
    await page.mouse.move(box.x + box.width / 2, box.y + box.height / 2 + 35);
    await page.mouse.up();
    assert.equal(await value(), 0);
    await act("edit");
    await page.locator("#a").fill("7");
    await page.locator("#custom-op").selectOption("3");
    await page.locator("#b").fill("0");
    await page.locator("#problem-form button[type=submit]").click();
    assert.match(await page.locator("#edit-error").innerText(), /0〜999/);
    await page.locator("#b").fill("2");
    await page.locator("#problem-form button[type=submit]").click();
    assert.match(await page.locator("#edit-error").innerText(), /0〜999/);
    await page.locator("#a").fill("12");
    await page.locator("#b").fill("3");
    await page.locator("#problem-form button[type=submit]").click();
    await act("teach");
    assert.equal(await page.locator("[data-action=check]").isDisabled(), true);
    await act("pause");
    let steps = 0;
    while (!(await page.locator("[data-action=step]").isDisabled())) {
      await act("step");
      if (++steps > 100) throw Error("lesson did not finish");
    }
    assert.equal(await value(), 4);
    assert.match(await page.locator(".lesson-text").innerText(), /できた/);
    await act("practice");
    assert.equal(await value(), 0);
    await act("edit");
    await page.locator("#a").fill("8");
    await page.locator("#custom-op").selectOption("0");
    await page.locator("#b").fill("7");
    await page.locator("#problem-form button[type=submit]").click();
    await act("teach");
    await act("pause");
    await act("step");
    await act("step");
    assert.equal(await page.locator(".finger image").count(), 1);
    await page.screenshot({ path: "/tmp/soroban-desktop.png", fullPage: true });
    while (!(await page.locator("[data-action=step]").isDisabled()))
      await act("step");
    assert.equal(await value(), 15);
    await act("practice");
    for (const op of ["0", "1", "2", "3"]) {
      await act("op-" + op);
      await act("next");
      assert.equal(await value(), 0);
    }
    await page.setViewportSize({ width: 390, height: 844 });
    await page.screenshot({ path: "/tmp/soroban-mobile.png", fullPage: true });
    assert.equal(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      true,
    );
    await page.setViewportSize({ width: 320, height: 720 });
    assert.equal(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      true,
    );
    assert.deepEqual(errors, []);
    await require("./touch.cjs")(browser);
    console.log(
      "Browser checks passed: grading, counter, tap, swipe, keyboard, validation, lessons, finger, generation, 320/390px layouts.",
    );
  } finally {
    if (browser) await browser.close();
    server.kill();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
