//! Lightweight built-in local observability dashboard (`GET /dashboard`).
//! Pure HTML/CSS/JS — zero external assets, Apple-clean palette (#FFFFFF / #F8FAFC / #0A0A0A / #0B0B0E).

pub const DASHBOARD_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Magpie-Rust · Live Observability</title>
<style>
:root{--bg:#F8FAFC;--panel:#FFFFFF;--panel2:#F8FAFC;--line:#E5E7EB;--text:#0A0A0A;--muted:#6B7280;--ink:#0A0A0A;--ink-fg:#FFFFFF;--blue:#2563EB;--blue-bg:#EFF6FF;--ok:#059669;--ok-bg:#ECFDF5;--warn:#D97706;--warn-bg:#FFFBEB;--err:#DC2626;--err-bg:#FEF2F2;--track:#EEF0F3;--mono:"SF Mono",ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;color-scheme:light}
@media (prefers-color-scheme:dark){:root{--bg:#0B0B0E;--panel:#141419;--panel2:#18181E;--line:rgba(255,255,255,.09);--text:#F1F5F9;--muted:#94A3B8;--ink:#F1F5F9;--ink-fg:#0B0B0E;--blue:#60A5FA;--blue-bg:rgba(96,165,250,.14);--ok:#34D399;--ok-bg:rgba(52,211,153,.14);--warn:#FBBF24;--warn-bg:rgba(251,191,36,.14);--err:#F87171;--err-bg:rgba(248,113,113,.14);--track:rgba(255,255,255,.08);color-scheme:dark}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--text);font:14px/1.5 -apple-system,BlinkMacSystemFont,"SF Pro Text",Inter,sans-serif;-webkit-font-smoothing:antialiased}
header{position:sticky;top:0;z-index:2;display:flex;flex-wrap:wrap;align-items:center;gap:.75rem;padding:.75rem 1.4rem;background:var(--panel);border-bottom:1px solid var(--line)}
.brand{font-weight:700;letter-spacing:-.02em;font-size:1rem}.pill{font:600 .74rem var(--mono);padding:.22rem .65rem;border-radius:999px;background:var(--ok-bg);color:var(--ok)}
.seg{display:inline-flex;padding:.18rem;border-radius:999px;background:var(--track);gap:.15rem}
.seg button{border:0;background:transparent;color:var(--muted);padding:.25rem .7rem;border-radius:999px;cursor:pointer;font-weight:600;font-size:.8rem}
.seg button.on{background:var(--panel);color:var(--text)}
.btn{border:1px solid var(--line);background:var(--panel);color:var(--text);padding:.3rem .8rem;border-radius:999px;cursor:pointer;font-weight:600;font-size:.8rem;text-decoration:none}
.btn.primary{background:var(--ink);color:var(--ink-fg);border-color:var(--ink)}
.right{margin-left:auto;display:flex;align-items:center;gap:.5rem;flex-wrap:wrap}
main{max-width:82rem;margin:0 auto;padding:1.2rem 1.4rem 2rem;display:grid;gap:1rem}
.alerts{display:grid;gap:.45rem}.alert{padding:.65rem .9rem;border-radius:12px;font-weight:600;font-size:.84rem;display:flex;justify-content:space-between;gap:.75rem}
.alert.warning{background:var(--warn-bg);color:var(--warn)}.alert.critical{background:var(--err-bg);color:var(--err)}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(12rem,1fr));gap:.75rem}
.kpi{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:.9rem 1rem}
.kpi .label{font-size:.72rem;font-weight:600;color:var(--muted);text-transform:uppercase;letter-spacing:.03em}
.kpi .val{font-size:1.35rem;font-weight:700;font-variant-numeric:tabular-nums;margin-top:.15rem}
.kpi .sub{font-size:.76rem;color:var(--muted);font-family:var(--mono);margin-top:.1rem}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,26rem),1fr));gap:1rem}
.card{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:1rem 1.1rem;min-width:0}
.card h2{margin:0 0 .7rem;font-size:.92rem;font-weight:680;display:flex;justify-content:space-between;align-items:center}
.bar-row{display:grid;grid-template-columns:minmax(7rem,10rem) 1fr auto;align-items:center;gap:.65rem;font-size:.8rem;margin:.45rem 0}
.meter{height:7px;background:var(--track);border-radius:999px;overflow:hidden}
.meter>span{display:block;height:100%;background:var(--blue);border-radius:999px}.meter>span.ok{background:var(--ok)}.meter>span.warn{background:var(--warn)}.meter>span.err{background:var(--err)}
.mono{font-family:var(--mono)}.muted{color:var(--muted)}.small{font-size:.75rem}
.scroll{overflow-x:auto}table{width:100%;border-collapse:collapse;font-size:.78rem}
th,td{padding:.42rem .5rem;border-bottom:1px solid var(--line);text-align:left;white-space:nowrap}
th{font-size:.7rem;color:var(--muted);font-weight:600}tr.err td{color:var(--err);background:var(--err-bg)}
.tag{display:inline-block;padding:.08rem .42rem;border-radius:999px;font:600 .68rem var(--mono);background:var(--track);color:var(--muted);margin-right:.2rem}
.tag.warn{background:var(--warn-bg);color:var(--warn)}.tag.err{background:var(--err-bg);color:var(--err)}.tag.blue{background:var(--blue-bg);color:var(--blue)}
</style>
</head>
<body>
<header>
  <span class="brand">Magpie-Rust</span>
  <span class="pill" id="live-pill">LIVE</span>
  <div class="seg" id="win-seg">
    <button data-win="today" class="on">Today</button>
    <button data-win="7d">7d</button>
    <button data-win="30d">30d</button>
    <button data-win="all">All</button>
  </div>
  <div class="right">
    <label class="small muted"><input type="checkbox" id="err-only"> Errors only</label>
    <a class="btn primary" id="csv-link" href="/api/quota?window=today&format=csv" download="magpie-rust-quota.csv">Export CSV</a>
  </div>
</header>
<main>
  <div class="alerts" id="alerts"></div>
  <section class="kpis" id="kpis"></section>
  <div class="grid">
    <section class="card"><h2><span>By Model</span><span class="small muted mono" id="model-sub"></span></h2><div id="by-model"></div></section>
    <section class="card"><h2><span>By Client</span><span class="small muted mono" id="client-sub"></span></h2><div id="by-client"></div></section>
  </div>
  <section class="card"><h2><span>Upstream Quotas &amp; Rate-Limit Windows</span><span class="small muted mono">80% warn / 90% critical</span></h2><div id="windows"></div></section>
  <section class="card"><h2><span>Live Request Stream</span><span class="small muted mono" id="stream-state">SSE</span></h2>
    <div class="scroll"><table><thead><tr><th>Time</th><th>Client</th><th>Route</th><th>Status</th><th>TTFB / Total</th><th>Tokens (In / Out / Cache)</th><th>Cost</th><th>Flags</th></tr></thead><tbody id="trace-body"></tbody></table></div>
  </section>
</main>
<script>
let win="today",errOnly=false,traces=[];
const $=id=>document.getElementById(id);
const esc=s=>String(s??"").replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const fmtTok=n=>n>=1e6?(n/1e6).toFixed(2)+"M":n>=1e3?(n/1e3).toFixed(1)+"k":String(n||0);
const fmtUsd=v=>!v?"$0.0000":v<0.01?"$"+v.toFixed(6):v<1?"$"+v.toFixed(4):"$"+v.toFixed(2);
const fmtSec=s=>s==null?"":s>=3600?Math.floor(s/3600)+"h "+Math.floor((s%3600)/60)+"m":s>=60?Math.floor(s/60)+"m "+(s%60)+"s":s+"s";
const fmtTime=ms=>{const d=new Date(ms);return[d.getHours(),d.getMinutes(),d.getSeconds()].map(x=>String(x).padStart(2,"0")).join(":")};
function renderBars(el,map){
  const entries=Object.entries(map||{}).sort((a,b)=>(b[1].input_tokens+b[1].output_tokens)-(a[1].input_tokens+a[1].output_tokens));
  if(!entries.length){el.innerHTML='<p class="muted small">No traffic recorded in this window.</p>';return;}
  const max=Math.max(1,...entries.map(([,b])=>b.input_tokens+b.output_tokens));
  el.innerHTML=entries.map(([name,b])=>{
    const tot=b.input_tokens+b.output_tokens,pct=Math.round((tot/max)*100);
    return `<div class="bar-row"><span class="mono" title="${esc(name)}">${esc(name)}</span><div class="meter"><span style="width:${pct}%"></span></div><span class="mono small muted">${fmtTok(tot)} · ${fmtUsd(b.cost_usd)}</span></div>`;
  }).join("");
}
function renderTraces(){
  const list=(errOnly?traces.filter(r=>r.status>=400||r.blocked||(r.flags||[]).includes("incomplete_stream")):traces).slice().reverse().slice(0,80);
  $("trace-body").innerHTML=list.length?list.map(r=>{
    const isErr=r.status>=400||r.blocked||(r.flags||[]).includes("incomplete_stream");
    const target=r.provider?(r.routed_model?`${r.provider}/${r.routed_model}`:r.provider):r.path;
    const route=r.request_model&&r.request_model!==r.routed_model?`${r.request_model} -> ${target}`:target;
    const flags=(r.flags||[]).map(f=>`<span class="tag ${f.includes("blocked")||f==="incomplete_stream"?"err":f==="failover"?"warn":"blue"}">${esc(f)}</span>`).join("");
    return `<tr class="${isErr?"err":""}"><td class="mono">${fmtTime(r.time_unix_ms)}</td><td>${esc(r.client||r.agent||"Generic")}</td><td class="mono">${esc(route)}${r.account?` <span class="muted">(${esc(r.account)})</span>`:""}</td><td class="mono">${r.status}</td><td class="mono">${r.ttfb_ms!=null?Math.round(r.ttfb_ms)+"ms / ":""}${Math.round(r.duration_ms||0)}ms</td><td class="mono">${fmtTok(r.input_tokens)} / ${fmtTok(r.output_tokens)} / ${fmtTok(r.cache_read_tokens)}</td><td class="mono">${fmtUsd(r.cost_usd)}</td><td>${flags||(r.reason?`<span class="tag err">${esc(r.reason)}</span>`:'<span class="muted">ok</span>')}</td></tr>`;
  }).join(""):'<tr><td colspan="8" class="muted">No requests yet.</td></tr>';
}
async function load(){
  $("csv-link").href=`/api/quota?window=${encodeURIComponent(win)}&format=csv`;
  const r=await fetch(`/api/quota?window=${encodeURIComponent(win)}&offline=false`);
  if(!r.ok)return;
  const q=await r.json();
  const t=q.totals||{},c=q.cache||{},b=q.burn_rate||{};
  $("alerts").innerHTML=(q.alerts||[]).map(a=>`<div class="alert ${esc(a.severity)}"><span>${esc(a.message)}</span><span class="mono">${a.used_percent.toFixed(1)}%</span></div>`).join("");
  $("kpis").innerHTML=[
    ["Spend ("+win+")",fmtUsd(t.cost_usd),`${t.requests||0} req · ${t.errors||0} err · ${t.status_429||0}×429`],
    ["Tokens (In / Out)",`${fmtTok(t.input_tokens)} / ${fmtTok(t.output_tokens)}`,`cache rd ${fmtTok(t.cache_read_tokens)} · wr ${fmtTok(t.cache_write_tokens)}`],
    ["Cache Savings",fmtUsd(c.saved_usd||t.cache_saved_usd),`hit rate ${(c.hit_rate_pct||0).toFixed(1)}%`],
    ["Burn Rate (60m)",`${fmtUsd(b.usd_per_hour)}/hr`,`${(b.tokens_per_minute||0).toFixed(1)} tok/min${b.estimated_daily_limit_eta_seconds!=null?" · ETA "+fmtSec(b.estimated_daily_limit_eta_seconds):""}`],
  ].map(([l,v,s])=>`<div class="kpi"><div class="label">${esc(l)}</div><div class="val">${esc(v)}</div><div class="sub">${esc(s)}</div></div>`).join("");
  renderBars($("by-model"),q.by_model);
  renderBars($("by-client"),q.by_client);
  const wRows=[];
  for(const uq of(q.upstream_quotas||[])){
    if(!uq.ok)continue;
    const pct=uq.used_percent||0,cls=pct>=90?"err":pct>=80?"warn":"ok";
    wRows.push(`<div class="bar-row"><span class="mono">${esc(uq.provider)}/${esc(uq.group)}</span><div class="meter"><span class="${cls}" style="width:${Math.min(100,pct)}%"></span></div><span class="mono small">${pct.toFixed(1)}% (${uq.remaining!=null?uq.remaining.toFixed(2):"-"} ${esc(uq.unit||"")} left)</span></div>`);
  }
  for(const rl of(q.rate_limits||[])){
    const pct=rl.used_percent||0,cls=pct>=90?"err":pct>=80?"warn":"ok";
    wRows.push(`<div class="bar-row"><span class="mono">${esc(rl.provider)} · ${esc(rl.window)}</span><div class="meter"><span class="${cls}" style="width:${Math.min(100,pct)}%"></span></div><span class="mono small">${pct.toFixed(1)}%${rl.reset_in_seconds!=null?" · resets "+fmtSec(rl.reset_in_seconds):""}</span></div>`);
  }
  $("windows").innerHTML=wRows.length?wRows.join(""):'<p class="muted small">No upstream quota groups or rate-limit headers captured yet.</p>';
}
function connectSse(){
  const es=new EventSource("/api/events?stream=true&limit=50");
  es.addEventListener("request",ev=>{
    try{
      const row=JSON.parse(ev.data);
      const idx=traces.findIndex(x=>x.seq===row.seq);
      if(idx>=0)traces[idx]=row;else{traces.push(row);if(traces.length>200)traces.shift();}
      renderTraces();
    }catch{}
  });
  es.onopen=()=>{$("stream-state").textContent="SSE connected";};
  es.onerror=()=>{$("stream-state").textContent="reconnecting…";};
}
$("win-seg").addEventListener("click",e=>{
  const b=e.target.closest("button[data-win]");if(!b)return;
  win=b.dataset.win;
  for(const x of $("win-seg").querySelectorAll("button"))x.classList.toggle("on",x===b);
  load();
});
$("err-only").addEventListener("change",e=>{errOnly=e.target.checked;renderTraces();});
load();setInterval(load,2500);connectSse();
</script>
</body>
</html>
"##;
