//! Lightweight built-in local observability dashboard (`GET /dashboard`).
//! Pure HTML/CSS/JS — zero external assets, Apple-clean palette (#FFFFFF / #F8FAFC / #0A0A0A / #0B0B0E).

pub const DASHBOARD_HTML: &str = r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Magpie-Rust · Live Observability</title>
<style>
:root{--bg:#F8FAFC;--panel:#FFFFFF;--panel2:#F8FAFC;--line:#E5E7EB;--text:#0A0A0A;--muted:#475569;--ink:#0A0A0A;--ink-fg:#FFFFFF;--blue:#1D4ED8;--blue-bg:#EFF6FF;--ok:#047857;--ok-bg:#ECFDF5;--warn:#B45309;--warn-bg:#FFFBEB;--err:#B91C1C;--err-bg:#FEF2F2;--track:#EEF0F3;--mono:"SF Mono",ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;color-scheme:light}
:root[data-theme="dark"]{--bg:#0B0B0E;--panel:#14141A;--panel2:#18181E;--line:rgba(255,255,255,.09);--text:#F1F5F9;--muted:#94A3B8;--ink:#F1F5F9;--ink-fg:#0B0B0E;--blue:#60A5FA;--blue-bg:rgba(96,165,250,.14);--ok:#34D399;--ok-bg:rgba(52,211,153,.14);--warn:#FBBF24;--warn-bg:rgba(251,191,36,.14);--err:#FCA5A5;--err-bg:rgba(248,113,113,.14);--track:rgba(255,255,255,.08);color-scheme:dark}
@media (prefers-color-scheme:dark){:root:not([data-theme]){--bg:#0B0B0E;--panel:#14141A;--panel2:#18181E;--line:rgba(255,255,255,.09);--text:#F1F5F9;--muted:#94A3B8;--ink:#F1F5F9;--ink-fg:#0B0B0E;--blue:#60A5FA;--blue-bg:rgba(96,165,250,.14);--ok:#34D399;--ok-bg:rgba(52,211,153,.14);--warn:#FBBF24;--warn-bg:rgba(251,191,36,.14);--err:#FCA5A5;--err-bg:rgba(248,113,113,.14);--track:rgba(255,255,255,.08);color-scheme:dark}}
*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--text);font:14px/1.5 -apple-system,BlinkMacSystemFont,"SF Pro Text",Inter,sans-serif;-webkit-font-smoothing:antialiased}
header{position:sticky;top:0;z-index:2;display:flex;flex-wrap:wrap;align-items:center;gap:.75rem;padding:.75rem 1.4rem;background:var(--panel);border-bottom:1px solid var(--line)}
.brand{font-weight:700;letter-spacing:-.02em;font-size:1rem}.pill{font:600 .74rem var(--mono);padding:.22rem .65rem;border-radius:999px;background:var(--ok-bg);color:var(--ok)}
.seg{display:inline-flex;padding:.18rem;border-radius:999px;background:var(--track);gap:.15rem}
.seg button{border:0;background:transparent;color:var(--muted);padding:.25rem .7rem;border-radius:999px;cursor:pointer;font-weight:600;font-size:.8rem}
.seg button.on{background:var(--panel);color:var(--text)}
.btn{border:1px solid var(--line);background:var(--panel);color:var(--text);padding:.3rem .8rem;border-radius:999px;cursor:pointer;font-weight:600;font-size:.8rem;text-decoration:none}
.btn.primary{background:var(--ink);color:var(--ink-fg);border-color:var(--ink)}
.right{margin-left:auto;display:flex;align-items:center;gap:.5rem;flex-wrap:wrap}
main{max-width:82rem;margin:0 auto;padding:1.2rem 1.4rem 2rem;display:grid;grid-template-columns:minmax(0,1fr);gap:1rem}
.alerts{display:grid;gap:.45rem}.alert{padding:.65rem .9rem;border-radius:12px;font-weight:600;font-size:.84rem;display:flex;justify-content:space-between;gap:.75rem}
.alert.warning{background:var(--warn-bg);color:var(--warn)}.alert.critical{background:var(--err-bg);color:var(--err)}
.alert>.mono{flex:none;white-space:nowrap}
.kpis{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,12rem),1fr));gap:.75rem}
.kpi{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:.9rem 1rem}
.kpi .label{font-size:.72rem;font-weight:600;color:var(--muted);text-transform:uppercase;letter-spacing:.03em}
.kpi .val{font-size:1.35rem;font-weight:700;font-variant-numeric:tabular-nums;margin-top:.15rem}
.kpi .sub{font-size:.76rem;color:var(--muted);font-family:var(--mono);margin-top:.1rem}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(min(100%,26rem),1fr));gap:1rem}
.card{background:var(--panel);border:1px solid var(--line);border-radius:14px;padding:1rem 1.1rem;min-width:0}
.card h2{margin:0 0 .7rem;font-size:.92rem;font-weight:680;display:flex;justify-content:space-between;align-items:center}
.bar-row{display:grid;grid-template-columns:minmax(0,10rem) minmax(0,1fr) auto;align-items:center;gap:.65rem;font-size:.8rem;margin:.45rem 0}
.meter{height:7px;background:var(--track);border-radius:999px;overflow:hidden}
.meter>span{display:block;height:100%;background:var(--blue);border-radius:999px}.meter>span.ok{background:var(--ok)}.meter>span.warn{background:var(--warn)}.meter>span.err{background:var(--err)}
.mono{font-family:var(--mono)}.muted{color:var(--muted)}.small{font-size:.75rem}
.scroll{overflow-x:auto}table{width:100%;border-collapse:collapse;font-size:.78rem}
th,td{padding:.42rem .5rem;border-bottom:1px solid var(--line);text-align:left;white-space:nowrap}
th{font-size:.7rem;color:var(--muted);font-weight:600}tr.err td{color:var(--err);background:var(--err-bg)}
.tag{display:inline-block;padding:.08rem .42rem;border-radius:999px;font:600 .68rem var(--mono);background:var(--track);color:var(--muted);margin-right:.2rem}
.tag.warn{background:var(--warn-bg);color:var(--warn)}.tag.err{background:var(--err-bg);color:var(--err)}.tag.blue{background:var(--blue-bg);color:var(--blue)}
.bar-row>span{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.card h2{gap:.5rem;flex-wrap:wrap}.alerts,.alert,.kpi{min-width:0;overflow-wrap:anywhere}
#cooldowns{display:flex;gap:.5rem;flex-wrap:wrap}
#cooldowns:empty,#alerts:empty{display:none}
.cooldown{display:flex;align-items:center;gap:.65rem;max-width:100%;padding:.45rem .75rem;background:var(--warn-bg);color:var(--warn);border-radius:10px;font-weight:600}
.cooldown .mono{min-width:0;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.cooldown time{flex:none;font-variant-numeric:tabular-nums}
@media(max-width:600px){
 header{position:static;padding:.75rem;gap:.55rem}.right{margin:0;gap:.45rem}
 main{padding:.8rem .75rem}.card{padding:.85rem}
 .bar-row{grid-template-columns:minmax(0,1fr) auto;gap:.35rem .5rem;margin:.7rem 0}
 .bar-row .meter{grid-row:2;grid-column:1/-1}
 .bar-row>span:last-child{max-width:9rem}
}
</style>
</head>
<body>
<header>
  <span class="brand">Magpie-Rust</span>
  <span class="pill" id="live-pill">LIVE</span>
  <div class="seg" id="win-seg">
    <button data-win="today" class="on" data-label="today"></button>
    <button data-win="7d">7d</button>
    <button data-win="30d">30d</button>
    <button data-win="all" data-label="all"></button>
  </div>
  <div class="right">
    <button class="btn" id="theme" type="button"></button>
    <button class="btn" id="language" type="button"></button>
    <label class="small muted"><input type="checkbox" id="err-only"> <span data-label="errors"></span></label>
    <a class="btn primary" id="csv-link" href="/api/quota?window=today&format=csv" download="magpie-rust-quota.csv" data-label="export"></a>
  </div>
</header>
<main>
  <div class="alerts" id="alerts"></div>
  <div id="cooldowns"></div>
  <section class="kpis" id="kpis"></section>
  <div class="small muted" data-label="estimate"></div>
  <div class="grid">
    <section class="card"><h2><span data-label="model"></span><span class="small muted mono" id="model-sub"></span></h2><div id="by-model"></div></section>
    <section class="card"><h2><span data-label="client"></span><span class="small muted mono" id="client-sub"></span></h2><div id="by-client"></div></section>
  </div>
  <section class="card"><h2><span data-label="windows"></span><span class="small muted mono" data-label="thresholds"></span></h2><div id="windows"></div></section>
  <section class="card"><h2><span data-label="stream"></span><span class="small muted mono" id="stream-state">SSE</span></h2>
    <div class="scroll"><table><thead><tr><th data-label="local"></th><th data-label="clientCol"></th><th data-label="route"></th><th data-label="status"></th><th data-label="duration"></th><th data-label="tokens"></th><th data-label="cost"></th><th data-label="flags"></th></tr></thead><tbody id="trace-body"></tbody></table></div>
  </section>
</main>
<script>
let win="today",errOnly=false,traces=[],quota={},cooldowns=[],connected=false;
const $=id=>document.getElementById(id);
const labels={
  today:["Today","今天"],all:["All","全部"],errors:["Errors only","仅错误"],export:["Export CSV","导出 CSV"],
  model:["By Model","按模型"],client:["By Client","按客户端"],windows:["Upstream quotas and rate limits","上游配额与限流"],
  thresholds:["80% warning / 90% critical","80% 警告 / 90% 严重"],stream:["Live requests","实时请求"],
  local:["Local time","本地时间"],clientCol:["Client","客户端"],route:["Route","路由"],status:["Status","状态"],
  duration:["TTFB / Total","首字节 / 总耗时"],tokens:["Tokens (In / Out / Cache)","Token（输入 / 输出 / 缓存）"],
  cost:["Cost","费用"],flags:["Flags","标记"],empty:["No traffic in this window.","此时段暂无请求。"],
  noRequests:["No requests yet.","暂无请求。"],noLimits:["No quota or rate-limit data yet.","暂无配额或限流数据。"],
  spend:["Estimated cost","估算费用"],estimate:["Costs are estimates for reference only and may differ from actual billing.","费用仅供估算参考，不等同于实际账单扣款。"],
  unpriced:["Unpriced","未定价"],requests:["client requests","次客户端请求"],attempts:["upstream attempts","次上游尝试"],
  io:["Tokens (In / Out)","Token（输入 / 输出）"],cache:["Cache savings","缓存节省"],hit:["Hit rate","命中率"],
  burn:["Burn rate","消耗速率"],observed:["Observed","观察时长"],cooldown:["429 cooldown","429 冷却"],
  resets:["Resets in","重置倒计时"],left:["left","剩余"],connected:["SSE connected","SSE 已连接"],reconnecting:["Reconnecting…","正在重连…"],
  light:["Light","亮色"],dark:["Dark","暗色"],read:["Read","读取"],write:["Write","写入"]
};
const system=matchMedia("(prefers-color-scheme:dark)");
function stored(key){
  try{return localStorage.getItem("magpie.dashboard."+key)}catch{return null}
}
function save(key,value){
  try{localStorage.setItem("magpie.dashboard."+key,value)}catch{}
}
let zh=(stored("lang")||navigator.language).startsWith("zh");
const t=key=>labels[key][zh?1:0];
function theme(value){
  const dark=value?value==="dark":system.matches;
  document.documentElement.dataset.theme=dark?"dark":"light";
  $("theme").textContent=t(dark?"light":"dark");
}
function language(){
  document.documentElement.lang=zh?"zh-CN":"en";
  document.querySelectorAll("[data-label]").forEach(el=>el.textContent=t(el.dataset.label));
  $("language").textContent=zh?"English":"中文";
  theme(stored("theme"));
  renderQuota();
  renderTraces();
  renderCooldowns();
  $("stream-state").textContent=t(connected?"connected":"reconnecting");
}
$("theme").onclick=()=>{
  const value=document.documentElement.dataset.theme==="dark"?"light":"dark";
  save("theme",value);
  theme(value);
};
system.addEventListener("change",()=>theme(stored("theme")));
$("language").onclick=()=>{zh=!zh;save("lang",zh?"zh-CN":"en");language()};
const esc=s=>String(s??"").replace(/[&<>"']/g,c=>({"&":"&amp;","<":"&lt;",">":"&gt;",'"':"&quot;","'":"&#39;"}[c]));
const fmtTok=n=>!Number.isFinite(n)?"0":n>=1e6?(n/1e6).toFixed(2)+"M":n>=1e3?(n/1e3).toFixed(1)+"k":String(n||0);
const fmtUsd=v=>!Number.isFinite(v)||v<=0?"$0.0000":v<0.01?"$"+v.toFixed(6):v<1?"$"+v.toFixed(4):"$"+v.toFixed(2);
const cost=b=>b.priced===false||b.unpriced_requests
  ? (b.cost_usd?fmtUsd(b.cost_usd)+" + ":"")+t("unpriced")
  : fmtUsd(b.cost_usd);
const fmtSec=s=>s==null?"":s>=3600?Math.floor(s/3600)+"h "+Math.floor((s%3600)/60)+"m":s>=60?Math.floor(s/60)+"m "+(s%60)+"s":s+"s";
const fmtTime=ms=>{const d=new Date(ms);return[d.getHours(),d.getMinutes(),d.getSeconds()].map(x=>String(x).padStart(2,"0")).join(":")};
function renderBars(el,map){
  const entries=Object.entries(map||{}).sort((a,b)=>(b[1].input_tokens+b[1].output_tokens)-(a[1].input_tokens+a[1].output_tokens));
  if(!entries.length){el.innerHTML='<p class="muted small">'+t("empty")+'</p>';return;}
  const max=Math.max(1,...entries.map(([,b])=>b.input_tokens+b.output_tokens));
  el.innerHTML=entries.map(([name,b])=>{
    const tot=b.input_tokens+b.output_tokens,pct=Math.round((tot/max)*100);
    return `<div class="bar-row"><span class="mono" title="${esc(name)}">${esc(name)}</span><div class="meter"><span style="width:${pct}%"></span></div><span class="mono small muted">${fmtTok(tot)} · ${cost(b)}</span></div>`;
  }).join("");
}
function renderTraces(){
  const list=(errOnly?traces.filter(r=>r.status>=400||r.blocked||(r.flags||[]).includes("incomplete_stream")):traces).slice().reverse().slice(0,80);
  $("trace-body").innerHTML=list.length?list.map(r=>{
    const isErr=r.status>=400||r.blocked||(r.flags||[]).includes("incomplete_stream");
    const target=r.provider?(r.routed_model?`${r.provider}/${r.routed_model}`:r.provider):r.path;
    const route=r.request_model&&r.request_model!==r.routed_model&&r.request_model!==target?`${r.request_model} → ${target}`:target;
    const flags=(r.flags||[]).map(f=>`<span class="tag ${f.includes("blocked")||f==="incomplete_stream"?"err":f==="failover"?"warn":"blue"}">${esc(f)}</span>`).join("");
    const result=isErr?`<span class="tag err">${esc(r.reason||r.status)}</span>${flags}`:flags||'<span class="muted">ok</span>';
    return `<tr class="${isErr?"err":""}"><td class="mono">${fmtTime(r.time_unix_ms)}</td><td>${esc(r.client||r.agent||"Generic")}</td><td class="mono">${esc(route)}${r.account?` <span class="muted">(${esc(r.account)})</span>`:""}</td><td class="mono">${esc(r.status)}</td><td class="mono">${r.ttfb_ms!=null?Math.round(r.ttfb_ms)+"ms / ":""}${Math.round(r.duration_ms||0)}ms</td><td class="mono">${fmtTok(r.input_tokens)} / ${fmtTok(r.output_tokens)} / ${fmtTok(r.cache_read_tokens)}</td><td class="mono">${cost(r)}</td><td>${result}</td></tr>`;
  }).join(""):'<tr><td colspan="8" class="muted">'+t("noRequests")+'</td></tr>';
}
function renderCooldowns(){
  const now=Date.now();
  $("cooldowns").innerHTML=cooldowns.filter(cd=>cd.until_unix_ms>now).map(cd=>
    `<div class="cooldown"><span>${t("cooldown")}</span><span class="mono" title="${esc(cd.key)}">${esc(cd.key||cd.provider)}</span><time>${fmtSec(Math.ceil((cd.until_unix_ms-now)/1000))}</time></div>`
  ).join("");
}
async function loadStatus(){
  const response=await fetch("/api/status");
  if(!response.ok)return;
  const status=await response.json();
  cooldowns=(status.cooldowns||[]).map(cd=>({...cd,until_unix_ms:cd.until_unix_ms??Date.now()+1000*cd.remaining_seconds}));
  renderCooldowns();
}
async function load(){
  const selected=win;
  $("csv-link").href=`/api/quota?window=${encodeURIComponent(win)}&format=csv`;
  const r=await fetch(`/api/quota?window=${encodeURIComponent(win)}&offline=false`);
  if(!r.ok)return;
  const data=await r.json();
  if(win!==selected)return;
  quota=data;
  renderQuota();
}
function renderQuota(){
  const q=quota,tot=q.totals||{},c=q.cache||{},b=q.burn_rate||{};
  const attempts=tot.upstream_attempts??tot.requests??0;
  const requests=tot.client_requests??Math.max(0,attempts-(tot.failovers||0));
  const count=(n,key)=>n+" "+(n===1&&!zh?t(key).slice(0,-1):t(key));
  const rateAvailable=b.samples==null||b.samples>=2||b.observed_seconds>=60;
  const rateCost=b.unpriced_requests&&!b.usd_per_hour?t("unpriced"):fmtUsd(b.usd_per_hour)+"/hr"+(b.unpriced_requests?" + "+t("unpriced"):"");
  const observation=fmtSec(b.observed_seconds??(b.window_minutes||0)*60);
  $("alerts").innerHTML=(q.alerts||[]).map(a=>`<div class="alert ${esc(a.severity)}"><span>${esc(a.message)}</span><span class="mono">${Number(a.used_percent||0).toFixed(1)}%</span></div>`).join("");
  $("kpis").innerHTML=[
    [t("spend")+" · "+(labels[win]?t(win):win),cost(tot),`${count(requests,"requests")} · ${count(attempts,"attempts")}`],
    [t("io"),`${fmtTok(tot.input_tokens)} / ${fmtTok(tot.output_tokens)}`,`${t("read")} ${fmtTok(tot.cache_read_tokens)} · ${t("write")} ${fmtTok(tot.cache_write_tokens)}`],
    [t("cache"),fmtUsd(c.saved_usd||tot.cache_saved_usd),`${t("hit")} ${(c.hit_rate_pct||0).toFixed(1)}%`],
    [t("burn")+" · "+t("observed")+" "+observation,rateAvailable?rateCost:"—",rateAvailable?`${(b.tokens_per_minute||0).toFixed(1)} tok/min${b.estimated_daily_limit_eta_seconds!=null?" · ETA "+fmtSec(b.estimated_daily_limit_eta_seconds):""}`:"—"],
  ].map(([l,v,s])=>`<div class="kpi"><div class="label">${esc(l)}</div><div class="val">${esc(v)}</div><div class="sub">${esc(s)}</div></div>`).join("");
  renderBars($("by-model"),q.by_model);
  renderBars($("by-client"),q.by_client);
  const wRows=[];
  for(const uq of(q.upstream_quotas||[])){
    if(!uq.ok)continue;
    const pct=uq.used_percent||0,cls=pct>=90?"err":pct>=80?"warn":"ok";
    wRows.push(`<div class="bar-row"><span class="mono">${esc(uq.provider)}/${esc(uq.group)}</span><div class="meter"><span class="${cls}" style="width:${Math.min(100,pct)}%"></span></div><span class="mono small">${pct.toFixed(1)}% (${uq.remaining!=null?uq.remaining.toFixed(2):"-"} ${esc(uq.unit||"")} ${t("left")})</span></div>`);
  }
  for(const rl of(q.rate_limits||[])){
    const pct=rl.used_percent||0,cls=pct>=90?"err":pct>=80?"warn":"ok";
    wRows.push(`<div class="bar-row"><span class="mono">${esc(rl.provider)} · ${esc(rl.window)}</span><div class="meter"><span class="${cls}" style="width:${Math.min(100,pct)}%"></span></div><span class="mono small">${pct.toFixed(1)}%${rl.reset_in_seconds!=null?" · "+t("resets")+" "+fmtSec(rl.reset_in_seconds):""}</span></div>`);
  }
  $("windows").innerHTML=wRows.length?wRows.join(""):'<p class="muted small">'+t("noLimits")+'</p>';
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
  es.onopen=()=>{connected=true;$("stream-state").textContent=t("connected");};
  es.onerror=()=>{connected=false;$("stream-state").textContent=t("reconnecting");};
}
$("win-seg").addEventListener("click",e=>{
  const b=e.target.closest("button[data-win]");if(!b)return;
  win=b.dataset.win;
  for(const x of $("win-seg").querySelectorAll("button"))x.classList.toggle("on",x===b);
  load();
});
$("err-only").addEventListener("change",e=>{errOnly=e.target.checked;renderTraces();});
language();
function refresh(){Promise.allSettled([load(),loadStatus()])}
refresh();
setInterval(refresh,2500);
setInterval(renderCooldowns,1000);
connectSse();
</script>
</body>
</html>
"##;
