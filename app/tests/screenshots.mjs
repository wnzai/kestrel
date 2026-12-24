// Headless Chrome check and screenshots of the built UI with mock status data.
// No window opens. Usage: npm run build && npm run screenshots
// Set CHROME to the Chrome/Chromium executable if it is not found.
import { createServer } from "node:http";
import { existsSync, mkdirSync, readFileSync } from "node:fs";
import { extname, join, resolve } from "node:path";
import puppeteer from "puppeteer-core";
import { firstRunMock, runningMock } from "./mock-status.js";

const dist = resolve("ui/dist");
const out = resolve(process.env.MAGPIE_RUST_SHOTS ?? "../docs/screenshots");
const candidates = [
  process.env.CHROME,
  "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
  "/usr/bin/google-chrome",
  "/usr/bin/chromium",
  "/usr/bin/chromium-browser",
  "C:/Program Files/Google/Chrome/Application/chrome.exe",
].filter(Boolean);
const chrome = candidates.find((path) => existsSync(path));
if (!chrome) throw new Error("Chrome not found; set CHROME");

const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".svg": "image/svg+xml" };
const server = createServer((req, res) => {
  const path = join(dist, decodeURIComponent(new URL(req.url, "http://x").pathname === "/" ? "/index.html" : new URL(req.url, "http://x").pathname));
  if (!path.startsWith(dist) || !existsSync(path)) {
    res.writeHead(404).end();
    return;
  }
  res.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" }).end(readFileSync(path));
});
await new Promise((ok) => server.listen(0, "127.0.0.1", ok));
const base = `http://127.0.0.1:${server.address().port}/`;
mkdirSync(out, { recursive: true });

const browser = await puppeteer.launch({ executablePath: chrome, headless: true, args: ["--no-sandbox", "--hide-scrollbars"] });
const failures = [];
// Wrap a capture in a macOS-style window frame (traffic lights + title bar).
async function frame(file, scheme, title) {
  const dark = scheme === "dark";
  const img = readFileSync(file).toString("base64");
  const page = await browser.newPage();
  await page.setViewport({ width: 1400, height: 900, deviceScaleFactor: 2 });
  await page.setContent(`<body style="margin:0;padding:40px;background:${dark ? "#0B0B0E" : "#FFFFFF"}; background-image:radial-gradient(${dark ? "rgba(255,255,255,.07)" : "rgba(15,23,42,.08)"} 1px, transparent 1px); background-size:20px 20px;display:inline-block">
    <div id="w" style="border-radius:12px;overflow:hidden;box-shadow:0 0 0 1px ${dark ? "rgba(255,255,255,.09)" : "#E5E7EB"},0 24px 64px ${dark ? "rgba(0,0,0,.55)" : "rgba(15,23,42,.10)"};width:1280px">
      <div style="height:36px;display:flex;align-items:center;gap:8px;padding:0 14px;background:${dark ? "#141419" : "#F8FAFC"};border-bottom:1px solid ${dark ? "rgba(255,255,255,.09)" : "#E5E7EB"};font:600 13px system-ui;color:${dark ? "#8E8E9E" : "#6B7280"}">
        <i style="width:12px;height:12px;border-radius:50%;background:#FF5F57"></i><i style="width:12px;height:12px;border-radius:50%;background:#FEBC2E"></i><i style="width:12px;height:12px;border-radius:50%;background:#28C840"></i>
        <span style="flex:1;text-align:center;margin-right:56px">${title}</span></div>
      <img src="data:image/png;base64,${img}" style="display:block;width:1280px"></div></body>`);
  const box = await (await page.$("body")).boundingBox();
  await page.screenshot({ path: file, clip: { x: 0, y: 0, width: Math.ceil(box.width), height: Math.ceil(box.height) } });
  await page.close();
}

async function shot({ name, mock, scheme, lang, tab, width = 1120, height = 780, framed = false }) {
  const page = await browser.newPage();
  const errors = [];
  page.on("pageerror", (err) => errors.push(err.message));
  page.on("console", (msg) => msg.type() === "error" && errors.push(msg.text()));
  await page.emulateTimezone("UTC");
  await page.setViewport({ width, height, deviceScaleFactor: 2 });
  await page.emulateMediaFeatures([{ name: "prefers-color-scheme", value: scheme }]);
  await page.evaluateOnNewDocument((m) => { window.__MAGPIE_RUST_MOCK__ = m; }, mock);
  const query = new URLSearchParams({ lang, static: "1", ...(tab ? { tab } : {}) });
  await page.goto(`${base}?${query}`, { waitUntil: "networkidle0" });
  if (mock.running === false && mock.setup?.configured) {
    await page.click('[data-action="toggle"]');
  }
  await page.waitForSelector("main > *");
  const text = await page.evaluate(() => document.body.innerText);
  if (errors.length) failures.push(`${name}: ${errors.join("; ")}`);
  if (name.startsWith("app-dashboard") && !/blocked|已拦截|拒否/.test(text)) failures.push(`${name}: no blocked row`);
  if (name.startsWith("app-dashboard") && !text.includes("refactor-42")) failures.push(`${name}: no task`);
  const file = join(out, `${name}.png`);
  await page.screenshot({ path: file, fullPage: true });
  await page.close();
  if (framed) await frame(file, scheme, "Magpie-Rust Desktop");
  console.log("wrote", file);
}

// Omit hard-coded version string in static screenshots so images never go stale across releases.
const shotRunningMock = { ...runningMock, status: { ...runningMock.status, version: "" } };

for (const scheme of ["light", "dark"]) {
  await shot({ name: `app-dashboard-${scheme}`, mock: shotRunningMock, scheme, lang: "en", width: 1280, height: 900, framed: true });
}
for (const scheme of ["light", "dark"]) {
  await shot({ name: `app-dashboard-zh-${scheme}`, mock: shotRunningMock, scheme, lang: "zh-CN", width: 1280, height: 900, framed: true });
  await shot({ name: `app-dashboard-ja-${scheme}`, mock: shotRunningMock, scheme, lang: "ja", width: 1280, height: 900, framed: true });
}
await shot({ name: "app-wizard-light", mock: firstRunMock, scheme: "light", lang: "en", height: 620 });
await shot({ name: "app-connect-dark", mock: shotRunningMock, scheme: "dark", lang: "en", tab: "setup", height: 620 });
await shot({ name: "app-settings-light", mock: shotRunningMock, scheme: "light", lang: "zh-CN", tab: "settings", height: 520 });
await browser.close();
server.close();
if (failures.length) {
  console.error(failures.join("\n"));
  process.exit(1);
}
