const assert = require("node:assert/strict");
module.exports = async function configuration(browser) {
  for (const [width, height] of [
    [568, 273],
    [844, 390],
    [1024, 768],
  ].filter(
    ([w]) =>
      !process.env.SOROBAN_TEST_WIDTH ||
      Number(process.env.SOROBAN_TEST_WIDTH) === w,
  )) {
    const context = await browser.newContext({
      viewport: { width, height },
      isMobile: true,
      hasTouch: true,
      reducedMotion: "reduce",
    });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.stack || e.message));
    await page.goto("http://127.0.0.1:4173");
    await page.waitForSelector(".bead");
    const act = async (name) => {
      await page.evaluate(() => {
        window.acted = false;
        document.addEventListener("click", () => (window.acted = true), {
          once: true,
        });
      });
      await page.locator(`[data-action="${name}"]`).tap();
      await page.waitForFunction(() => window.acted);
    };
    const value = () =>
      page
        .locator(".number")
        .textContent()
        .then((t) => BigInt(t.replace(/\s/g, "")));
    const fits = async () => {
      assert.ok(
        await page.evaluate(
          () =>
            document.documentElement.scrollWidth <= innerWidth &&
            document.documentElement.scrollHeight <= innerHeight,
        ),
      );
      for (const selector of [
        ".top-bar",
        ".control-bar",
        ".feedback",
        ".lesson-panel",
        ".lesson-text",
        ".dialog",
        ".equation",
      ])
        for (const b of await page
          .locator(selector + ":visible")
          .evaluateAll((es) =>
            es.map((e) => {
              const r = e.getBoundingClientRect();
              return {
                h: e.clientHeight,
                s: e.scrollHeight,
                w: e.clientWidth,
                sw: e.scrollWidth,
                t: r.top,
                b: r.bottom,
              };
            }),
          )) {
          assert.ok(
            b.s <= b.h + 1,
            `${width}: ${selector} vertical overflow ${JSON.stringify(b)}`,
          );
          assert.ok(
            b.sw <= b.w + 1,
            `${width}: ${selector} horizontal overflow ${JSON.stringify(b)}`,
          );
          assert.ok(b.t >= -1 && b.b <= height + 1);
        }
    };
    // Every supported rod count is rendered simultaneously and proportionally fitted.
    for (const digits of [3, 4, 7, 9, 13, 17, 23]) {
      await act("edit");
      await page.locator("#digits").selectOption(String(digits));
      await fits();
      await act("close");
      assert.equal(await page.locator(".bead").count(), digits * 5);
      assert.equal(await page.locator(".number span").count(), digits);
      // The problem always sits above the soroban, in the single centered column.
      const [eq, svg] = await Promise.all([
        page.locator(".top-bar .equation").boundingBox(),
        page.locator(".soroban").boundingBox(),
      ]);
      assert.ok(
        eq.y + eq.height <= svg.y + 1,
        `${width}: equation overlaps soroban`,
      );
      assert.equal(await page.locator(".left-pane").count(), 0);
      for (const r of await page.locator(".bead-hit").evaluateAll((es) =>
        es.map((e) => {
          const b = e.getBoundingClientRect();
          return {
            x: b.x,
            y: b.y,
            r: b.right,
            b: b.bottom,
            w: b.width,
            h: b.height,
          };
        }),
      ))
        assert.ok(
          r.x >= 0 &&
            r.y >= 0 &&
            r.r <= width &&
            r.b <= height &&
            r.w > 0 &&
            r.h > 0,
        );
      await fits();
    }
    // Seven levels; harder ones widen the board, and fewer rods step the level down.
    await act("edit");
    assert.equal(await page.locator("#level option").count(), 7);
    await page.locator("#digits").selectOption("3");
    await page.locator("#level").selectOption("5");
    assert.equal(await page.locator("#digits").inputValue(), "5");
    assert.equal(await page.locator(".number span").count(), 5);
    await page.locator("#digits").selectOption("4");
    assert.equal(await page.locator("#level").inputValue(), "4");
    await page.locator("#digits").selectOption("3");
    assert.equal(await page.locator("#level").inputValue(), "2");
    await page.locator("#digits").selectOption("23");
    await page.locator("#level").selectOption("6");
    await act("close");
    const maximum = "9".repeat(23);
    const setProblem = async (a, b, op) => {
      await act("edit");
      await page.locator("#a").fill(a);
      await page.locator("#b").fill(b);
      await page.locator("#custom-op").selectOption(op);
      await page.locator("#problem-form button[type=submit]").tap();
      await page.locator("#editor").waitFor({ state: "hidden" });
    };
    await setProblem(maximum.slice(0, -1) + "8", "1", "0");
    for (let rod = 0; rod < 23; rod++) {
      await page.locator(`[data-rod="${rod}"][data-bead="0"] .bead-hit`).tap();
      await page.locator(`[data-rod="${rod}"][data-bead="4"] .bead-hit`).tap();
    }
    assert.equal(await value(), BigInt(maximum));
    await page.locator('[data-rod="22"][data-bead="4"] .bead-hit').tap();
    assert.equal(await value(), BigInt(maximum) - 1n);
    await act("check");
    assert.match(
      await page.locator(".feedback").innerText(),
      /おしい/,
      "adjacent 23-digit values must not compare equal",
    );
    await page.locator('[data-rod="22"][data-bead="4"] .bead-hit').tap();
    assert.equal(await value(), BigInt(maximum));
    await act("check");
    assert.match(await page.locator(".feedback").innerText(), /せいかい/);
    await fits();
    // Exact arithmetic above JavaScript Number's safe integer range.
    await setProblem("9007199254740993", "1", "1");
    await fits();
    await act("edit");
    await page.locator("#a").fill("12345678901234567890123");
    await page.setViewportSize({ width: height, height: width });
    await page.setViewportSize({ width, height });
    assert.equal(
      await page.locator("#a").inputValue(),
      "12345678901234567890123",
    );
    await act("close");
    assert.equal(await page.locator(".bead").count(), 115);
    // A narrower selection produces an explicit error instead of dropping high digits.
    await act("edit");
    await page.locator("#digits").selectOption("3");
    await page.locator("#a").fill("1000");
    await page.locator("#b").fill("0");
    await page.locator("#custom-op").selectOption("0");
    await page.locator("#problem-form button[type=submit]").tap();
    assert.equal(await page.locator("#editor").isVisible(), true);
    assert.match(
      await page.locator("#edit-error").innerText(),
      /けたを ふやそう/,
    );
    await act("close");
    await act("edit");
    await page.locator("#digits").selectOption("13");
    await act("close");
    await setProblem("1234567890123", "0", "0");
    await page.locator('[data-rod="12"][data-bead="0"] .bead-hit').tap();
    const saved = await value();
    await act("edit");
    await page.locator("#a").fill("12345678901234");
    await page.locator("#digits").selectOption("17");
    assert.equal(await page.locator("#a").inputValue(), "12345678901234");
    assert.equal(await value(), saved);
    await page.locator("#digits").selectOption("13");
    assert.equal(await value(), saved);
    await act("close");
    // Each course explains a concept, supports going back, and restores the user's board/count.
    for (let course = 0; course < 8; course++) {
      await act("teach");
      await fits();
      assert.equal(await page.locator(".course-card").count(), 8);
      await act("course-" + course);
      assert.equal(await page.locator(".bead").count(), 15);
      await fits();
      assert.equal(await page.locator("[data-action=back]").isDisabled(), true);
      await act("step");
      const first = await value();
      await act("back");
      assert.equal(await value(), 0n);
      await act("step");
      assert.equal(await value(), first);
      let steps = 0;
      while (!(await page.locator("[data-action=step]").isDisabled())) {
        await act("step");
        assert.ok(++steps < 50);
        await fits();
      }
      assert.ok(await page.locator("[data-action=try-course]").isVisible());
      await page.screenshot({
        path: `/tmp/soroban-course-${width}-${course}.png`,
        fullPage: true,
      });
      await act("practice");
      assert.equal(await page.locator(".bead").count(), 65);
      assert.equal(await value(), saved);
    }
    await act("teach");
    await act("course-3");
    while (!(await page.locator("[data-action=step]").isDisabled()))
      await act("step");
    await act("try-course");
    assert.equal(await page.locator(".bead").count(), 15);
    assert.equal(await value(), 0n);
    assert.match(await page.locator(".equation").innerText(), /4/);
    assert.match(await page.locator(".equation").innerText(), /3/);
    await page.locator('[data-rod="2"][data-bead="0"] .bead-hit').tap();
    await page.locator('[data-rod="2"][data-bead="2"] .bead-hit').tap();
    await act("check");
    assert.match(await page.locator(".feedback").innerText(), /せいかい/);
    await fits();
    assert.deepEqual(errors, []);
    await context.close();
    console.log(
      `Configurable digits/tutorial passed ${width}×${height}: 3–23 rods, exact adjacent 23-digit integers, all 8 concepts, back, restore, practice.`,
    );
  }
};
