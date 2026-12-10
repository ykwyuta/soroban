const { chromium } = require("playwright");
const { spawn } = require("node:child_process");
const fs = require("node:fs");
const assert = require("node:assert/strict");
const server = spawn(
  "python3",
  ["-m", "http.server", "4174", "--bind", "127.0.0.1", "--directory", "dist"],
  { stdio: "ignore" },
);
(async () => {
  let browser;
  try {
    for (let i = 0; i < 50; i++) {
      try {
        if ((await fetch("http://127.0.0.1:4174")).ok) break;
      } catch {}
      await new Promise((r) => setTimeout(r, 100));
    }
    browser = await chromium.launch({
      executablePath:
        process.env.PLAYWRIGHT_CHROMIUM_EXECUTABLE_PATH || undefined,
      args: ["--no-sandbox"],
    });
    const page = await browser.newPage({
      viewport: { width: 1024, height: 768 },
      hasTouch: true,
      isMobile: true,
    });
    await page.addInitScript(() => {
      window.sorobanPerf = {
        events: { pointerdown: [], pointerup: [], click: [] },
        buffers: 0,
        queries: 0,
        rects: 0,
      };
      for (const type of ["pointerdown", "pointerup", "click"])
        document.addEventListener(
          type,
          (e) => (e.sorobanStart = performance.now()),
          true,
        );
      const buffer = AudioContext.prototype.createBuffer;
      AudioContext.prototype.createBuffer = function (...args) {
        sorobanPerf.buffers++;
        return buffer.apply(this, args);
      };
      const query = Element.prototype.querySelector;
      Element.prototype.querySelector = function (...args) {
        sorobanPerf.queries++;
        return query.apply(this, args);
      };
      const rect = Element.prototype.getBoundingClientRect;
      Element.prototype.getBoundingClientRect = function (...args) {
        sorobanPerf.rects++;
        return rect.apply(this, args);
      };
    });
    await page.goto("http://127.0.0.1:4174");
    await page.waitForSelector(".bead");
    const cdp = await page.context().newCDPSession(page);
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 6 });
    await page.evaluate(() => {
      for (const type of ["pointerdown", "pointerup", "click"])
        document.addEventListener(type, (e) => {
          if (e.sorobanStart !== undefined)
            sorobanPerf.events[type].push(performance.now() - e.sorobanStart);
        });
    });
    await page.locator('[data-rod="2"][data-bead="0"] .bead-hit').tap();
    const initial = await page.evaluate(() => structuredClone(sorobanPerf));
    const repeated = await page.evaluate(() => {
      for (const a of Object.values(sorobanPerf.events)) a.length = 0;
      sorobanPerf.queries = 0;
      sorobanPerf.rects = 0;
      const before = sorobanPerf.buffers;
      const svg = document.querySelector(".soroban"),
        bead = document.querySelector('[data-rod="2"][data-bead="1"]');
      const options = {
        bubbles: true,
        pointerId: 22,
        isPrimary: true,
        button: 0,
        clientX: 500,
        clientY: 300,
      };
      for (let i = 0; i < 80; i++) {
        bead.dispatchEvent(new PointerEvent("pointerdown", options));
        bead.dispatchEvent(new PointerEvent("pointerup", options));
      }
      const afterBeads = {
        queries: sorobanPerf.queries,
        rects: sorobanPerf.rects,
        buffers: sorobanPerf.buffers - before,
      };
      const retained = {
        bead: document.querySelector('[data-rod="2"][data-bead="1"]') === bead,
      };
      for (let i = 0; i < 30; i++) {
        document.querySelector("[data-action=clear]").click();
        document.querySelector("[data-action=check]").click();
        document.querySelector("[data-action=next]").click();
      }
      retained.svg = document.querySelector(".soroban") === svg;
      const stats = Object.fromEntries(
        Object.entries(sorobanPerf.events).map(([name, values]) => {
          const a = values.slice().sort((x, y) => x - y);
          return [
            name,
            {
              samples: a.length,
              medianMs: +a[Math.floor(a.length / 2)].toFixed(3),
              p95Ms: +a[Math.floor(a.length * 0.95)].toFixed(3),
            },
          ];
        }),
      );
      return { stats, afterBeads, retained, totalBuffers: sorobanPerf.buffers };
    });
    assert.equal(
      repeated.afterBeads.buffers,
      0,
      "repeated beads must reuse audio buffers",
    );
    assert.equal(
      repeated.afterBeads.queries,
      0,
      "bead updates must use cached DOM nodes",
    );
    assert.equal(
      repeated.retained.bead,
      true,
      "beads must stay alive during input",
    );
    assert.equal(
      repeated.retained.svg,
      true,
      "ordinary buttons must retain the SVG",
    );
    assert.equal(
      repeated.totalBuffers,
      2,
      "one pair of sound buffers per context",
    );
    const result = { cpuThrottle: 6, firstGesture: initial.events, repeated };
    console.log(JSON.stringify(result, null, 2));
    if (process.env.SOROBAN_PERF_OUTPUT)
      fs.writeFileSync(
        process.env.SOROBAN_PERF_OUTPUT,
        JSON.stringify(result, null, 2),
      );
  } finally {
    if (browser) await browser.close();
    server.kill();
  }
})().catch((e) => {
  console.error(e);
  process.exitCode = 1;
});
