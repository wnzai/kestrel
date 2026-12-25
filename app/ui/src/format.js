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
