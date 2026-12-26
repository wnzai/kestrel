// Run after npm run build. Both dashboards receive the same local fixture.
import assert from "node:assert/strict";
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { extname, join, resolve } from "node:path";
import { chromium } from "playwright";
import { runningMock } from "./mock-status.js";
import { IN_PAGE_AUDIT } from "./page-audit.mjs";

const output = process.env.SCREENSHOTS || "/tmp/magpie-m2-screenshots";
mkdirSync(output, { recursive: true });
const chrome = [
  process.env.CHROME, "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome", "/usr/bin/chromium", "/usr/bin/chromium-browser",
].find(path => path && existsSync(path));
const html = readFileSync("../src/dashboard_html.rs", "utf8").split('r##"')[1].split('"##;')[0];
const mock = structuredClone(runningMock);
const status = mock.status;
status.providers[1].auth = "oauth";
status.providers[1].oauth = { provider: "codex", configured: true, status: "valid" };
status.alerts[0].message = "anthropic-primary / requests window reached critical threshold near daily budget cap";
const attack = '<img src=x onerror="window.injected=true">';
status.cooldowns = [{ key: attack, until_unix_ms: Date.now() + 120000 }];
status.recent_requests.push({
  ...status.recent_requests[1], seq: 6, status: 429, reason: "rate_limited",
  request_model: "openai/gpt-5.5", priced: false, cost_usd: 0, flags: [],
});
status.usage_ledger.by_model[attack] = { input_tokens: 7671, output_tokens: 0, unpriced_requests: 1 };
status.usage_ledger.totals.unpriced_requests = 1;
const quota = {
  ...status.usage_ledger, totals: { ...status.usage_windows.today, unpriced_requests: 1 },
  alerts: status.alerts, rate_limits: status.rate_limits, burn_rate: status.burn_rate,
};
const mime = { ".html": "text/html", ".css": "text/css", ".js": "text/javascript", ".png": "image/png", ".svg": "image/svg+xml" };
const server = createServer((req, res) => {
  const path = new URL(req.url, "http://localhost").pathname;
  if (path === "/favicon.ico") return res.writeHead(204).end();
  if (path === "/dashboard") return res.writeHead(200, { "Content-Type": "text/html" }).end(html);
  if (path === "/api/events") {
    res.writeHead(200, { "Content-Type": "text/event-stream" });
    for (const row of status.recent_requests) res.write(`event: request\ndata: ${JSON.stringify(row)}\n\n`);
    return;
  }
  if (path === "/api/status" || path === "/api/quota") {
    return res.writeHead(200, { "Content-Type": "application/json" }).end(JSON.stringify(path === "/api/status" ? status : quota));
  }
  const file = resolve("ui/dist", path === "/" ? "index.html" : "." + path);
  if (!file.startsWith(resolve("ui/dist") + "/") || !existsSync(file)) return res.writeHead(404).end();
  res.writeHead(200, { "Content-Type": mime[extname(file)] || "application/octet-stream" }).end(readFileSync(file));
});

function layout() {
  const text = [];
  const walker = document.createTreeWalker(document.body, NodeFilter.SHOW_TEXT);
  while (walker.nextNode()) {
    const node = walker.currentNode;
    if (!node.textContent.trim() || node.parentElement.closest("option,svg")) continue;
    const range = document.createRange();
    range.selectNodeContents(node);
    for (const rect of range.getClientRects()) {
      const parent = node.parentElement;
      const clip = parent.getBoundingClientRect();
      const right = getComputedStyle(parent).overflowX === "hidden" ? Math.min(rect.right, clip.right) : rect.right;
      if (right > rect.left && rect.height) text.push({
        node,
        rect: { left: rect.left, right, top: rect.top, bottom: rect.bottom },
        label: node.textContent.trim().slice(0, 30),
      });
    }
  }
  const overlaps = [];
  for (const [i, a] of text.entries()) {
    for (const b of text.slice(i + 1)) {
      if (a.node === b.node) continue;
      const x = Math.min(a.rect.right, b.rect.right) - Math.max(a.rect.left, b.rect.left);
      const y = Math.min(a.rect.bottom, b.rect.bottom) - Math.max(a.rect.top, b.rect.top);
      if (x > 2 && y > 3) overlaps.push([a.label, b.label]);
    }
  }
  const bars = [...document.querySelectorAll(".bar-row,.usage-row")];
  return {
    overlaps,
    narrow: bars.filter(el => el.querySelector(".meter").offsetWidth < 45).length,
    clipped: [...document.querySelectorAll(".scroll")].some(el => el.scrollWidth > el.clientWidth),
    injected: Boolean(window.injected || document.querySelector("img[src=x]")),
  };
}

const browser = await chromium.launch({ executablePath: chrome, args: ["--no-sandbox"] });
await new Promise(resolve => server.listen(0, "127.0.0.1", resolve));
const origin = `http://127.0.0.1:${server.address().port}`;
const failures = [];
let min = 21;
try {
  for (const name of ["builtin", "app"]) {
    const builtin = name === "builtin";
    for (const [width, height] of [[1440,900], [1024,768], [390,844], [320,568]]) {
      for (const colorScheme of ["light", "dark"]) {
        for (const locale of ["en", "zh-CN"]) {
          const id = `${name}-${colorScheme}-${locale}-${width}`;
          const page = await browser.newPage({ viewport: { width, height }, locale, colorScheme });
          const errors = [];
          page.on("pageerror", e => errors.push(e.message));
          page.on("console", msg => { if (msg.type() === "error") errors.push(msg.text()); });
          page.on("response", res => { if (res.status() >= 400) errors.push(res.url()); });
          try {
            await page.clock.install();
            await page.addInitScript(data => { window.__MAGPIE_RUST_MOCK__ = data; }, mock);
            await page.goto(origin + (builtin ? "/dashboard" : "/?static"));
            const row = page.locator("tbody tr").first();
            await row.locator("td").nth(3).waitFor({ timeout: 5000 });
            const badge = page.locator(".cooldown");
            await badge.waitFor({ timeout: 5000 });
            await page.evaluate(() => document.fonts.ready);
            const result = await page.evaluate(IN_PAGE_AUDIT, true);
            const geometry = await page.evaluate(layout);
            min = Math.min(min, result.minContrast);
            if (width === 1440 || width === 320) {
              await page.screenshot({ path: join(output, `after-${id}.png`), fullPage: true });
            }
            assert.equal(await page.locator("html").getAttribute("lang"), locale);
            assert.equal(await page.evaluate(() => getComputedStyle(document.body).colorScheme), colorScheme);
            assert.ok((await badge.innerText()).includes(locale === "en" ? "429 cooldown" : "429 冷却"));
            assert.ok((await badge.innerText()).includes(attack));
            assert.ok(result.text.includes(locale === "en" ? "Unpriced" : "未定价"));
            assert.ok(result.text.includes(locale === "en" ? "Local time" : "本地时间"));
            assert.ok(!(await row.innerText()).includes("→"));
            assert.ok((await row.locator("td").last().innerText()).includes("rate_limited"));
            assert.deepEqual(result.contrastFailures, []);
            if (builtin) {
              const percentages = await page.locator(".alert > .mono").evaluateAll(nodes => nodes.map(node => {
                const range = document.createRange();
                range.selectNodeContents(node);
                return range.getClientRects().length;
              }));
              assert.deepEqual(percentages, [1, 1]);
            } else {
              assert.equal(await page.locator(".chain li.first .role.api").count(), 1);
            }
            assert.equal(result.docOverflow, false, `overflow ${result.overflowPx}px`);
            assert.equal(geometry.injected, false);
            assert.deepEqual(geometry.overlaps, []);
            assert.equal(geometry.narrow, 0);
            if (width === 1440) assert.equal(geometry.clipped, false);
            if (width === 1440 && colorScheme === "light" && locale === "en") {
              const timer = badge.locator("time");
              const first = await timer.innerText();
              await page.waitForFunction(value => document.querySelector(".cooldown time")?.textContent !== value, first, { timeout: 3000 });
              await page.locator(builtin ? "#theme" : '[data-action="theme"]').click();
              if (builtin) await page.locator("#language").click();
              else await page.locator('[data-action="locale"]').selectOption("zh-CN");
              await page.reload();
              await page.waitForSelector(".cooldown");
              assert.equal(await page.locator("html").getAttribute("lang"), "zh-CN");
              assert.equal(await page.evaluate(() => getComputedStyle(document.body).colorScheme), "dark");
              await page.clock.fastForward(130000);
              await badge.waitFor({ state: "detached", timeout: 3000 });
            }
            assert.deepEqual(errors, []);
          } catch (error) {
            failures.push(id);
            console.error(id, error.message.slice(0, 700), errors);
          } finally {
            await page.close();
          }
        }
      }
    }
  }
} finally {
  await browser.close();
  server.closeAllConnections();
  server.close();
}
console.log(`32 dashboard cases, ${failures.length} failures, minimum contrast ${min}:1`);
assert.deepEqual(failures, []);
