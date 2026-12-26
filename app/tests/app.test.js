import { beforeEach, describe, expect, it } from "vitest";
import { createBridge } from "../ui/src/bridge.js";
import { bytes, ms, percent, relativeExpiry, uptime } from "../ui/src/format.js";
import { initialLocale, messages, systemLocale, translate } from "../ui/src/i18n.js";
import { snippets } from "../ui/src/snippets.js";
import { firstRunMock, runningMock } from "./mock-status.js";

globalThis.__MAGPIE_RUST_NO_AUTOSTART__ = true;
const { createApp, escapeHtml } = await import("../ui/src/main.js");

const memoryStorage = () => {
  const data = new Map();
  return { getItem: (k) => data.get(k) ?? null, setItem: (k, v) => data.set(k, v) };
};

async function mount(mock, languages = ["en-US"]) {
  document.body.innerHTML = '<div id="root"></div>';
  const root = document.getElementById("root");
  const app = createApp(root, { bridge: createBridge(mock), storage: memoryStorage(), languages, pollMs: 0 });
  await app.start();
  return { app, root };
}

describe("i18n", () => {
  it("matches the first supported language and Chinese script", () => {
    expect(systemLocale(["zh-CN"])).toBe("zh-CN");
    expect(systemLocale(["zh-Hans-CN", "en"])).toBe("zh-CN");
    expect(systemLocale(["fr-FR", "en-US"])).toBe("fr");
    expect(systemLocale(["zh-Hant-HK"])).toBe("zh-TW");
    expect(systemLocale(["it", "ja-JP"])).toBe("ja");
    expect(systemLocale([])).toBe("en");
  });
  it("prefers a saved choice over the system language", () => {
    const storage = memoryStorage();
    storage.setItem("magpie-rust.locale", "zh-CN");
    expect(initialLocale(storage, ["en-US"])).toBe("zh-CN");
  });
  it("provides complete translations and matching placeholders in all eight languages", () => {
    expect(Object.keys(messages)).toEqual(["en", "zh-CN", "zh-TW", "ja", "ko", "es", "de", "fr"]);
    const placeholders = text => (text.match(/[{][^}]+[}]/g) ?? []).sort();
    for (const bundle of Object.values(messages)) {
      expect(Object.keys(bundle).sort()).toEqual(Object.keys(messages.en).sort());
      for (const [key, text] of Object.entries(bundle)) {
        expect(text.trim()).not.toBe("");
        expect(placeholders(text)).toEqual(placeholders(messages.en[key]));
      }
    }
  });
  it("fills placeholders", () => {
    expect(translate("en", "running", { address: "127.0.0.1:8787" })).toBe("Running on 127.0.0.1:8787");
  });
});

describe("format", () => {
  it("formats bytes, durations and percentages", () => {
    expect(bytes(512)).toBe("512 B");
    expect(bytes(1048576)).toBe("1.0 MiB");
    expect(ms(0.21)).toBe("210 µs");
    expect(ms(412.6)).toBe("413 ms");
    expect(percent(29, 32)).toBe(91);
    expect(percent(40, 32)).toBe(100);
    const now = Date.UTC(2026, 11, 25, 12, 0, 0);
    expect(relativeExpiry(now / 1000 + 7200, now)).toEqual({ state: "future", label: "2h" });
    expect(relativeExpiry(now / 1000 + 3900, now)).toEqual({ state: "future", label: "1h 5m" });
    expect(relativeExpiry(now / 1000 - 600, now)).toEqual({ state: "past", label: "10m" });
    expect(relativeExpiry(null, now)).toBeNull();
  });
});

describe("client snippets", () => {
  it("match the README setup for each client", () => {
    const [claude, codex, opencode, gemini] = snippets({ listen: "127.0.0.1:9000", model: "m", configDir: "~/.config/magpie-rust" });
    expect(claude.code).toContain("ANTHROPIC_BASE_URL=http://127.0.0.1:9000");
    expect(codex.code).toContain("magpie-rust.config.toml");
    expect(codex.code).toContain("codex --profile magpie-rust");
    expect(opencode.code).toContain("OPENCODE_CONFIG=~/.config/magpie-rust/opencode.json");
    expect(gemini.code).toContain("GOOGLE_GEMINI_BASE_URL=http://127.0.0.1:9000");
  });
});

describe("app", () => {
  beforeEach(() => {
    document.body.innerHTML = "";
  });

  it("shows the setup wizard on first run, then the client commands", async () => {
    const { root } = await mount(firstRunMock);
    expect(root.querySelector('[data-testid="wizard"]')).not.toBeNull();
    expect(root.querySelector('[data-action="toggle"]').disabled).toBe(true);
    const form = root.querySelector('[data-form="setup"]');
    form.querySelector('[name="upstream"]').value = "http://127.0.0.1:8080";
    form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="connect"]')).not.toBeNull();
    expect(root.textContent).toContain("ANTHROPIC_BASE_URL=http://127.0.0.1:8787");
    expect(root.textContent).toContain("~/.config/magpie-rust/magpie-rust.env");
  });

  it("starts and stops the gateway", async () => {
    const { root } = await mount({ ...runningMock, running: false });
    expect(root.querySelector('[data-testid="not-running"]')).not.toBeNull();
    root.querySelector('[data-action="toggle"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="gateway-state"]').textContent).toContain("Running on 127.0.0.1:8787");
    root.querySelector('[data-action="toggle"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="gateway-state"]').textContent).toBe("Stopped");
  });

  it("renders budgets, upstream, latency and blocked requests in red with the reason", async () => {
    const { root } = await mount(runningMock);
    expect(root.querySelectorAll('[data-testid="task"]')).toHaveLength(3);
    const bars = [...root.querySelectorAll('[role="progressbar"]')].map((b) => b.getAttribute("aria-valuenow"));
    expect(bars).toContain("100");
    expect(root.querySelector(".meter span.full")).not.toBeNull();
    expect(root.querySelector('[data-testid="upstream"]').textContent).toContain("Reachable");
    expect(root.querySelector('[data-testid="latency"]').textContent).toContain("p50 413 ms");
    const blocked = root.querySelectorAll("tr.blocked");
    expect(blocked).toHaveLength(2);
    expect(blocked[0].textContent).toContain("blocked: duplicate_request");
    expect(root.querySelectorAll('[data-testid="request-row"]')).toHaveLength(5);
  });

  it("switches language by hand and follows the system language by default", async () => {
    const zh = await mount(runningMock, ["zh-CN"]);
    expect(zh.root.textContent).toContain("任务预算");
    const select = zh.root.querySelector('[data-action="locale"]');
    select.value = "en";
    select.dispatchEvent(new Event("change", { bubbles: true }));
    expect(zh.root.textContent).toContain("Task budgets");
    expect(document.documentElement.lang).toBe("en");
  });

  it.each(Object.keys(messages))("renders every screen and errors in %s", async (locale) => {
    const strings = messages[locale];
    const setup = await mount(firstRunMock, [locale]);
    expect(setup.root.textContent).toContain(strings.wizardIntro);
    const { root, app } = await mount(runningMock, [locale]);
    expect(root.querySelectorAll('[data-action="locale"] option')).toHaveLength(8);
    expect(document.documentElement.lang).toBe(locale);
    expect(root.textContent).toContain(strings.tasks);
    expect(root.textContent).toContain(strings.reachable);
    root.querySelector('[data-tab="setup"]').click();
    expect(root.textContent).toContain(strings.connectIntro);
    root.querySelector('[data-tab="settings"]').click();
    expect(root.textContent).toContain(strings.duplicateWindowMs);
    app.notice = { kind: "error", text: "Magpie-Rust Desktop only listens on 127.0.0.1 or ::1" };
    app.render();
    expect(root.querySelector(".notice").textContent).toContain(strings.loopbackOnly);
  });

  it("saves settings", async () => {
    const bridge = createBridge(runningMock);
    document.body.innerHTML = '<div id="root"></div>';
    const root = document.getElementById("root");
    const app = createApp(root, { bridge, storage: memoryStorage(), languages: ["en"], pollMs: 0 });
    await app.start();
    root.querySelector('[data-tab="settings"]').click();
    const form = root.querySelector('[data-form="settings"]');
    form.querySelector('[name="max_task_requests"]').value = "8";
    form.dispatchEvent(new Event("submit", { bubbles: true, cancelable: true }));
    await new Promise((r) => setTimeout(r, 0));
    expect(bridge.state.setup.settings.max_task_requests).toBe(8);
    expect(root.textContent).toContain("Restart the gateway to apply");
  });
});

it("shows route history, changes client wiring (including Gemini) and runs diagnostics without false port conflict", async () => {
  const { root } = await mount(runningMock);
  expect(root.querySelector('[data-testid="routes"]').textContent).toContain("http_503");
  expect(root.textContent).toContain("api.deepseek.com");
  root.querySelector('[data-client="codex"]').click();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(root.querySelector('[data-client="codex"]').dataset.wire).toBe("connect");
  root.querySelector('[data-client="gemini"]').click();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(root.querySelector('[data-client="gemini"]').dataset.wire).toBe("disconnect");
  root.querySelector('[data-wire="doctor"]').click();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(root.textContent).toContain("Running on 127.0.0.1:8787");
  expect(root.textContent).not.toContain("Port in use");
});

it("reports external port conflicts and registry errors in diagnostics", async () => {
  const { root } = await mount({
    ...runningMock,
    running: false,
    doctor: {
      port_available: false,
      gateway_running: false,
      registry_error: "invalid magpie.json: expected value",
      upstreams: [],
    },
  });
  root.querySelector('[data-wire="doctor"]').click();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(root.textContent).toContain("Port in use");
  expect(root.textContent).toContain("invalid magpie.json");
});

it("keeps unsaved settings while checking the proposed route", async () => {
  const {root} = await mount(runningMock);
  root.querySelector('[data-tab="settings"]').click();
  root.querySelector('[name="fallback"]').value = "http://127.0.0.1:9000";
  root.querySelector('[data-wire="doctor"]').click();
  await new Promise(resolve => setTimeout(resolve, 0));
  expect(root.querySelector('[name="fallback"]').value).toBe("http://127.0.0.1:9000");
});

it("shows agent routes, provider pool, failover groups, profiles and the usage ledger", async () => {
  const { root } = await mount(runningMock);
  const agents = root.querySelector('[data-testid="agents"]').textContent;
  expect(agents).toContain("group/opus-pool");
  expect(agents).toContain("Gemini CLI");
  expect(root.querySelectorAll('[data-testid="provider"]')).toHaveLength(4);
  expect(root.querySelector('[data-testid="routes"]').textContent).toContain("5×429");
  expect(root.querySelectorAll('[data-testid="group"]')).toHaveLength(2);
  expect(root.querySelector(".profile.on").textContent).toContain("work");
  expect(root.querySelector('[data-testid="quota"]').textContent).toContain("1.11M");
  expect(root.querySelector('[data-testid="gate"]').textContent).toContain("Armed");
});

it("renders OAuth subscription providers with OAuth badge and without false missing-key warning", async () => {
  const oauthMock = {
    ...runningMock,
    status: {
      ...runningMock.status,
      providers: [
        {
          name: "codex-oauth",
          protocol: "openai-responses",
          auth: "oauth",
          base_url: "https://chatgpt.com/backend-api/codex",
          models: ["gpt-5.3-codex"],
          priority: 50,
          weight: 1,
          enabled: true,
          api_key_configured: true,
          api_key_source: "oauth:codex",
          oauth: { provider: "codex", configured: true, status: "valid", has_refresh_token: true },
        },
      ],
    },
  };
  const { root } = await mount(oauthMock);
  const prov = root.querySelector('[data-testid="provider"]');
  expect(prov.textContent).toContain("codex-oauth");
  expect(prov.textContent).toContain("OAuth");
  expect(prov.textContent).not.toContain("No key");
  expect(prov.querySelector(".dot.on")).not.toBeNull();
});

describe("updates", () => {
  it("shows a non-intrusive update banner that can be opened, skipped, or dismissed", async () => {
    const mock = {
      ...runningMock,
      update: {
        current_version: "0.9.2",
        latest_version: "0.9.3",
        update_available: true,
        status: "update_available",
        cached: true,
        auto_check: true,
        skipped_version: null,
        dismissed_version: null,
        release_url: "https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3",
        install_method: "desktop-macos",
        upgrade_command: "curl -fsSL https://raw.githubusercontent.com/wnzai/magpie-rust/v0.9.3/scripts/install.sh | sh -s -- --desktop v0.9.3",
      },
    };
    const bridge = createBridge(mock);
    document.body.innerHTML = '<div id="root"></div>';
    const root = document.getElementById("root");
    const app = createApp(root, { bridge, storage: memoryStorage(), languages: ["en"], pollMs: 0 });
    await app.start();
    await new Promise((r) => setTimeout(r, 0));

    const banner = root.querySelector('[data-testid="update-banner"]');
    expect(banner).not.toBeNull();
    expect(banner.textContent).toContain("v0.9.3");

    // Clicking Download opens verified release page (never silent install).
    banner.querySelector('[data-update-action="open"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(bridge.state.openedUrls).toEqual(["https://github.com/wnzai/magpie-rust/releases/tag/v0.9.3"]);

    // Skipping persists skipped_version and hides the banner.
    banner.querySelector('[data-update-action="skip"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(bridge.state.update.skipped_version).toBe("0.9.3");
    expect(root.querySelector('[data-testid="update-banner"]')).toBeNull();

    // Settings tab allows clearing skip, toggling auto-check, and manual checking.
    root.querySelector('[data-tab="settings"]').click();
    const updates = root.querySelector('[data-testid="updates"]');
    expect(updates.textContent).toContain("Clear skipped version");
    updates.querySelector('[data-update-action="clear-skip"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(bridge.state.update.skipped_version).toBeNull();

    const toggle = root.querySelector('[data-action="toggle-auto-update"]');
    toggle.checked = false;
    toggle.dispatchEvent(new Event("change", { bubbles: true }));
    await new Promise((r) => setTimeout(r, 0));
    expect(bridge.state.update.auto_check).toBe(false);
  });

  it("handles offline and rate-limited manual update checks cleanly without blocking", async () => {
    const offlineMock = {
      ...runningMock,
      update: {
        current_version: "0.9.2",
        latest_version: null,
        update_available: false,
        status: "offline",
        cached: false,
        auto_check: true,
        skipped_version: null,
        dismissed_version: null,
        release_url: "https://github.com/wnzai/magpie-rust/releases/latest",
        install_method: "desktop-macos",
        upgrade_command: "",
      },
    };
    const { root } = await mount(offlineMock);
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="update-banner"]')).toBeNull();
    root.querySelector('[data-tab="settings"]').click();
    expect(root.querySelector('[data-testid="updates"]').textContent).toContain("Offline");
  });

  it("displays detected install channel and channel-aware upgrade command", async () => {
    const brewMock = {
      ...runningMock,
      update: {
        current_version: "0.11.0",
        latest_version: "0.11.1",
        update_available: true,
        status: "update_available",
        cached: true,
        auto_check: true,
        skipped_version: null,
        dismissed_version: null,
        release_url: "https://github.com/wnzai/magpie-rust/releases/tag/v0.11.1",
        install_method: "homebrew",
        upgrade_command: "brew update && brew upgrade wnzai/tap/magpie-rust",
      },
    };
    const { root } = await mount(brewMock);
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector('[data-testid="update-banner"]').textContent).toContain("Homebrew");
    root.querySelector('[data-tab="settings"]').click();
    const updates = root.querySelector('[data-testid="updates"]');
    expect(updates.querySelector('[data-testid="update-channel"]').textContent).toContain("Homebrew");
    expect(updates.textContent).toContain("brew update && brew upgrade wnzai/tap/magpie-rust");
  });
});

describe("v0.11.0 OAuth subscriptions, hybrid failover, theme toggle, and zero-PII guard", () => {
  it("visualizes OAuth expiry/refresh states and hybrid subscription-to-API failover chains", async () => {
    const nowS = Math.floor(Date.now() / 1000);
    const hybridMock = {
      ...runningMock,
      status: {
        ...runningMock.status,
        providers: [
          {
            name: "codex-oauth",
            protocol: "openai-responses",
            auth: "oauth",
            base_url: "https://chatgpt.com/backend-api/codex",
            models: ["gpt-5.3-codex"],
            priority: 10,
            weight: 1,
            enabled: true,
            api_key_configured: true,
            api_key_source: "oauth:codex",
            oauth: { provider: "codex", configured: true, status: "valid", has_refresh_token: true, expires_at_unix_s: nowS + 7200, expired: false, plan: "plus" },
          },
          {
            name: "claude-oauth",
            protocol: "anthropic",
            auth: "oauth",
            base_url: "https://api.anthropic.com",
            models: ["claude-sonnet-4-5"],
            priority: 20,
            weight: 1,
            enabled: true,
            api_key_configured: true,
            api_key_source: "oauth:claude",
            oauth: { provider: "claude", configured: true, status: "expiring_soon", has_refresh_token: true, expires_at_unix_s: nowS + 180, expired: false, plan: "max" },
          },
          {
            name: "gemini-oauth",
            protocol: "openai",
            auth: "oauth",
            base_url: "https://generativelanguage.googleapis.com",
            models: ["gemini-2.5-pro"],
            priority: 30,
            weight: 1,
            enabled: true,
            api_key_configured: true,
            api_key_source: "oauth:gemini",
            oauth: { provider: "gemini", configured: true, status: "expired", has_refresh_token: false, expires_at_unix_s: nowS - 600, expired: true, plan: null },
          },
          {
            name: "openai",
            protocol: "openai-responses",
            auth: "api-key",
            base_url: "https://api.openai.com",
            models: ["gpt-5.5"],
            priority: 40,
            weight: 1,
            enabled: true,
            api_key_configured: true,
            api_key_source: "env:OPENAI_API_KEY",
          },
        ],
        groups: [
          {
            name: "sub-hybrid",
            strategy: "failover",
            targets: [
              { provider: "codex-oauth", model: "gpt-5.3-codex", spec: "codex-oauth/gpt-5.3-codex" },
              { provider: "gemini-oauth", model: "gemini-2.5-pro", spec: "gemini-oauth/gemini-2.5-pro" },
              { provider: "openai", model: "gpt-5.5", spec: "openai/gpt-5.5" },
            ],
          },
        ],
      },
    };
    const { root } = await mount(hybridMock);
    const providers = [...root.querySelectorAll('[data-testid="provider"]')];
    expect(providers).toHaveLength(4);
    expect(providers[0].textContent).toContain("OAuth · codex");
    expect(providers[0].textContent).toContain("plus");
    expect(providers[0].textContent).toContain("Valid");
    expect(providers[0].querySelector(".dot.on")).not.toBeNull();

    expect(providers[1].textContent).toContain("Expiring soon");
    expect(providers[1].textContent).toContain("magpie-rust auth refresh claude-oauth");
    expect(providers[1].querySelector(".dot.warn")).not.toBeNull();

    expect(providers[2].textContent).toContain("Expired");
    expect(providers[2].textContent).toContain("magpie-rust auth import gemini");
    expect(providers[2].querySelector(".dot.err")).not.toBeNull();

    const hybridBadge = root.querySelector('[data-testid="hybrid-badge"]');
    expect(hybridBadge).not.toBeNull();
    expect(hybridBadge.textContent).toContain("Hybrid");
    const groupText = root.querySelector('[data-testid="group"]').textContent;
    expect(groupText).toContain("SUB");
    expect(groupText).toContain("API");
    expect(root.querySelector(".chain li.is-expired")).not.toBeNull();
  });

  it("never renders sensitive OAuth tokens, emails, account IDs, or unsafe plan values", async () => {
    const piiTokens = [
      "eyJ_SECRET_ACCESS_TOKEN_123",
      "rt_SECRET_REFRESH_TOKEN_456",
      "id_SECRET_ID_TOKEN_789",
      "acct_SECRET_ACCOUNT_ID_000",
      "owner-secret@example.invalid",
      "sk-SECRET-INLINE-KEY-999",
    ];
    const poisonedMock = {
      ...runningMock,
      status: {
        ...runningMock.status,
        providers: [
          {
            name: "codex-oauth",
            protocol: "openai-responses",
            auth: "oauth",
            base_url: "https://chatgpt.com/backend-api/codex",
            enabled: true,
            api_key: piiTokens[5],
            api_key_configured: true,
            oauth: {
              provider: "codex",
              configured: true,
              status: "valid",
              has_refresh_token: true,
              access_token: piiTokens[0],
              refresh_token: piiTokens[1],
              id_token: piiTokens[2],
              account_id: piiTokens[3],
              email: piiTokens[4],
              plan: piiTokens[4], // email-shaped plan must be rejected by safePlan
            },
          },
        ],
      },
    };
    const { root } = await mount(poisonedMock);
    const html = root.innerHTML;
    const text = root.textContent;
    for (const secret of piiTokens) {
      expect(html).not.toContain(secret);
      expect(text).not.toContain(secret);
    }
  });

  it("toggles and persists light/dark theme cleanly", async () => {
    const storage = memoryStorage();
    document.body.innerHTML = '<div id="root"></div>';
    const root = document.getElementById("root");
    const app = createApp(root, { bridge: createBridge(runningMock), storage, languages: ["en"], pollMs: 0 });
    await app.start();
    const themeBtn = root.querySelector('[data-action="theme"]');
    expect(themeBtn).not.toBeNull();
    themeBtn.click();
    expect(document.documentElement.dataset.theme).toBe("dark");
    expect(storage.getItem("magpie-rust.theme")).toBe("dark");
    root.querySelector('[data-action="theme"]').click();
    expect(document.documentElement.dataset.theme).toBe("light");
    expect(storage.getItem("magpie-rust.theme")).toBe("light");
    delete document.documentElement.dataset.theme;
  });

  it("escapes HTML and attribute characters (& < > \" ' `) against malicious provider, version, and error strings", async () => {
    expect(escapeHtml(`a&b<c>d"e'f\`g`)).toBe("a&amp;b&lt;c&gt;d&quot;e&#39;f&#96;g");
    const maliciousProvider = `evil"'/><img src=x onerror=1>`;
    const maliciousVersion = `0.12.0"' data-pwn="1"><svg onload=1>`;
    const maliciousError = `boom'"><script>window.__xss=1</script>`;
    const xssMock = {
      ...runningMock,
      status: {
        ...runningMock.status,
        providers: [
          {
            name: maliciousProvider,
            protocol: `openai"'><b id="pwn">`,
            auth: "oauth",
            base_url: "https://example.invalid",
            enabled: true,
            api_key_configured: true,
            oauth: { provider: "codex", configured: true, status: "expired", has_refresh_token: true },
          },
        ],
        upstream: { reachable: false, error: maliciousError },
      },
      update: {
        current_version: "0.11.0",
        latest_version: maliciousVersion,
        update_available: true,
        status: "update_available",
        cached: true,
        auto_check: true,
        skipped_version: null,
        dismissed_version: null,
        release_url: "https://github.com/wnzai/magpie-rust/releases/latest",
        install_method: `homebrew'"><img src=x>`,
        upgrade_command: `brew upgrade '"><img src=x>`,
      },
    };
    const { root } = await mount(xssMock);
    await new Promise((r) => setTimeout(r, 0));
    expect(root.querySelector("img[src='x']")).toBeNull();
    expect(root.querySelector("svg[onload]")).toBeNull();
    expect(root.querySelector("script")).toBeNull();
    expect(root.querySelector("#pwn")).toBeNull();
    const skipBtn = root.querySelector('[data-update-action="skip"]');
    expect(skipBtn).not.toBeNull();
    expect(skipBtn.dataset.version).toBe(maliciousVersion);
    expect(skipBtn.hasAttribute("data-pwn")).toBe(false);
    expect(root.querySelector('[data-testid="provider"]').textContent).toContain(maliciousProvider);
    expect(root.querySelector('[data-testid="upstream"]').textContent).toContain(maliciousError);
  });
});

describe("observability dashboard", () => {
  it("renders 80%/90% alerts, today/7d/all windows, model/client breakdowns, cache savings, rate-limit bars, errors-only filter, and CSV export", async () => {
    const { app, root } = await mount(runningMock);

    // Alerts banner (critical + warning)
    const alerts = root.querySelector('[data-testid="quota-alerts"]');
    expect(alerts).not.toBeNull();
    expect(alerts.textContent).toContain("92.0%");
    expect(alerts.textContent).toContain("85.0%");

    // Rate-limit windows with progress bars and countdowns
    const winCard = root.querySelector('[data-testid="quota-windows"]');
    expect(winCard).not.toBeNull();
    expect(winCard.textContent).toContain("codex_primary");
    expect(winCard.textContent).toContain("resets in 2m 5s");

    // Switch window to Today and verify Today spend & cache savings
    root.querySelector('[data-quota-window="today"]').click();
    const quota = root.querySelector('[data-testid="quota"]').textContent;
    expect(quota).toContain("$1.42");
    expect(quota).toContain("$0.9600");
    expect(quota).toContain("hit 75.0%");

    // Switch dimension to Model and Client
    root.querySelector('[data-quota-dim="model"]').click();
    expect(root.querySelector('[data-testid="usage-breakdown"]').textContent).toContain("claude-opus-5-5");
    root.querySelector('[data-quota-dim="client"]').click();
    expect(root.querySelector('[data-testid="usage-breakdown"]').textContent).toContain("Claude Code");

    // Export CSV generates RFC-4180 CSV with model & client dimensions
    root.querySelector('[data-action="export-csv"]').click();
    await new Promise((r) => setTimeout(r, 0));
    expect(app.lastExportedCsv).toContain("window,dimension,name,requests,");
    expect(app.lastExportedCsv).toContain("today,model,claude-opus-5-5,");
    expect(app.lastExportedCsv).toContain("today,client,Claude Code,");

    // Errors-only filter restricts request stream to blocked/error rows
    const errToggle = root.querySelector('[data-action="errors-only"]');
    errToggle.checked = true;
    errToggle.dispatchEvent(new Event("change", { bubbles: true }));
    expect(root.querySelectorAll('[data-testid="request-row"]')).toHaveLength(2);
  });
});

describe("dashboard attribution and cooldowns", () => {
  it.each([undefined, null, NaN, Infinity, -Infinity])("handles missing or non-finite uptime %s", (value) => {
    expect(uptime(value)).toBe("—");
  });

  it.each([["en", "429 cooldown", "Unpriced"], ["zh-CN", "429 冷却", "未定价"]])(
    "shows escaped, active cooldowns and distinguishes attempts in %s",
    async (locale, label, price) => {
      const mock = structuredClone(runningMock);
      const st = mock.status;
      st.uptime_s = undefined;
      st.cooldowns = [
        { key: '<img src=x onerror="alert(1)">', until_unix_ms: Date.now() + 60000 },
        { key: "expired", until_unix_ms: Date.now() - 1000 },
      ];
      st.usage_windows.today = { requests: 2, failovers: 1, unpriced_requests: 1 };
      st.burn_rate = { samples: 1, observed_seconds: 2, tokens_per_minute: 7671 };
      st.recent_requests = [{ ...st.recent_requests[1], request_model: "openai/gpt-5.5", status: 429, priced: false, cost_usd: 0, flags: [] }];
      const { app, root } = await mount(mock, [locale]);
      app.stop();
      root.querySelector('[data-quota-window="today"]').click();
      const badge = root.querySelector('[data-testid="cooldown"]');
      expect(badge.textContent).toContain(label);
      expect(badge.textContent).toContain("<img");
      expect(badge.querySelector("img")).toBeNull();
      expect(root.querySelectorAll('[data-testid="cooldown"]')).toHaveLength(1);
      const row = root.querySelector('[data-testid="request-row"]');
      expect(row.textContent).not.toContain("→");
      expect(row.lastElementChild.textContent).toContain("429");
      expect(row.textContent).toContain(price);
      const quota = root.querySelector('[data-testid="quota"]').textContent;
      expect(quota).toContain(price);
      expect(quota).toContain("2s");
      expect(quota).not.toContain("7671 tok/min");
      expect(quota).toContain(locale === "en" ? "1 client request · 2 upstream attempts" : "1 次客户端请求 · 2 次上游尝试");
      expect(root.textContent).not.toContain("NaNs");
    },
  );
});
