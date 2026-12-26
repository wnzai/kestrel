// Pure formatting helpers, shared by the UI and tests.

export function bytes(n) {
  if (n == null) return "–";
  const units = ["B", "KiB", "MiB", "GiB"];
  let value = n;
  let unit = 0;
  while (value >= 1024 && unit < units.length - 1) {
    value /= 1024;
    unit += 1;
  }
  return unit === 0 ? `${n} B` : `${value.toFixed(value >= 10 ? 0 : 1)} ${units[unit]}`;
}

export function ms(n) {
  if (n == null) return "–";
  return n < 1 ? `${Math.round(n * 1000)} µs` : `${n.toFixed(n < 10 ? 1 : 0)} ms`;
}

export function percent(used, limit) {
  if (!limit) return 0;
  return Math.min(100, Math.round((used / limit) * 100));
}

export function uptime(seconds) {
  if (!Number.isFinite(seconds)) return "—";
  const h = Math.floor(seconds / 3600);
  const m = Math.floor((seconds % 3600) / 60);
  const s = seconds % 60;
  return h ? `${h}h ${m}m` : m ? `${m}m ${s}s` : `${s}s`;
}

export function clock(unixMs) {
  const d = new Date(unixMs);
  return [d.getHours(), d.getMinutes(), d.getSeconds()].map((v) => String(v).padStart(2, "0")).join(":");
}

export function relativeExpiry(expiresAtUnixS, nowMs = Date.now()) {
  if (expiresAtUnixS == null || !Number.isFinite(Number(expiresAtUnixS))) return null;
  const diffS = Math.round(Number(expiresAtUnixS) - nowMs / 1000);
  const abs = Math.abs(diffS);
  let label;
  if (abs >= 86400) {
    const d = Math.floor(abs / 86400);
    const h = Math.floor((abs % 86400) / 3600);
    label = h ? `${d}d ${h}h` : `${d}d`;
  } else if (abs >= 3600) {
    const h = Math.floor(abs / 3600);
    const m = Math.floor((abs % 3600) / 60);
    label = m ? `${h}h ${m}m` : `${h}h`;
  } else if (abs >= 60) {
    label = `${Math.floor(abs / 60)}m`;
  } else {
    label = `${abs}s`;
  }
  return { state: diffS >= 0 ? "future" : "past", label };
}

export function usd(amount) {
  if (amount == null || !Number.isFinite(amount) || amount <= 0) return "$0.0000";
  if (amount < 0.01) return `$${amount.toFixed(6)}`;
  if (amount < 1) return `$${amount.toFixed(4)}`;
  return `$${amount.toFixed(2)}`;
}

export function countdown(seconds) {
  if (seconds == null || !Number.isFinite(seconds)) return "–";
  const s = Math.max(0, Math.floor(seconds));
  if (s >= 86400) return `${Math.floor(s / 86400)}d ${Math.floor((s % 86400) / 3600)}h`;
  if (s >= 3600) return `${Math.floor(s / 3600)}h ${Math.floor((s % 3600) / 60)}m`;
  if (s >= 60) return `${Math.floor(s / 60)}m ${s % 60}s`;
  return `${s}s`;
}

export function buildQuotaCsv(status, windowName = "all") {
  const ledger = status?.usage_ledger;
  const header = "window,dimension,name,requests,success,errors,status_429,status_503,failovers,input_tokens,output_tokens,cache_read_tokens,cache_write_tokens,cache_hit_rate_pct,cost_usd,cache_saved_usd";
  if (!ledger) return { csv: `${header}\n`, rows: 0 };
  const esc = (v) => {
    const s = String(v ?? "");
    return /[",\n\r]/.test(s) ? `"${s.replace(/"/g, '""')}"` : s;
  };
  const lines = [header];
  const push = (dim, name, b = {}) => {
    const inp = b.input_tokens ?? 0;
    const rd = b.cache_read_tokens ?? 0;
    const hit = inp > 0 ? Math.min(100, Math.round((rd / inp) * 1000) / 10) : 0;
    lines.push([
      windowName,
      esc(dim),
      esc(name),
      b.requests ?? 0,
      b.success ?? 0,
      b.errors ?? 0,
      b.status_429 ?? 0,
      b.status_503 ?? 0,
      b.failovers ?? 0,
      inp,
      b.output_tokens ?? 0,
      rd,
      b.cache_write_tokens ?? 0,
      hit.toFixed(1),
      (b.cost_usd ?? 0).toFixed(6),
      (b.cache_saved_usd ?? 0).toFixed(6),
    ].join(","));
  };
  const totals = windowName !== "all" && status?.usage_windows?.[windowName]
    ? status.usage_windows[windowName]
    : ledger.totals;
  push("totals", "all", totals);
  for (const [k, v] of Object.entries(ledger.by_provider ?? {})) push("provider", k, v);
  for (const [k, v] of Object.entries(ledger.by_model ?? {})) push("model", k, v);
  for (const [k, v] of Object.entries(ledger.by_client ?? {})) push("client", k, v);
  return { csv: `${lines.join("\n")}\n`, rows: lines.length - 1 };
}
