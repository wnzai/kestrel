"""Writes restrained light/dark hero SVGs (assets/hero.svg and assets/hero-dark.svg)
showing a real Magpie-Rust Desktop dashboard excerpt: current upstream, client wiring,
task budgets, and Pause/Stop control.

Run: python3 scripts/brand/hero.py
"""
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
def mark_body(name):
    """Inner drawing of an assets/brand mark (256-unit tile), without the <svg>/<title> wrapper."""
    svg = (ROOT / "assets/brand" / name).read_text()
    return svg[svg.index("<rect"):svg.rindex("</svg>")].strip()

THEMES = {
    "hero.svg": dict(
        mark="mark.svg",
        bg="#FBF7F1",
        panel="#FFFFFF",
        soft="#F4EFE6",
        line="#E4DACB",
        text="#1C2733",
        muted="#55606B",
        accent="#C4521F",
        accent_text="#FFFFFF",
        ok="#1A7F37",
        ok_bg="#ECF8EF",
        ok_line="#B4DFBF",
        warn="#B87A14",
        err="#B42318",
        err_bg="#FDECEC",
        track="#E9E2D7",
    ),
    "hero-dark.svg": dict(
        mark="mark-dark.svg",
        bg="#0F1620",
        panel="#17212C",
        soft="#121B25",
        line="#2C3A49",
        text="#F5E6CF",
        muted="#A9B4BF",
        accent="#EE8A4E",
        accent_text="#0F1620",
        ok="#3FB950",
        ok_bg="#13261A",
        ok_line="#285838",
        warn="#D49B35",
        err="#FF7B72",
        err_bg="#2B1618",
        track="#23303E",
    ),
}

FONT = "ui-sans-serif, system-ui, -apple-system, 'Segoe UI', Helvetica, Arial, sans-serif"
MONO = "ui-monospace, SFMono-Regular, Menlo, Consolas, monospace"


def render(t):
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1440 810" width="1440" height="810" role="img" aria-labelledby="title desc">
  <title id="title">Magpie-Rust Desktop v0.8.1 dashboard excerpt</title>
  <desc id="desc">Real Magpie-Rust Desktop interface excerpt showing current upstream status, reversible Claude Code, Codex and OpenCode wiring, per-task budgets, blocked duplicate and over-budget requests, and the Stop/Pause gateway button.</desc>
  <rect width="1440" height="810" fill="{t['bg']}"/>

  <!-- Outer Desktop window frame -->
  <rect x="56" y="44" width="1328" height="722" rx="20" fill="{t['panel']}" stroke="{t['line']}" stroke-width="1.5"/>

  <!-- Top bar -->
  <g transform="translate(88 68) scale(0.140625)">
{mark_body(t['mark'])}
  </g>
  <g font-family="{FONT}">
    <text x="138" y="93" font-size="22" font-weight="700" fill="{t['text']}">Magpie-Rust Desktop</text>
    <rect x="380" y="68" width="116" height="36" rx="8" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="438" y="91" font-size="16" font-weight="600" text-anchor="middle" fill="{t['text']}">Dashboard</text>
    <text x="522" y="91" font-size="16" fill="{t['muted']}">Connect clients</text>
    <text x="672" y="91" font-size="16" fill="{t['muted']}">Settings</text>

    <rect x="860" y="68" width="268" height="36" rx="18" fill="{t['ok_bg']}" stroke="{t['ok_line']}" stroke-width="1.5"/>
    <text x="994" y="91" font-size="15" font-weight="600" text-anchor="middle" fill="{t['ok']}" font-family="{MONO}">Running on 127.0.0.1:8787</text>

    <rect x="1144" y="67" width="142" height="38" rx="10" fill="{t['accent']}"/>
    <text x="1215" y="91" font-size="16" font-weight="700" text-anchor="middle" fill="{t['accent_text']}">Stop gateway</text>

    <rect x="1298" y="68" width="58" height="36" rx="8" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="1327" y="91" font-size="14" font-weight="600" text-anchor="middle" fill="{t['muted']}">EN</text>
  </g>
  <line x1="56" y1="124" x2="1384" y2="124" stroke="{t['line']}" stroke-width="1"/>

  <!-- Row 1: Upstream + Latency + Uptime -->
  <g font-family="{FONT}">
    <rect x="88" y="148" width="440" height="126" rx="14" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="112" y="178" font-size="13" font-weight="600" fill="{t['muted']}" letter-spacing="0.8">UPSTREAM</text>
    <text x="112" y="212" font-size="24" font-weight="700" fill="{t['ok']}">Reachable</text>
    <text x="112" y="240" font-size="16" fill="{t['text']}" font-family="{MONO}">https://api.anthropic.com/</text>
    <text x="112" y="262" font-size="14" fill="{t['muted']}">connect 18.4 ms · failover ready</text>

    <rect x="548" y="148" width="390" height="126" rx="14" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="572" y="178" font-size="13" font-weight="600" fill="{t['muted']}" letter-spacing="0.8">REVERSIBLE CLIENT WIRING</text>
    <text x="572" y="210" font-size="16" font-weight="600" fill="{t['text']}">Claude Code <tspan fill="{t['ok']}" font-weight="500">Connected</tspan></text>
    <text x="572" y="236" font-size="16" font-weight="600" fill="{t['text']}">Codex <tspan fill="{t['ok']}" font-weight="500">Connected</tspan></text>
    <text x="572" y="262" font-size="16" font-weight="600" fill="{t['text']}">OpenCode <tspan fill="{t['muted']}" font-weight="400">Not connected · one-click Connect</tspan></text>

    <rect x="958" y="148" width="394" height="126" rx="14" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="982" y="178" font-size="13" font-weight="600" fill="{t['muted']}" letter-spacing="0.8">GATEWAY CONTROL</text>
    <text x="982" y="212" font-size="22" font-weight="700" fill="{t['text']}">Active · Pause anytime</text>
    <text x="982" y="240" font-size="15" fill="{t['muted']}" font-family="{MONO}">magpie-rust 0.8.1 · 127.0.0.1:8787</text>
    <text x="982" y="262" font-size="14" fill="{t['muted']}">Desktop tray or paired LAN phone</text>
  </g>

  <!-- Row 2: Task budgets -->
  <rect x="88" y="298" width="1264" height="196" rx="14" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
  <g font-family="{FONT}">
    <text x="112" y="330" font-size="18" font-weight="700" fill="{t['text']}">Task budgets</text>
    <text x="1328" y="330" font-size="14" text-anchor="end" fill="{t['muted']}">Local mock status data · per-task request &amp; input-byte caps</text>

    <!-- Card 1 -->
    <rect x="112" y="350" width="392" height="122" rx="12" fill="{t['panel']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="132" y="380" font-size="17" font-weight="700" fill="{t['text']}" font-family="{MONO}">refactor-42</text>
    <text x="484" y="380" font-size="14" text-anchor="end" fill="{t['muted']}" font-family="{MONO}">29 / 32 · 3 left</text>
    <rect x="132" y="394" width="352" height="8" rx="4" fill="{t['track']}"/>
    <rect x="132" y="394" width="318" height="8" rx="4" fill="{t['warn']}"/>
    <text x="132" y="432" font-size="14" fill="{t['muted']}" font-family="{MONO}">input bytes: 3.0 MiB / 8.0 MiB</text>
    <rect x="132" y="444" width="352" height="6" rx="3" fill="{t['track']}"/>
    <rect x="132" y="444" width="132" height="6" rx="3" fill="{t['muted']}"/>

    <!-- Card 2 -->
    <rect x="524" y="350" width="392" height="122" rx="12" fill="{t['panel']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="544" y="380" font-size="17" font-weight="700" fill="{t['text']}" font-family="{MONO}">docs-pass</text>
    <text x="896" y="380" font-size="14" text-anchor="end" fill="{t['muted']}" font-family="{MONO}">9 / 32 · 23 left</text>
    <rect x="544" y="394" width="352" height="8" rx="4" fill="{t['track']}"/>
    <rect x="544" y="394" width="99" height="8" rx="4" fill="{t['ok']}"/>
    <text x="544" y="432" font-size="14" fill="{t['muted']}" font-family="{MONO}">input bytes: 898 KiB / 8.0 MiB</text>
    <rect x="544" y="444" width="352" height="6" rx="3" fill="{t['track']}"/>
    <rect x="544" y="444" width="42" height="6" rx="3" fill="{t['muted']}"/>

    <!-- Card 3 -->
    <rect x="936" y="350" width="392" height="122" rx="12" fill="{t['panel']}" stroke="{t['line']}" stroke-width="1"/>
    <text x="956" y="380" font-size="17" font-weight="700" fill="{t['text']}" font-family="{MONO}">loop-test</text>
    <text x="1308" y="380" font-size="14" text-anchor="end" fill="{t['err']}" font-family="{MONO}">32 / 32 · 0 left</text>
    <rect x="956" y="394" width="352" height="8" rx="4" fill="{t['track']}"/>
    <rect x="956" y="394" width="352" height="8" rx="4" fill="{t['err']}"/>
    <text x="956" y="432" font-size="14" fill="{t['muted']}" font-family="{MONO}">input bytes: 2.0 MiB / 8.0 MiB</text>
    <rect x="956" y="444" width="352" height="6" rx="3" fill="{t['track']}"/>
    <rect x="956" y="444" width="88" height="6" rx="3" fill="{t['muted']}"/>
  </g>

  <!-- Row 3: Recent requests -->
  <rect x="88" y="518" width="1264" height="218" rx="14" fill="{t['soft']}" stroke="{t['line']}" stroke-width="1"/>
  <g font-family="{FONT}">
    <text x="112" y="550" font-size="18" font-weight="700" fill="{t['text']}">Recent requests</text>
  </g>
  <g font-family="{MONO}" font-size="15">
    <text x="112" y="582" fill="{t['muted']}">TIME</text>
    <text x="236" y="582" fill="{t['muted']}">PATH</text>
    <text x="580" y="582" fill="{t['muted']}">STATUS</text>
    <text x="720" y="582" fill="{t['muted']}">DURATION</text>
    <text x="890" y="582" fill="{t['muted']}">RESULT</text>
    <line x1="112" y1="594" x2="1328" y2="594" stroke="{t['line']}" stroke-width="1"/>

    <text x="112" y="624" fill="{t['text']}">09:29:59</text>
    <text x="236" y="624" fill="{t['text']}">POST /v1/messages</text>
    <text x="580" y="624" fill="{t['ok']}" font-weight="700">200</text>
    <text x="720" y="624" fill="{t['muted']}">2310 ms</text>
    <text x="890" y="624" fill="{t['text']}">forwarded</text>

    <rect x="104" y="638" width="1232" height="38" rx="8" fill="{t['err_bg']}"/>
    <text x="112" y="662" fill="{t['err']}">09:29:57</text>
    <text x="236" y="662" fill="{t['err']}">POST /v1/messages</text>
    <text x="580" y="662" fill="{t['err']}" font-weight="700">400</text>
    <text x="720" y="662" fill="{t['err']}">180 µs</text>
    <text x="890" y="662" fill="{t['err']}" font-weight="700">blocked: duplicate_request</text>

    <rect x="104" y="684" width="1232" height="38" rx="8" fill="{t['err_bg']}"/>
    <text x="112" y="708" fill="{t['err']}">09:29:55</text>
    <text x="236" y="708" fill="{t['err']}">POST /v1/chat/completions</text>
    <text x="580" y="708" fill="{t['err']}" font-weight="700">400</text>
    <text x="720" y="708" fill="{t['err']}">210 µs</text>
    <text x="890" y="708" fill="{t['err']}" font-weight="700">blocked: task_requests_exceeded</text>
  </g>
</svg>
'''


for name, theme in THEMES.items():
    (ROOT / "assets" / name).write_text(render(theme))
    print("wrote assets/" + name)
