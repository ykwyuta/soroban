const assert = require("node:assert/strict");
module.exports = async function touchChecks(browser) {
  for (const [width, height] of [
    [320, 720],
    [390, 844],
    [430, 932],
    [768, 1024],
    [1024, 768],
    [820, 1180],
    [1180, 820],
  ]) {
    const context = await browser.newContext({
      viewport: { width, height },
      isMobile: true,
      hasTouch: true,
      deviceScaleFactor: 2,
      reducedMotion: "reduce",
    });
    const page = await context.newPage();
    const errors = [];
    page.on("pageerror", (e) => errors.push(e.message));
    await page.goto("http://127.0.0.1:4173");
    await page.waitForSelector(".bead-hit");
    const act = async (name) => {
      await page.evaluate(() => {
        window.actionClicked = false;
        document.addEventListener(
          "click",
          () => {
            window.actionClicked = true;
          },
          { once: true },
        );
      });
      await page.locator(`[data-action="${name}"]`).tap();
      await page.waitForFunction(() => window.actionClicked);
    };
    const value = () =>
      page
        .locator(".number")
        .innerText()
        .then((t) => Number(t.replace(/\s/g, "")));
    assert.equal(
      await page.locator("main").getAttribute("data-compact"),
      "true",
    );
    assert.equal(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      true,
      `${width}: horizontal overflow`,
    );
    for (const target of [
      ".bead-hit",
      ".op",
      ".reset",
      ".edit-button",
      ".teach-button",
      ".check-button",
      ".next-button",
      "#level",
    ]) {
      const boxes = await page.locator(target + ":visible").evaluateAll((els) =>
        els.map((e) => {
          let b = e.getBoundingClientRect();
          return { w: b.width, h: b.height };
        }),
      );
      for (const box of boxes)
        assert.ok(
          box.w >= 44 && box.h >= 44,
          `${width}: small ${target} ${JSON.stringify(box)}`,
        );
    }
    // Lower bead hit areas must not overlap: edge taps used to hit the next bead.
    for (let r = 0; r < 3; r++) {
      const boxes = await page
        .locator(`[data-rod="${r}"] .bead-hit`)
        .evaluateAll((els) =>
          els.map((e) => {
            let b = e.getBoundingClientRect();
            return { t: b.top, b: b.bottom };
          }),
        );
      for (let i = 2; i < 5; i++)
        assert.ok(
          boxes[i - 1].b <= boxes[i].t + 0.1,
          `${width}: overlapping beads`,
        );
    }
    // Native touch hit-testing at every bead edge on the narrowest phone and a tablet.
    for (let rod = 0; rod < 3; rod++)
      for (let bead = 0; bead < 5; bead++) {
        const edges = [320, 768].includes(width)
          ? ["left", "right", "top", "bottom"]
          : ["left"];
        if (
          [320, 768].includes(width) &&
          ((rod === 0 && bead === 0) || (rod === 2 && bead === 4))
        )
          edges.push("top-left", "top-right", "bottom-left", "bottom-right");
        for (const edge of edges) {
          await act("clear");
          const hit = page.locator(
            `[data-rod="${rod}"][data-bead="${bead}"] .bead-hit`,
          );
          await hit.scrollIntoViewIfNeeded();
          const b = await hit.boundingBox();
          const x = edge.includes("left")
            ? b.x + 1
            : edge.includes("right")
              ? b.x + b.width - 1
              : b.x + b.width / 2;
          const y = edge.includes("top")
            ? b.y + 1
            : edge.includes("bottom")
              ? b.y + b.height - 1
              : b.y + b.height / 2;
          await page.touchscreen.tap(x, y);
          assert.equal(
            await value(),
            (bead === 0 ? 5 : bead) * [100, 10, 1][rod],
            `${width}: rod ${rod} bead ${bead} ${edge} edge`,
          );
        }
      }
    // Touch capture keeps an upward swipe active when the finger leaves the bead.
    await act("clear");
    const target = page.locator('[data-rod="2"][data-bead="1"] .bead-hit');
    await target.scrollIntoViewIfNeeded();
    let b = await target.boundingBox();
    const cdp = await context.newCDPSession(page);
    // Flush renderer frames between low-level native inputs. Sending an entire
    // swipe within one frame suppresses the following click even on a blank page.
    const touch = async (options) => {
      await cdp.send("Input.dispatchTouchEvent", options);
      await page.evaluate(
        () =>
          new Promise((resolve) =>
            requestAnimationFrame(() => requestAnimationFrame(resolve)),
          ),
      );
    };
    const point = { x: b.x + b.width / 2, y: b.y + b.height / 2, id: 1 };
    await page.evaluate(() => {
      window.nativeCaptures = 0;
      document.addEventListener("gotpointercapture", (e) => {
        if (e.target.matches(".soroban")) window.nativeCaptures++;
      });
    });
    await cdp.send("Input.synthesizeScrollGesture", {
      x: point.x,
      y: point.y,
      yDistance: -85,
      speed: 400,
      gestureSourceType: "touch",
      preventFling: true,
    });
    assert.ok(
      await page.evaluate(() => window.nativeCaptures > 0),
      `${width}: pointer capture missing`,
    );
    assert.equal(await value(), 1, `${width}: native swipe`);
    // Cancelled touch does not move beads; the next tap still works.
    await act("clear");
    assert.equal(await value(), 0, "clear before cancellation");
    await target.scrollIntoViewIfNeeded();
    b = await target.boundingBox();
    point.x = b.x + b.width / 2;
    point.y = b.y + b.height / 2;
    await touch({
      type: "touchStart",
      touchPoints: [point],
    });
    await touch({
      type: "touchCancel",
      touchPoints: [],
    });
    assert.equal(await value(), 0);
    await target.tap();
    assert.equal(await value(), 1);
    // Moving beyond the wooden frame still completes the original bead move.
    await act("clear");
    const upper = page.locator('[data-rod="1"][data-bead="0"] .bead-hit');
    await page.locator(".soroban").scrollIntoViewIfNeeded();
    const u = await upper.boundingBox();
    const frame = await page.locator(".soroban").boundingBox();
    const start = { x: u.x + u.width / 2, y: u.y + u.height / 2, id: 1 };
    await cdp.send("Input.synthesizeScrollGesture", {
      x: start.x,
      y: start.y,
      xDistance: frame.x + frame.width + 2 - start.x,
      yDistance: frame.x + frame.width + 2 - start.x + 80,
      speed: 600,
      gestureSourceType: "touch",
      preventFling: true,
    });
    assert.equal(await value(), 50, `${width}: drag past frame`);
    // Another pointer cannot finish the primary gesture or clear its capture.
    await act("clear");
    await target.dispatchEvent("pointerdown", {
      pointerId: 31,
      isPrimary: true,
      button: 0,
      clientX: 150,
      clientY: 300,
    });
    await target.dispatchEvent("pointerdown", {
      pointerId: 32,
      isPrimary: false,
      button: 0,
      clientX: 160,
      clientY: 310,
    });
    await target.dispatchEvent("pointercancel", {
      pointerId: 32,
      isPrimary: false,
    });
    await target.dispatchEvent("pointerup", {
      pointerId: 32,
      isPrimary: false,
      clientX: 160,
      clientY: 310,
    });
    assert.equal(await value(), 0);
    await target.dispatchEvent("pointerup", {
      pointerId: 31,
      isPrimary: true,
      clientX: 150,
      clientY: 300,
    });
    assert.equal(await value(), 1);
    await act("teach");
    await act("pause");
    assert.ok(
      await page
        .locator(".lesson-panel")
        .evaluate((e) => e.getBoundingClientRect().top < 80),
      `${width}: lesson did not scroll into view`,
    );
    for (const selector of [
      "[data-action=pause]",
      "[data-action=step]",
      "[data-action=practice]",
      ".speed label",
    ]) {
      const b = await page.locator(selector).boundingBox();
      assert.ok(b.height >= 44, `${width}: small lesson control`);
    }
    await act("step");
    await act("step");
    assert.equal(await page.locator(".finger image").count(), 1);
    assert.equal(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      true,
      `${width}: tutorial overflow`,
    );
    await page.screenshot({
      path: `/tmp/soroban-touch-${width}.png`,
      fullPage: true,
    });
    await act("practice");
    // Large manual expressions and a short landscape viewport must remain usable.
    await act("edit");
    await page.locator("#a").fill("999");
    await page.locator("#b").fill("0");
    await page.locator("#problem-form button[type=submit]").tap();
    await page.locator("#editor").waitFor({ state: "hidden" });
    assert.equal(
      await page.evaluate(
        () => document.documentElement.scrollWidth <= innerWidth,
      ),
      true,
    );
    await act("edit");
    await page.locator("#a").fill("123");
    await page.setViewportSize({ width: height, height: width });
    assert.equal(
      await page.locator("#editor").isVisible(),
      true,
      `${width}: dialog must survive rotation`,
    );
    assert.equal(await page.locator("#a").inputValue(), "123");
    await act("close");
    assert.equal(await page.locator("#editor").isVisible(), false);
    await act("clear");
    await target.dispatchEvent("pointerdown", {
      pointerId: 41,
      isPrimary: true,
      button: 0,
      clientX: 150,
      clientY: 300,
    });
    await page.setViewportSize({ width, height });
    await page.waitForFunction(
      () => !document.querySelector(".soroban").hasAttribute("data-dragging"),
    );
    await target.dispatchEvent("pointerup", {
      pointerId: 41,
      isPrimary: true,
      clientX: 150,
      clientY: 100,
    });
    assert.equal(
      await value(),
      0,
      `${width}: rotate during gesture must cancel`,
    );
    assert.deepEqual(errors, []);
    await context.close();
    console.log(
      `Touch checks passed: ${width}×${height}, edges, 44px targets, capture, cancel, multiple pointers, lesson, rotation.`,
    );
  }
};
