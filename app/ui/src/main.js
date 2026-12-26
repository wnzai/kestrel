import { createBridge } from "./bridge.js";
import { buildQuotaCsv, bytes, clock, countdown, ms, percent, relativeExpiry, uptime, usd } from "./format.js";
import { LOCALES, languageNames, initialLocale, saveLocale, translate } from "./i18n.js";
import { snippets } from "./snippets.js";

const THEME_STORAGE_KEY = "magpie-rust.theme";
const SAFE_PLAN_RE = /^[a-z0-9][a-z0-9_-]{0,15}$/i;
const SAFE_OAUTH_PROVIDER_RE = /^(codex|claude|gemini)$/i;

const CHANNEL_KEYS = {
  homebrew: "channelHomebrew",
  cargo: "channelCargo",
  "install-script": "channelInstallScript",
  "windows-zip": "channelWindowsZip",
  "desktop-macos": "channelDesktopMacos",
  "desktop-windows": "channelDesktopWindows",
  "desktop-linux": "channelDesktopLinux",
};

function safePlan(plan) {
  if (typeof plan !== "string") return null;
  const trimmed = plan.trim();
  return SAFE_PLAN_RE.test(trimmed) ? trimmed : null;
}

function safeOAuthProvider(provider) {
  if (typeof provider !== "string") return null;
  const trimmed = provider.trim().toLowerCase();
  return SAFE_OAUTH_PROVIDER_RE.test(trimmed) ? trimmed : null;
}

function isDarkTheme(theme) {
  if (theme === "dark") return true;
  if (theme === "light") return false;
  return Boolean(globalThis.matchMedia?.("(prefers-color-scheme: dark)")?.matches);
}

const SETTINGS = [
  ["max_request_bytes", "maxRequestBytes", 1048576],
  ["max_task_requests", "maxTaskRequests", 32],
  ["max_task_input_bytes", "maxTaskInputBytes", 8388608],
  ["duplicate_window_ms", "duplicateWindowMs", 2000],
  ["max_identical_requests", "maxIdenticalRequests", 3],
  ["max_attempts", "maxAttempts", 1],
  ["retries", "retries", 0],
];

export function escapeHtml(text) {
  return String(text ?? "").replace(/[&<>"'`]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;", "`": "&#96;" })[c]);
}

const escape = escapeHtml;

export function createApp(root, { bridge = createBridge(), storage = globalThis.localStorage, languages, pollMs = 1000, autoCheckUpdates = true } = {}) {
  const savedTheme = storage?.getItem?.(THEME_STORAGE_KEY);
  const app = {
    locale: initialLocale(storage, languages),
    theme: savedTheme === "light" || savedTheme === "dark" ? savedTheme : null,
    tab: "dashboard",
    setup: null,
    gateway: { running: false, address: null, error: null },
    status: null,
    clients: {},
    diagnostics: null,
    manual: false,
    notice: null,
    update: null,
    updateChecking: false,
    updateDismissed: false,
    quotaWindow: "all",
    quotaDim: "provider",
    errorsOnly: false,
    busy: false,
    timer: null,
  };
  const t = (key, vars) => translate(app.locale, key, vars);

  function applyTheme() {
    const docEl = globalThis.document?.documentElement;
    if (!docEl) return;
    if (app.theme === "light" || app.theme === "dark") {
      docEl.dataset.theme = app.theme;
    } else {
      delete docEl.dataset.theme;
    }
  }
  applyTheme();

  function errorText(value) {
    const message = String(value);
    if (message.includes("configuration or backup changed")) return t("drift");
    if (message.includes("custom Codex provider")) return t("customProvider");
    if (message.startsWith("Magpie-Rust Desktop only listens")) return t("loopbackOnly");
    if (message.startsWith("magpie-rust did not report")) return t("startTimeout");
    if (message.startsWith("magpie-rust exited with ")) return t("exited", { status: message.slice("magpie-rust exited with ".length) });
    if (message.endsWith("is not an address like 127.0.0.1:8787")) return t("invalidAddress");
    if (message === "timed out after 3 s") return t("timeout");
    if (message.startsWith("cannot find a config directory")) return t("configPath");
    if (message.includes("drop the trailing /v1:")) return t("removeVersion");
    if (message.includes("is already in use, probably by another magpie-rust")) return t("addressBusy");
    for (const [prefix, key] of Object.entries({
      "cannot run ": "cannotRun",
      "cannot read ": "readError",
      "cannot write ": "writeError",
      "status request failed: ": "statusError",
      "bad status response: ": "invalidStatus",
    })) {
      if (message.startsWith(prefix)) return t(key, { detail: message.slice(prefix.length) });
    }
    return message;
  }

  function header() {
    const g = app.gateway;
    const state = app.busy ? t("starting") : g.running ? t("running", { address: g.address }) : t("stopped");
    const dark = isDarkTheme(app.theme);
    const brandIcon = app.theme
      ? `<img src="${dark ? "mark-dark.svg" : "mark.svg"}" alt="" width="26" height="26">`
      : `<picture><source media="(prefers-color-scheme: dark)" srcset="mark-dark.svg"><img src="mark.svg" alt="" width="26" height="26"></picture>`;
    return `
      <header class="bar">
        <div class="brand">${brandIcon}<span>${t("appName")}</span></div>
        <nav class="tabs" role="tablist">
          ${["dashboard", "setup", "settings"].map((tab) => `<button role="tab" data-tab="${tab}" aria-selected="${app.tab === tab}">${t(tab === "dashboard" ? "tabDashboard" : tab === "setup" ? "tabSetup" : "tabSettings")}</button>`).join("")}
        </nav>
        <div class="controls">
          <span class="pill ${g.running ? "ok" : "off"}" data-testid="gateway-state">${escape(state)}</span>
          <button class="primary" data-action="toggle" ${app.busy || !app.setup?.configured ? "disabled" : ""}>${g.running ? t("stop") : t("start")}</button>
          <button type="button" class="theme-btn" data-action="theme" aria-label="${escape(t("themeToggle"))}" aria-pressed="${dark}"><svg viewBox="0 0 16 16" aria-hidden="true"><path fill="currentColor" d="M8 1a7 7 0 1 0 0 14A7 7 0 0 0 8 1Zm0 1.5v11a5.5 5.5 0 0 1 0-11Z"/></svg></button>
          <label class="lang">${t("language")}
            <select data-action="locale">${LOCALES.map((l) => `<option value="${l}" ${l === app.locale ? "selected" : ""}>${languageNames[l]}</option>`).join("")}</select>
          </label>
        </div>
      </header>`;
  }

  function wizard() {
    const s = app.setup ?? {};
    return `
      <section class="card wizard" data-testid="wizard">
        <h1>${t("wizardTitle")}</h1>
        <p class="muted">${t("wizardIntro")}</p>
        <form data-form="setup">
          <label>${t("upstreamUrl")}<input name="upstream" type="url" required placeholder="https://api.anthropic.com" value="${escape(s.upstream ?? "")}"></label>
          <label>${t("listenAddress")}<input name="listen" required value="${escape(s.listen ?? "127.0.0.1:8787")}"></label>
          <label>${t("model")}<input name="model" required value="${escape(s.model ?? "gpt-5.5")}"></label>
          <button class="primary" type="submit">${t("saveAndContinue")}</button>
        </form>
      </section>`;
  }

  function controls() {
    return `<section class="card controls-panel">
      <div class="links">${AGENTS.map(([id,name]) => {
        const on = app.clients[id];
        return `<div><strong>${name}</strong><span class="${on ? "ok" : "muted"}">${t(on ? "connected" : "disconnected")}</span>
          <button data-wire="${on ? "disconnect" : "connect"}" data-client="${id}" ${app.busy ? "disabled" : ""}>${t(on ? "disconnect" : "connect")}</button></div>`;
      }).join("")}</div>
      <button data-wire="doctor" ${app.busy ? "disabled" : ""}>${t("doctor")}</button>
      ${diagnosis()}
    </section>`;
  }

  function diagnosis() {
    const d = app.diagnostics;
    if (!d) return "";
    const listen = d.listen ?? app.setup.listen;
    const portLine = d.gateway_running
      ? t("running", { address: listen })
      : `${listen} · ${t(d.port_available ? "free" : "busy")}`;
    const regErr = d.registry_error ? `<p class="bad">${escape(d.registry_error)}</p>` : "";
    return `<p>${escape(portLine)}</p>${regErr}${servers(d.upstreams)}`;
  }

  function servers(list = []) {
    return list.map(u => `<div class="server"><code>${escape(u.url)}</code>
      <span class="${u.reachable === false ? "bad" : "muted"}">${escape(u.reachable ? t("connectTime", { ms: u.connect_ms }) : t(u.reachable === false ? "unreachable" : "unknown"))}</span></div>`).join("");
  }

  function connect() {
    const s = app.setup;
    return `
      <section class="card" data-testid="connect">
        <h2>${t("connectTitle")}</h2>
        <p class="muted">${t("connectIntro")}</p>
        ${controls()}
        <details ${app.manual ? "open" : ""}><summary>${t("manual")}</summary>
        <div class="snippets">
          ${snippets({ listen: s.listen, model: s.model, configDir: s.configDir }).map((snip) => `
            <article class="snippet">
              <header><strong>${escape(snip.title)}</strong><span class="muted">${escape(snip.note)}</span>
                <button data-copy="${escape(snip.id)}">${t("copy")}</button></header>
              <pre><code data-code="${escape(snip.id)}">${escape(snip.code)}</code></pre>
            </article>`).join("")}
        </div></details>
      </section>`;
  }

  const AGENTS = [["claude", "Claude Code"], ["codex", "Codex"], ["opencode", "OpenCode"], ["gemini", "Gemini CLI"]];
  const num = (n) => (n == null ? "–" : n >= 1e6 ? `${(n / 1e6).toFixed(2)}M` : n >= 1e3 ? `${(n / 1e3).toFixed(1)}k` : String(n));

  function agentsCard(st) {
    const routes = st.agent_routes ?? {};
    return `<section class="card" data-testid="agents"><div class="card-head"><h2>${t("agents")}</h2><span class="hint mono">${escape(t("agentsHint"))}</span></div>
      <div class="agents">${AGENTS.map(([id, name]) => {
        const route = routes[id];
        const wired = app.clients[id];
        return `<div class="agent" data-agent="${id}"><span class="dot ${wired ? "on" : ""}"></span><strong>${name}</strong>
          <code class="route ${route ? "" : "none"}">${escape(route ?? t("notBound"))}</code></div>`;
      }).join("")}</div></section>`;
  }

  function oauthPresentation(p) {
    if (p.auth !== "oauth") return null;
    const o = p.oauth ?? {};
    const status = typeof o.status === "string" ? o.status : o.configured ? "valid" : "missing";
    const provider = safeOAuthProvider(o.provider);
    const plan = safePlan(o.plan);
    const hasRefresh = Boolean(o.has_refresh_token);
    const exp = relativeExpiry(o.expires_at_unix_s);
    const statusMeta = {
      valid: { dot: "on", cls: "ok", label: t("oauthStatusValid") },
      expiring_soon: { dot: "warn", cls: "amber", label: t("oauthStatusExpiring") },
      refresh_required: { dot: "warn", cls: "amber", label: t("oauthStatusRefreshRequired") },
      expired: { dot: "err", cls: "warn", label: t("oauthStatusExpired") },
      missing: { dot: "", cls: "warn", label: t("oauthStatusMissing") },
    }[status] ?? { dot: "", cls: "", label: status };
    const metaParts = [];
    if (exp) {
      metaParts.push(escape(exp.state === "future" ? t("oauthExpiresIn", { time: exp.label }) : t("oauthExpiredAgo", { time: exp.label })));
    }
    metaParts.push(escape(hasRefresh ? t("oauthAutoRefresh") : t("oauthManualReimport")));
    let cmdHint = "";
    if (status === "expired" || status === "expiring_soon" || status === "refresh_required") {
      const cmd = hasRefresh
        ? `magpie-rust auth refresh ${p.name}`
        : `magpie-rust auth import ${provider ?? "codex"}`;
      cmdHint = `<code>${escape(cmd)}</code>`;
    }
    return { status, provider, plan, hasRefresh, statusMeta, metaParts, cmdHint };
  }

  function channelLabel(method) {
    const key = CHANNEL_KEYS[method];
    return key ? t(key) : method ? String(method) : null;
  }

  function cooldownBadges(st) {
    const now = Date.now();
    return (st.cooldowns ?? []).map((cd) => {
      const until = Number(cd.until_unix_ms);
      if (!Number.isFinite(until) || until <= now) return "";
      const seconds = Math.ceil((until - now) / 1000);
      return `<span class="tag warn cooldown" data-testid="cooldown">${t("cooldown")} · ${escape(cd.key || cd.provider)} · <time data-until="${until}">${countdown(seconds)}</time></span>`;
    }).join("");
  }

  function updateCooldowns() {
    const now = Date.now();
    for (const timer of root.querySelectorAll(".cooldown time")) {
      const seconds = Math.ceil((Number(timer.dataset.until) - now) / 1000);
      if (seconds <= 0) timer.parentElement.remove();
      else timer.textContent = countdown(seconds);
    }
  }

  function poolCard(st) {
    const providers = st.providers ?? [];
    const providerMap = new Map(providers.map((p) => [p.name, p]));
    const used = st.usage_ledger?.by_provider ?? {};
    const current = st.current_upstream ?? "";
    const hasAnyOAuth = providers.some((p) => p.auth === "oauth");
    const rows = providers.map((p) => {
      const u = used[p.name] ?? {};
      const live = p.enabled && current.startsWith(p.base_url);
      const configured = Boolean(p.api_key_configured || p.oauth?.configured);
      const oa = oauthPresentation(p);
      const dotClass = !p.enabled ? "" : oa ? oa.statusMeta.dot : configured ? "on" : "";
      const oauthBadge = oa
        ? `<span class="tag">${escape(oa.provider ? `OAuth · ${oa.provider}` : "OAuth")}</span>${oa.plan ? `<span class="tag">${escape(oa.plan)}</span>` : ""}<span class="tag ${oa.statusMeta.cls}" data-testid="oauth-status">${escape(oa.statusMeta.label)}</span>`
        : "";
      const state = !p.enabled
        ? `<span class="tag off">${t("providerOff")}</span>`
        : !configured
          ? `<span class="tag warn">${t("keyNone")}</span>`
          : live
            ? `<span class="tag live">${t("current")}</span>`
            : "";
      const metaLine = oa
        ? `<div class="provider-meta" data-testid="oauth-meta"><span>${oa.metaParts.join(" · ")}</span>${oa.cmdHint}</div>`
        : "";
      return `<div class="provider ${p.enabled ? "" : "disabled"}" data-testid="provider">
        <div class="provider-top"><span class="dot ${dotClass}"></span>
          <strong class="mono">${escape(p.name)}</strong><span class="muted mono small">${escape(p.protocol)}</span>${oauthBadge}${state}
          <span class="muted mono small push">${escape(num(u.requests ?? 0))} ${t("attempts")}${u.status_429 || u.status_503 ? ` · <b class="bad">${escape(u.status_429 ?? 0)}×429 ${escape(u.status_503 ?? 0)}×503</b>` : ""}</span></div>
        ${metaLine}</div>`;
    }).join("");
    const groups = (st.groups ?? []).map((g) => {
      const hasOAuthTarget = g.targets.some((x) => providerMap.get(x.provider)?.auth === "oauth");
      const hasApiTarget = g.targets.some((x) => {
        const prov = providerMap.get(x.provider);
        return prov && prov.auth !== "oauth";
      });
      const isHybrid = hasOAuthTarget && hasApiTarget;
      return `<div class="group" data-testid="group"><div class="group-head"><code>group/${escape(g.name)}</code><span class="tag">${escape(g.strategy)}</span>${isHybrid ? `<span class="tag hybrid" data-testid="hybrid-badge">${escape(t("hybridFailover"))}</span>` : ""}</div>
      <ol class="chain">${g.targets.map((x, i) => {
        const prov = providerMap.get(x.provider);
        const isSub = prov?.auth === "oauth";
        const isExpired = isSub && prov?.oauth?.status === "expired";
        const roleTag = isHybrid
          ? `<span class="role ${isSub ? "sub" : "api"}">${escape(isSub ? t("roleSub") : t("roleApi"))}</span>`
          : "";
        return `<li class="${i === 0 ? "first" : ""}${isExpired ? " is-expired" : ""}"><code>${roleTag}${escape(x.spec)}</code></li>`;
      }).join("")}</ol></div>`;
    }).join("");
    const events = (st.failovers ?? []).slice(-3).reverse().map((e) => `<li><span class="mono muted">${escape(clock(e.time_unix_ms))}</span> <code>${escape(e.reason)}</code> <span class="mono">${escape(String(e.from ?? "").replace(/^https?:\/\//, ""))} → ${escape(String(e.to ?? "").replace(/^https?:\/\//, ""))}</span></li>`).join("");
    return `<section class="card" data-testid="routes"><div class="card-head"><h2>${t("providers")}</h2>${hasAnyOAuth ? `<span class="tag ok">${escape(t("oauthZeroPii"))}</span>` : ""}<span class="tag ${st.failover_count ? "live" : ""}">${t("failovers")} · ${escape(st.failover_count ?? 0)}</span></div>
      <div class="cooldowns">${cooldownBadges(st)}</div>
      <div class="providers">${rows || servers(st.upstreams)}</div>
      ${groups ? `<h3 class="sub">${t("groupsTitle")} <span class="muted">· ${t("groupsHint")}</span></h3><div class="groups">${groups}</div>` : ""}
      ${events ? `<ul class="events">${events}</ul>` : ""}</section>`;
  }

  function profilesCard(st) {
    const list = st.profiles ?? [];
    if (!list.length) return "";
    return `<section class="card" data-testid="profiles"><div class="card-head"><h2>${t("profilesTitle")}</h2><code class="hint">magpie-rust use &lt;profile&gt;</code></div>
      <div class="profiles">${list.map((p) => `<div class="profile ${p.active ? "on" : ""}"><div><strong class="mono">${escape(p.name)}</strong>${p.active ? `<span class="tag live">${t("active")}</span>` : ""}</div>
        <span class="muted mono small">${Object.entries(p.agent_routes).map(([a, r]) => `${escape(a)} → ${escape(r)}`).join(" · ")}</span></div>`).join("")}</div></section>`;
  }

  function alertsBanner(st) {
    const alerts = st.alerts ?? [];
    if (!alerts.length) return "";
    return `<div class="quota-alerts" data-testid="quota-alerts" role="status">${alerts.map((a) => `
      <div class="quota-alert ${a.severity === "critical" ? "critical" : "warning"}" data-severity="${escape(a.severity)}">
        <span>${escape(a.message)}</span>
        <span class="mono">${a.used_percent != null ? `${Number(a.used_percent).toFixed(1)}%` : ""}</span>
      </div>`).join("")}</div>`;
  }

  function cost(b) {
    if (b.priced === false || b.unpriced_requests) {
      return (b.cost_usd ? usd(b.cost_usd) + " + " : "") + t("unpriced");
    }
    return usd(b.cost_usd ?? 0);
  }

  function quotaCard(st) {
    const l = st.usage_ledger;
    if (!l) return "";
    const win = app.quotaWindow;
    const tot = (win !== "all" && st.usage_windows?.[win]) ? st.usage_windows[win] : (l.totals ?? {});
    const cacheRead = tot.cache_read_tokens ?? 0;
    const cacheWrite = tot.cache_write_tokens ?? 0;
    const hitPct = tot.cache_hit_rate_pct ?? (tot.input_tokens ? Math.min(100, Math.round((cacheRead / tot.input_tokens) * 1000) / 10) : 0);
    const savedUsd = tot.cache_saved_usd ?? l.cache?.saved_usd ?? 0;
    const burn = st.burn_rate ?? {};
    const attempts = tot.upstream_attempts ?? tot.requests ?? 0;
    const requests = tot.client_requests ?? Math.max(0, attempts - (tot.failovers ?? 0));
    const count = (n, key) => `${num(n)} ${n === 1 && app.locale === "en" ? t(key).slice(0, -1) : t(key)}`;
    const observed = burn.observed_seconds ?? (burn.window_minutes ?? 0) * 60;
    const showRate = burn.samples == null || burn.samples >= 2 || observed >= 60;
    const rate = burn.unpriced_requests && !burn.usd_per_hour
      ? t("unpriced")
      : usd(burn.usd_per_hour ?? 0) + "/h" + (burn.unpriced_requests ? " + " + t("unpriced") : "");
    const dimMap = app.quotaDim === "model"
      ? (l.by_model ?? {})
      : app.quotaDim === "client"
        ? (l.by_client ?? {})
        : (l.by_provider ?? {});
    const by = Object.entries(dimMap).sort((a, b) => ((b[1].input_tokens ?? 0) + (b[1].output_tokens ?? 0)) - ((a[1].input_tokens ?? 0) + (a[1].output_tokens ?? 0)));
    const max = Math.max(1, ...by.map(([, b]) => (b.input_tokens ?? 0) + (b.output_tokens ?? 0)));
    const winTabs = [["today", "windowToday"], ["7d", "window7d"], ["all", "windowAll"]]
      .map(([w, key]) => `<button class="seg-btn ${win === w ? "on" : ""}" data-quota-window="${w}">${t(key)}</button>`).join("");
    const dimTabs = [["provider", "dimProvider"], ["model", "dimModel"], ["client", "dimClient"]]
      .map(([d, key]) => `<button class="seg-btn ${app.quotaDim === d ? "on" : ""}" data-quota-dim="${d}">${t(key)}</button>`).join("");
    return `<section class="card" data-testid="quota">
      <div class="card-head">
        <h2>${t("quotaTitle")}</h2>
        <div class="seg" role="group">${winTabs}</div>
        <button class="small-btn" data-action="export-csv">${t("exportCsv")}</button>
      </div>
      <p class="small muted">${t("costNote")}</p>
      <div class="kpis kpis-6">
        <div><span class="label">${t("spendUsd")}</span><strong>${escape(cost(tot))}</strong><span class="muted small">${count(requests, "clientRequests")} · ${count(attempts, "attempts")}</span></div>
        <div><span class="label">${t("tokensIn")}</span><strong>${escape(num(tot.input_tokens ?? 0))}</strong><span class="muted mono small">rd ${escape(num(cacheRead))} · wr ${escape(num(cacheWrite))}</span></div>
        <div><span class="label">${t("tokensOut")}</span><strong>${escape(num(tot.output_tokens ?? 0))}</strong><span class="muted mono small">${t("rateLimits")}: <b class="${tot.status_429 || tot.status_503 ? "bad" : ""}">${escape(tot.status_429 ?? 0)}/${escape(tot.status_503 ?? 0)}</b></span></div>
        <div><span class="label">${t("cacheSaved")}</span><strong class="good">${escape(usd(savedUsd))}</strong><span class="muted mono small">${escape(t("cacheHit", { pct: Number(hitPct).toFixed(1) }))}</span></div>
        <div><span class="label">${t("burnRate")} · ${t("observed")} ${countdown(observed)}</span><strong>${showRate ? escape(rate) : "—"}</strong><span class="muted mono small">${showRate ? Number(burn.tokens_per_minute ?? 0).toFixed(0) + " tok/min" : "—"}</span></div>
      </div>
      <div class="dim-bar"><div class="seg" role="group">${dimTabs}</div><code class="hint">magpie-rust quota --today --by-model --by-client</code></div>
      <div class="usage" data-testid="usage-breakdown">${by.length ? by.map(([name, b]) => {
        const sum = (b.input_tokens ?? 0) + (b.output_tokens ?? 0);
        return `<div class="usage-row"><span class="mono" title="${escape(name)}">${escape(name)}</span><div class="meter thin"><span class="blue" style="width:${percent(sum, max)}%"></span></div><span class="mono muted small">${num(sum)} · ${escape(cost(b))}</span></div>`;
      }).join("") : `<p class="muted small">${t("noRequests")}</p>`}</div></section>`;
  }

  function quotaWindowsCard(st) {
    const uq = (st.upstream_quotas ?? []).filter((q) => q.ok);
    const rl = st.rate_limits ?? [];
    if (!uq.length && !rl.length) return "";
    const rows = [
      ...uq.map((q) => {
        const p = Math.min(100, Math.round(q.used_percent ?? 0));
        const cls = p >= 90 ? "full" : p >= 80 ? "warn" : "";
        return `<div class="budget" data-testid="quota-window">
          <div class="budget-head"><span class="mono">${escape(q.provider)}/${escape(q.group)}</span>
            <span class="mono">${Number(q.used_percent ?? 0).toFixed(1)}%${q.remaining != null ? ` · ${q.remaining.toFixed(2)} ${escape(q.unit ?? "")}` : ""}</span></div>
          <div class="meter" role="progressbar" aria-valuenow="${p}" aria-valuemin="0" aria-valuemax="100"><span class="${cls}" style="width:${p}%"></span></div></div>`;
      }),
      ...rl.map((w) => {
        const p = Math.min(100, Math.round(w.used_percent ?? 0));
        const cls = p >= 90 ? "full" : p >= 80 ? "warn" : "";
        const reset = w.reset_in_seconds != null ? ` · ${t("resetsIn", { time: countdown(w.reset_in_seconds) })}` : "";
        return `<div class="budget" data-testid="quota-window">
          <div class="budget-head"><span class="mono">${escape(w.provider)} · ${escape(w.window)}</span>
            <span class="mono">${w.used_percent != null ? `${Number(w.used_percent).toFixed(1)}%` : "–"}${reset}</span></div>
          <div class="meter" role="progressbar" aria-valuenow="${p}" aria-valuemin="0" aria-valuemax="100"><span class="${cls}" style="width:${p}%"></span></div></div>`;
      }),
    ].join("");
    return `<section class="card" data-testid="quota-windows"><div class="card-head"><h2>${t("quotaWindowsTitle")}</h2><span class="hint mono">80% / 90%</span></div><div class="tasks">${rows}</div></section>`;
  }

  function dashboard() {
    const st = app.status;
    if (!app.gateway.running || !st) return `<section class="card empty" data-testid="not-running"><p>${t("gatewayNotRunning")}</p></section>${connect()}`;
    const up = st.upstream ?? {};
    const upText = up.reachable === true ? t("reachable") : up.reachable === false ? t("unreachable") : t("unknown");
    const lat = st.latency ?? {};
    const gateText = st.gate === "paused" ? t("gatePaused") : st.gate === "active" ? t("gateActive") : t("gateOpen");
    const tiles = `
      <div class="tiles">
        <div class="tile" data-testid="upstream"><span class="label">${t("upstream")}</span>
          <strong class="${up.reachable === false ? "bad" : up.reachable ? "good" : ""}">${upText}</strong>
          <span class="muted mono">${escape(st.current_upstream ?? st.config.upstream)}</span>
          <span class="muted">${escape(up.reachable ? t("connectTime", { ms: up.connect_ms }) : errorText(up.error ?? ""))}</span></div>
        <div class="tile" data-testid="latency"><span class="label">${t("latency")}</span>
          <strong>${escape(lat.samples ? t("latencyValue", { p50: ms(lat.p50_ms), p99: ms(lat.p99_ms) }) : "–")}</strong>
          <span class="muted">${escape(lat.samples ? `${lat.samples} ${t("requests")}` : t("noSamples"))}</span></div>
        <div class="tile" data-testid="gate"><span class="label">${t("gate")}</span><strong class="${st.gate === "paused" ? "bad" : st.gate === "active" ? "good" : ""}">${gateText}</strong>
          <span class="muted mono">${t("uptime")} ${uptime(st.uptime_s)}</span></div>
        <div class="tile"><span class="label">${t("profilesTitle")}</span><strong class="mono">${escape(st.active_profile ?? "–")}</strong>
          <span class="muted mono">magpie-rust${st.version ? ` ${escape(st.version)}` : ""} · ${escape(st.config.listen)}</span></div>
      </div>`;
    const tasks = st.tasks.length
      ? st.tasks.map((task) => {
          const bar = (b, label, fmt) => {
            const p = percent(b.used, b.limit);
            return `<div class="budget"><div class="budget-head"><span>${label}</span><span class="mono">${fmt(b.used)} / ${fmt(b.limit)} · ${t("remaining", { n: fmt(b.remaining) })}</span></div>
              <div class="meter" role="progressbar" aria-valuenow="${p}" aria-valuemin="0" aria-valuemax="100"><span class="${p >= 100 ? "full" : p >= 80 ? "warn" : ""}" style="width:${p}%"></span></div></div>`;
          };
          return `<article class="task" data-testid="task"><h3 class="mono">${escape(task.id)}</h3>
            ${bar(task.requests, t("requests"), (n) => String(n))}${bar(task.input_bytes, t("inputBytes"), bytes)}</article>`;
        }).join("")
      : `<p class="muted">${t("noTasks")}</p>`;
    const recentList = (st.recent_requests ?? []).slice().reverse().filter((r) => {
      if (!app.errorsOnly) return true;
      return r.blocked || r.status >= 400 || (r.flags ?? []).includes("incomplete_stream");
    });
    const rows = recentList.map((r) => {
      const target = r.provider ? (r.routed_model ? `${r.provider}/${r.routed_model}` : r.provider) : r.path;
      const routeText = r.request_model && r.request_model !== r.routed_model && r.request_model !== target ? `${r.request_model} → ${target}` : target;
      const timing = r.ttfb_ms != null && Math.abs((r.duration_ms ?? 0) - r.ttfb_ms) >= 1
        ? `${ms(r.ttfb_ms)} / ${ms(r.duration_ms)}`
        : ms(r.duration_ms);
      const tokText = (r.input_tokens || r.output_tokens || r.cache_read_tokens)
        ? `${num(r.input_tokens ?? 0)}/${num(r.output_tokens ?? 0)}${r.cache_read_tokens ? ` (${num(r.cache_read_tokens)}c)` : ""}`
        : "–";
      const flags = (r.flags ?? []).map((f) => `<span class="tag ${f.includes("blocked") || f === "incomplete_stream" ? "warn" : "live"}">${escape(f)}</span>`).join(" ");
      const resultHtml = r.blocked
        ? `<span class="reason">${escape(t("blocked", { reason: r.reason }))}</span>${flags ? ` ${flags}` : ""}`
        : r.status >= 400
          ? `<span class="reason bad">${escape(r.reason || r.status)}</span> ${flags}`
          : (flags || `<span class="muted">${t("forwarded")}</span>`);
      return `
      <tr class="${r.blocked ? "blocked" : ""}" data-testid="request-row">
        <td class="mono">${escape(clock(r.time_unix_ms))}</td>
        <td>${escape(r.client ?? r.method)}</td>
        <td class="mono path" title="${escape(routeText)}">${escape(routeText)}</td>
        <td class="mono">${escape(r.status)}</td>
        <td class="mono">${escape(timing)}</td>
        <td class="mono">${escape(tokText)}</td>
        <td class="mono">${escape(r.priced === false || r.cost_usd ? cost(r) : "–")}</td>
        <td>${resultHtml}</td></tr>`;
    }).join("");
    return `${alertsBanner(st)}${tiles}${agentsCard(st)}
      <div class="split">${poolCard(st)}<div class="stack">${quotaCard(st)}${quotaWindowsCard(st)}${profilesCard(st)}</div></div>
      <div class="split wide-right">
        <section class="card"><h2>${t("tasks")}</h2><div class="tasks">${tasks}</div></section>
        <section class="card" data-testid="recent-requests"><div class="card-head"><h2>${t("recent")}</h2>
          <label class="toggle-inline small muted"><input type="checkbox" data-action="errors-only" ${app.errorsOnly ? "checked" : ""}> ${t("errorsOnly")}</label></div>
        ${rows ? `<div class="scroll"><table><thead><tr><th>${t("colTime")} · ${t("localTime")}</th><th>${t("colClient")}</th><th>${t("colRoute")}</th><th>${t("colStatus")}</th><th>${t("colDuration")}</th><th>${t("colTokens")}</th><th>${t("colCost")}</th><th>${t("colResult")}</th></tr></thead><tbody>${rows}</tbody></table></div>` : `<p class="muted">${t("noRequests")}</p>`}
        </section></div>
      ${controls()}`;
  }

  function updateBanner() {
    const u = app.update;
    if (!u || !u.update_available || !u.latest_version || app.updateDismissed) return "";
    if (u.skipped_version === u.latest_version || u.dismissed_version === u.latest_version) return "";
    const ch = channelLabel(u.install_method);
    return `
      <div class="notice update-banner" role="status" data-testid="update-banner">
        <div class="update-banner-copy">
          ${ch ? `<span class="tag live">${escape(ch)}</span>` : ""}
          <span>${escape(t("updateBanner", { latest: u.latest_version, current: u.current_version }))}</span>
        </div>
        <div class="update-actions">
          <button class="primary" data-update-action="open">${t("updateOpenRelease")}</button>
          <button data-update-action="skip" data-version="${escape(u.latest_version)}">${escape(t("updateSkip", { version: u.latest_version }))}</button>
          <button data-update-action="dismiss" data-version="${escape(u.latest_version)}">${t("updateDismiss")}</button>
        </div>
      </div>`;
  }

  function updatesCard() {
    const u = app.update;
    const current = u?.current_version || app.setup?.appVersion || app.status?.version || "–";
    const autoOn = u ? u.auto_check !== false : true;
    const ch = channelLabel(u?.install_method);
    let statusLine = "";
    if (app.updateChecking) {
      statusLine = `<span class="muted">${t("checkingUpdates")}</span>`;
    } else if (u) {
      if (u.status === "update_available" && u.latest_version) {
        statusLine = `<span class="ok">${escape(t("updateBanner", { latest: u.latest_version, current }))}</span>`;
      } else if (u.status === "offline") {
        statusLine = `<span class="muted">${t("updateOffline")}</span>`;
      } else if (u.status === "rate_limited") {
        statusLine = `<span class="muted">${t("updateRateLimited")}</span>`;
      } else if (u.status === "disabled") {
        statusLine = `<span class="muted">${t("updateDisabled")}</span>`;
      } else {
        statusLine = `<span class="muted">${escape(t("updateUpToDate", { current }))}</span>`;
      }
    }
    return `
      <section class="card" data-testid="updates">
        <div class="card-head">
          <h2>${t("updatesTitle")}</h2>
          <span class="hint mono">${t("currentVersion")}: v${escape(current)}</span>
        </div>
        <p class="muted">${t("updatesIntro")}</p>
        ${ch ? `<div class="update-channel-row" data-testid="update-channel"><span class="muted">${t("updateChannel")}:</span><span class="tag live">${escape(ch)}</span><span class="muted mono small">magpie-rust update</span></div>` : ""}
        <div class="update-row">
          <button data-action="check-update" ${app.updateChecking ? "disabled" : ""}>${app.updateChecking ? t("checkingUpdates") : t("checkUpdates")}</button>
          ${u?.update_available ? `<button class="primary" data-update-action="open">${t("updateOpenRelease")}</button>` : ""}
          ${u?.skipped_version ? `<button data-update-action="clear-skip">${t("updateClearSkip")} (v${escape(u.skipped_version)})</button>` : ""}
          ${statusLine}
        </div>
        ${u?.upgrade_command ? `<div class="small muted">${t("updateCommandLabel")}</div><pre class="update-cmd"><code data-code="upgrade-cmd">${escape(u.upgrade_command)}</code><button data-copy="upgrade-cmd">${t("copy")}</button></pre>` : ""}
        <label class="toggle-line">
          <input type="checkbox" data-action="toggle-auto-update" ${autoOn ? "checked" : ""}>
          <span>${t("autoCheckUpdates")}</span>
        </label>
        <p class="muted small">${t("updateConfigPreserved")}</p>
      </section>`;
  }

  function settings() {
    const values = app.setup?.settings ?? {};
    return `
      <section class="card" data-testid="settings">
        <h2>${t("settingsTitle")}</h2><p class="muted">${t("settingsIntro")}</p>
        <form data-form="settings" class="grid-form">
          <div class="route-fields">
            <label>${t("upstreamUrl")}<input required type="url" name="upstream" value="${escape(app.setup.upstream)}"></label>
            ${["anthropic", "openai"].map(id => `<label>${id === "openai" ? "OpenAI" : "Anthropic"} · ${t("optional")}<input type="url" name="${id}-upstream" value="${escape(app.setup.routes?.[id+"-upstream"])}"></label>`).join("")}
            <label>${t("fallback")}<input name="fallback" value="${escape(app.setup.routes?.fallback)}"></label>
            <span class="muted">${t("trust")}</span>
          </div>
          ${SETTINGS.map(([name, label, def]) => `<label>${t(label)}<input name="${name}" type="number" min="0" step="1" value="${escape(values[name] ?? def)}"></label>`).join("")}
          <button class="primary" type="submit">${t("saveSettings")}</button>
        </form>
        <div class="settings-actions">
          <button data-wire="doctor">${t("doctor")}</button>
        </div>
        ${diagnosis()}
      </section>${updatesCard()}`;
  }

  function render() {
    document.documentElement.lang = app.locale;
    document.title = t("appName");
    const body = !app.setup?.configured ? wizard() : app.tab === "setup" ? connect() : app.tab === "settings" ? settings() : dashboard();
    const noticeKind = app.notice?.kind === "error" ? "error" : app.notice?.kind === "ok" ? "ok" : "";
    const notice = app.notice ? `<div class="notice ${noticeKind}" role="status">${escape(app.notice.kind === "error" ? t("errorPrefix", { message: errorText(app.notice.text) }) : app.notice.text)}</div>` : "";
    root.innerHTML = `${header()}<main>${updateBanner()}${notice}${body}</main>`;
  }

  async function runUpdateCheck(manual = false) {
    if (app.updateChecking) return;
    app.updateChecking = true;
    if (manual) render();
    try {
      app.update = await bridge.invoke("check_update", { manual });
      if (manual) app.updateDismissed = false;
    } catch {
      if (manual) {
        app.update = {
          ...(app.update ?? {}),
          current_version: app.setup?.appVersion || app.status?.version || "",
          update_available: false,
          status: "offline",
        };
      }
    }
    app.updateChecking = false;
    render();
  }

  async function refresh() {
    try {
      if (app.setup?.configured && app.tab !== "settings") {
        app.clients = (await bridge.invoke("wiring", {action:"clients",client:"all"})).clients;
      }
      app.gateway = await bridge.invoke("gateway_state");
      app.status = app.gateway.running ? await bridge.invoke("gateway_status") : null;
      if (app.gateway.error) app.notice = { kind: "error", text: app.gateway.error };
    } catch (err) {
      app.notice = { kind: "error", text: err.message ?? err };
    }
    render();
  }

  root.addEventListener("click", async (event) => {
    const target = event.target.closest("button");
    if (!target) return;
    if (target.dataset.wire) {
      const action = target.dataset.wire;
      const form = root.querySelector('[data-form="settings"]');
      if (form && !form.reportValidity()) return;
      const draft = form ? Object.fromEntries(new FormData(form)) : null;
      app.busy = true;
      app.notice = null;
      target.disabled = true;
      try {
        const result = await bridge.invoke("wiring", {action, client:target.dataset.client ?? "all", routes:draft});
        Object.assign(app.clients, result.clients);
        if (action === "doctor") app.diagnostics = result;
      } catch (err) {
        app.notice = {kind:"error", text:err.message ?? err};
      }
      app.busy = false;
      render();
      if (draft) {
        for (const input of root.querySelectorAll("input[name]")) input.value = draft[input.name];
      }
    } else if (target.dataset.tab) {
      app.tab = target.dataset.tab;
      app.manual = false;
      app.diagnostics = null;
      app.notice = null;
      render();
    } else if (target.dataset.action === "toggle") {
      app.busy = true;
      render();
      try {
        app.gateway = await bridge.invoke(app.gateway.running ? "stop_gateway" : "start_gateway");
        app.notice = app.gateway.error ? { kind: "error", text: app.gateway.error } : null;
      } catch (err) {
        app.notice = { kind: "error", text: err.message ?? err };
      }
      app.busy = false;
      await refresh();
    } else if (target.dataset.action === "theme") {
      app.theme = isDarkTheme(app.theme) ? "light" : "dark";
      storage?.setItem?.(THEME_STORAGE_KEY, app.theme);
      applyTheme();
      render();
    } else if (target.dataset.action === "check-update") {
      await runUpdateCheck(true);
    } else if (target.dataset.updateAction) {
      const action = target.dataset.updateAction;
      if (action === "open" && app.update?.release_url) {
        try {
          await bridge.invoke("open_release_url", { url: app.update.release_url });
        } catch (err) {
          app.notice = { kind: "error", text: err.message ?? err };
          render();
        }
      } else if (action === "skip" && target.dataset.version) {
        try {
          app.update = await bridge.invoke("set_update_pref", { action: "skip", version: target.dataset.version });
          app.updateDismissed = true;
        } catch {
          app.updateDismissed = true;
        }
        render();
      } else if (action === "dismiss") {
        app.updateDismissed = true;
        if (target.dataset.version) {
          await bridge.invoke("set_update_pref", { action: "dismiss", version: target.dataset.version }).catch(() => {});
        }
        render();
      } else if (action === "clear-skip") {
        try {
          app.update = await bridge.invoke("set_update_pref", { action: "clear_skip" });
          app.updateDismissed = false;
        } catch {}
        render();
      }
    } else if (target.dataset.quotaWindow) {
      app.quotaWindow = target.dataset.quotaWindow;
      render();
    } else if (target.dataset.quotaDim) {
      app.quotaDim = target.dataset.quotaDim;
      render();
    } else if (target.dataset.action === "export-csv") {
      let csvText = null;
      try {
        csvText = await bridge.invoke("gateway_quota", { window: app.quotaWindow, format: "csv" });
      } catch {}
      const built = buildQuotaCsv(app.status, app.quotaWindow);
      const finalCsv = csvText || built.csv;
      const rowCount = Math.max(0, finalCsv.trim().split("\n").length - 1);
      if (typeof Blob !== "undefined" && typeof URL !== "undefined" && typeof URL.createObjectURL === "function" && !/jsdom/i.test(globalThis.navigator?.userAgent ?? "")) {
        const blob = new Blob([finalCsv], { type: "text/csv;charset=utf-8" });
        const url = URL.createObjectURL(blob);
        const a = document.createElement("a");
        a.href = url;
        a.download = `magpie-rust-quota-${app.quotaWindow}.csv`;
        document.body.appendChild(a);
        a.click();
        a.remove();
        setTimeout(() => URL.revokeObjectURL(url), 1000);
      }
      app.lastExportedCsv = finalCsv;
      app.notice = { kind: "ok", text: t("exportedCsv", { rows: rowCount }) };
      render();
    } else if (target.dataset.copy) {
      const codeEl = [...root.querySelectorAll("[data-code]")].find((el) => el.dataset.code === target.dataset.copy);
      const code = codeEl?.textContent ?? "";
      await globalThis.navigator?.clipboard?.writeText(code).catch(() => {});
      target.textContent = t("copied");
    }
  });

  root.addEventListener("toggle", event => {
    if (event.target.matches("details") && event.target.isConnected) app.manual = event.target.open;
  }, true);
  root.addEventListener("change", async (event) => {
    if (event.target.dataset.action === "locale") {
      app.locale = event.target.value;
      saveLocale(app.locale, storage);
      if (app.notice?.kind === "ok") app.notice = null;
      render();
    } else if (event.target.dataset.action === "errors-only") {
      app.errorsOnly = Boolean(event.target.checked);
      render();
    } else if (event.target.dataset.action === "toggle-auto-update") {
      const enabled = Boolean(event.target.checked);
      try {
        app.update = await bridge.invoke("set_update_pref", { action: "set_auto", enabled });
      } catch (err) {
        app.notice = { kind: "error", text: err.message ?? err };
      }
      render();
    }
  });

  root.addEventListener("submit", async (event) => {
    event.preventDefault();
    const form = event.target;
    const data = Object.fromEntries(new FormData(form));
    try {
      if (form.dataset.form === "setup") {
        const result = await bridge.invoke("save_setup", { setup: data });
        app.setup = await bridge.invoke("load_setup");
        app.tab = "setup";
        app.notice = { kind: "ok", text: t("saved", { path: result.path }) };
      } else {
        const settings = Object.fromEntries(SETTINGS.map(([k]) => [k, Number(data[k])]));
        const routes = Object.fromEntries(Object.entries(data).filter(([k]) => !(k in settings)));
        await bridge.invoke("save_settings", { settings, routes });
        app.diagnostics = null;
        app.setup = await bridge.invoke("load_setup");
        app.notice = { kind: "ok", text: t("restartToApply") };
      }
    } catch (err) {
      app.notice = { kind: "error", text: err.message ?? err };
    }
    render();
  });

  app.start = async () => {
    try {
      app.setup = await bridge.invoke("load_setup");
    } catch (err) {
      app.notice = { kind: "error", text: err.message ?? err };
    }
    await refresh();
    if (autoCheckUpdates) {
      // Non-blocking background check using 24 h cache; never delays startup or gateway.
      void runUpdateCheck(false);
    }
    app.cooldownTimer = setInterval(updateCooldowns, 1000);
    if (pollMs) app.timer = setInterval(() => {
      if (app.setup?.configured && app.tab !== "settings" && !app.busy && !app.manual) refresh();
    }, pollMs);
  };
  app.stop = () => {
    clearInterval(app.cooldownTimer);
    clearInterval(app.timer);
  };
  app.render = render;
  app.refresh = refresh;
  app.checkUpdate = runUpdateCheck;
  return app;
}

if (typeof window !== "undefined" && document.getElementById("app") && !globalThis.__MAGPIE_RUST_NO_AUTOSTART__) {
  const params = new URLSearchParams(location.search);
  const app = createApp(document.getElementById("app"), {
    languages: params.get("lang") ? [params.get("lang")] : undefined,
    storage: params.get("lang") ? null : globalThis.localStorage,
    pollMs: params.has("static") ? 0 : 1000,
    autoCheckUpdates: !params.has("static"),
  });
  if (params.get("tab")) app.tab = params.get("tab");
  app.start();
}
