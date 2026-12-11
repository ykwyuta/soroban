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
        if ((await fetch("http://127.0.0.1:4173")).ok) break;
      } catch {}
      await new Promise((r) => setTimeout(r, 100));
    }
    browser = await chromium.launch({
      executablePath:
        process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH || undefined,
      headless: true,
      args: ["--no-sandbox"],
    });
    for (const [width, height] of [
      [568, 273],
      [568, 320],
      [720, 390],
      [844, 390],
      [932, 430],
      [1024, 768],
      [1180, 820],
      [1365, 768],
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
      await context.addInitScript(() => {
        window.audioSamples = [];
        document.addEventListener(
          "pointerdown",
          (e) => {
            const g = e.target.closest?.(".bead");
            window.lastPointer = {
              rod: g?.dataset.rod,
              bead: g?.dataset.bead,
              x: e.clientX,
              y: e.clientY,
            };
          },
          true,
        );
        const original = AudioContext.prototype.createBufferSource;
        AudioContext.prototype.createBufferSource = function () {
          const source = original.call(this),
            start = source.start.bind(source);
          source.start = function (...args) {
            let data = source.buffer.getChannelData(0);
            audioSamples.push({
              duration: source.buffer.duration,
              peak: Math.max(...data.map(Math.abs)),
              rms: Math.sqrt(data.reduce((s, v) => s + v * v, 0) / data.length),
            });
            return start(...args);
          };
          return source;
        };
      });
      const page = await context.newPage();
      const errors = [];
      page.on("pageerror", (e) => errors.push(e.message));
      await page.goto("http://127.0.0.1:4173");
      await page.waitForSelector(".soroban");
      const act = async (name) => {
        await page.evaluate(() => {
          window.clicked = false;
          document.addEventListener("click", () => (window.clicked = true), {
            once: true,
          });
        });
        await page.locator(`[data-action="${name}"]`).tap();
        await page.waitForFunction(() => window.clicked);
      };
      const value = () =>
        page
          .locator(".number")
          .textContent()
          .then((t) => Number(t.replace(/\s/g, "")));
      const fits = async () => {
        assert.ok(
          await page.evaluate(
            () =>
              document.documentElement.scrollWidth <= innerWidth &&
              document.documentElement.scrollHeight <= innerHeight,
          ),
          `${width}: document overflow`,
        );
        for (const sel of [
          ".top-bar",
          ".control-bar",
          ".actions",
          ".feedback",
          ".lesson-panel",
          ".lesson-text",
          ".dialog",
        ]) {
          for (const box of await page
            .locator(sel + ":visible")
            .evaluateAll((es) =>
              es.map((e) => ({
                h: e.clientHeight,
                s: e.scrollHeight,
                t: e.getBoundingClientRect().top,
                b: e.getBoundingClientRect().bottom,
              })),
            )) {
            assert.ok(
              box.s <= box.h + 1,
              `${width}: ${sel} requires scrolling: ${JSON.stringify(box)}`,
            );
            assert.ok(
              box.t >= -1 && box.b <= height + 1,
              `${width}: ${sel} off screen`,
            );
          }
        }
      };
      // Phones in landscape share their height with the top and control bars,
      // so beads there are wide but shorter; tablets keep 44px both ways.
      const targets = async (
        minimum = 44,
        minimumHeight = height >= 600 ? 44 : 24,
      ) => {
        for (const box of await page.locator(".bead-hit").evaluateAll((es) =>
          es.map((e) => {
            const r = e.getBoundingClientRect();
            return {
              w: r.width,
              h: r.height,
              x: r.x,
              y: r.y,
              b: r.bottom,
              r: r.right,
            };
          }),
        ))
          assert.ok(
            box.w >= minimum &&
              box.h >= Math.min(minimum, minimumHeight) &&
              box.x >= 0 &&
              box.y >= 0 &&
              box.r <= width &&
              box.b <= height,
            `${width}: bead target ${JSON.stringify(box)}`,
          );
      };
      assert.equal(await page.locator(".bead").count(), 15);
      await fits();
      await targets();
      assert.equal(await page.evaluate(() => audioSamples.length), 0);
      await act("check");
      assert.match(await page.locator(".feedback").innerText(), /おしい/);
      await fits();
      await page.locator('[data-rod="2"][data-bead="0"] .bead-hit').tap();
      assert.equal(await value(), 5);
      await page.waitForFunction(() => audioSamples.length > 0);
      let sound = await page.evaluate(() => audioSamples.at(-1));
      assert.ok(
        sound.peak > 0 &&
          sound.peak < 0.4 &&
          sound.rms > 0 &&
          sound.duration < 0.06,
      );
      await act("check");
      assert.match(await page.locator(".feedback").innerText(), /せいかい/);
      assert.ok(
        await page.evaluate(() => audioSamples.some((s) => s.duration > 0.3)),
      );
      await act("check");
      assert.match(await page.locator(".progress b").textContent(), /1 もん/);
      await act("sound");
      let n = await page.evaluate(() => audioSamples.length);
      await act("clear");
      await page.locator('[data-rod="2"][data-bead="1"] .bead-hit').tap();
      assert.equal(await page.evaluate(() => audioSamples.length), n);
      await page.reload();
      await page.waitForSelector(".soroban");
      assert.equal(
        await page.locator("[data-action=sound]").getAttribute("aria-pressed"),
        "false",
      );
      await act("sound");
      // Every edge and all four corners on a narrow phone and a tablet.
      if ([568, 1024].includes(width))
        for (let rod = 0; rod < 3; rod++)
          for (let bead = 0; bead < 5; bead++)
            for (const edge of [
              "left",
              "right",
              "top",
              "bottom",
              "top-left",
              "bottom-right",
            ]) {
              await act("clear");
              const r = await page
                .locator(`[data-rod="${rod}"][data-bead="${bead}"] .bead-hit`)
                .boundingBox();
              await page.touchscreen.tap(
                edge.includes("left")
                  ? r.x + 1
                  : edge.includes("right")
                    ? r.x + r.width - 1
                    : r.x + r.width / 2,
                edge.includes("top")
                  ? r.y + 1
                  : edge.includes("bottom")
                    ? r.y + r.height - 1
                    : r.y + r.height / 2,
              );
              assert.equal(
                await value(),
                (bead === 0 ? 5 : bead) * [100, 10, 1][rod],
                `${width}: rod=${rod} bead=${bead} edge=${edge} pointer=${JSON.stringify(await page.evaluate(() => window.lastPointer))}`,
              );
            }
      await act("clear");
      await page.locator('[data-rod="2"][data-bead="3"]').focus();
      await page.keyboard.press("Enter");
      assert.equal(await value(), 3);
      await page.keyboard.press("Space");
      assert.equal(await value(), 2);
      await act("clear");
      const cdp = await context.newCDPSession(page);
      let r = await page
        .locator('[data-rod="2"][data-bead="1"] .bead-hit')
        .boundingBox();
      await cdp.send("Input.synthesizeScrollGesture", {
        x: r.x + r.width / 2,
        y: r.y + r.height / 2,
        yDistance: -55,
        speed: 400,
        gestureSourceType: "touch",
        preventFling: true,
      });
      assert.equal(await value(), 1);
      await act("clear");
      assert.equal(await value(), 0);
      // Pointer cancellation and secondary fingers never commit an unrelated gesture.
      const hit = page.locator('[data-rod="2"][data-bead="1"] .bead-hit');
      await hit.dispatchEvent("pointerdown", {
        pointerId: 31,
        isPrimary: true,
        button: 0,
        clientX: 150,
        clientY: 200,
      });
      await hit.dispatchEvent("pointerup", {
        pointerId: 32,
        isPrimary: false,
        clientX: 150,
        clientY: 100,
      });
      assert.equal(await value(), 0);
      await hit.dispatchEvent("pointercancel", { pointerId: 31 });
      await hit.dispatchEvent("pointerup", {
        pointerId: 31,
        isPrimary: true,
        clientX: 150,
        clientY: 100,
      });
      assert.equal(await value(), 0);
      await hit.tap();
      assert.equal(await value(), 1);
      await act("edit");
      await fits();
      await page.locator("#digits").selectOption("7");
      await page.locator("#level").selectOption("2");
      await act("close");
      assert.equal(await page.locator(".number span").count(), 7);
      await fits();
      await targets(1);
      assert.equal(await page.locator(".bead").count(), 35);
      const setProblem = async (a, b, op) => {
        await act("edit");
        await page.locator("#a").fill(String(a));
        await page.locator("#b").fill(String(b));
        await page.locator("#custom-op").selectOption(op);
        await page.locator("#problem-form button[type=submit]").tap();
        await page.locator("#editor").waitFor({ state: "hidden" });
      };
      await setProblem(9999999, 9999999, "1");
      assert.ok(
        await page
          .locator(".equation")
          .evaluate((e) => e.scrollWidth <= e.clientWidth),
        `${width}: long equation overflow`,
      );
      await setProblem(1234560, 7, "0");
      const digits = [1, 2, 3, 4, 5, 6, 7];
      await targets(1);
      for (let rod = 0; rod < 7; rod++) {
        const d = digits[rod];
        if (d >= 5)
          await page
            .locator(`[data-rod="${rod}"][data-bead="0"] .bead-hit`)
            .tap();
        if (d % 5)
          await page
            .locator(`[data-rod="${rod}"][data-bead="${d % 5}"] .bead-hit`)
            .tap();
      }
      assert.equal(await value(), 1234567);
      await act("check");
      assert.match(await page.locator(".feedback").innerText(), /せいかい/);
      await fits();
      // All four large lessons fit on one screen; all selected rods stay visible.
      if ([568, 1024].includes(width))
        for (const [a, b, op, answer] of [
          [9999998, 1, "0", 9999999],
          [1000000, 1, "1", 999999],
          [12345, 678, "2", 8369910],
          [9999999, 1, "3", 9999999],
        ]) {
          await setProblem(a, b, op);
          await act("teach");
          await act("example");
          await act("pause");
          let steps = 0;
          await fits();
          while (!(await page.locator("[data-action=step]").isDisabled())) {
            await act("step");
            assert.ok(++steps < 150);
            await fits();
            await targets(1);
          }
          assert.equal(await value(), answer);
          assert.match(
            await page.locator(".lesson-text").innerText(),
            /できた/,
          );
          await act("practice");
        }
      await act("edit");
      await page.locator("#a").fill("7654321");
      await page.setViewportSize({ width: height, height: width });
      await page.waitForFunction(
        () => matchMedia("(orientation: portrait)").matches,
      );
      assert.equal(await page.locator(".portrait-note").isVisible(), true);
      assert.equal(await page.locator(".app-shell").isVisible(), false);
      if (width === 568) {
        await page.evaluate(() => {
          Element.prototype.requestFullscreen = () =>
            Promise.reject(new Error("not supported"));
          Object.defineProperty(screen.orientation, "lock", {
            value: () => Promise.reject(new Error("not supported")),
            configurable: true,
          });
        });
        await page.locator("[data-action=landscape]").tap();
        await page.waitForFunction(() =>
          document
            .querySelector("#orientation-help")
            .textContent.includes("じどうで"),
        );
      }
      await page.setViewportSize({ width, height });
      await page.waitForFunction(
        () => matchMedia("(orientation: landscape)").matches,
      );
      assert.equal(await page.locator("#a").inputValue(), "7654321");
      await act("close");
      await fits();
      await page.screenshot({
        path: `/tmp/soroban-landscape-${width}.png`,
        fullPage: true,
      });
      await act("edit");
      await page.locator("#a").fill("9999999");
      await page.locator("#b").fill("1");
      await page.locator("#custom-op").selectOption("0");
      await page.locator("#problem-form button[type=submit]").tap();
      assert.match(await page.locator("#edit-error").innerText(), /9999999/);
      await act("close");
      await act("edit");
      await page.locator("#level").selectOption("0");
      await page.locator("#digits").selectOption("3");
      await act("close");
      assert.equal(await page.locator(".bead").count(), 15);
      assert.equal(await value(), 0);
      await fits();
      assert.deepEqual(errors, []);
      await context.close();
      console.log(
        `Passed ${width}×${height}: one screen, touch edges, 7 scaled digits, lessons, sound/mute, rotation.`,
      );
    }
    if (!process.env.SOROBAN_TEST_WIDTH)
      await require("./configuration.cjs")(browser);
  } finally {
    if (browser) await browser.close();
    server.kill();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
