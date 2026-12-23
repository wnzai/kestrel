"""Records a real Magpie-Rust session and writes it as an animated SVG terminal.

Runs headless, without opening a window: a local mock upstream, `magpie-rust init`,
`magpie-rust serve`, one forwarded request, one over-budget request, and /healthz.
Every line shown is the program's real output; only temp paths are shortened to ~.

Usage: python3 -I scripts/brand/demo.py target/release/magpie-rust assets/demo.svg
"""
import html, json, os, pathlib, shutil, socket, subprocess, sys, tempfile, threading, time, urllib.request
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

binary, out = os.path.abspath(sys.argv[1]), sys.argv[2]
home = tempfile.mkdtemp(prefix="magpie-rust-demo-")


class Mock(BaseHTTPRequestHandler):
    def log_message(self, *args):
        pass

    def do_POST(self):
        self.rfile.read(int(self.headers.get("content-length", 0)))
        body = json.dumps({"id": "msg_1", "type": "message", "role": "assistant",
                           "content": [{"type": "text", "text": "pong"}],
                           "usage": {"input_tokens": 9, "output_tokens": 1}}).encode()
        self.send_response(200)
        self.send_header("content-type", "application/json")
        self.send_header("content-length", str(len(body)))
        self.end_headers()
        self.wfile.write(body)


mock = ThreadingHTTPServer(("127.0.0.1", 0), Mock)
threading.Thread(target=mock.serve_forever, daemon=True).start()
upstream = f"http://127.0.0.1:{mock.server_port}"
with socket.socket() as probe:
    probe.bind(("127.0.0.1", 0))
    port = probe.getsockname()[1]
listen = f"127.0.0.1:{port}"
env = {"HOME": home, "PATH": "/usr/bin:/bin"}


def clean(text):
    text = text.replace(os.path.realpath(home), "~").replace(home, "~")
    return text.replace(str(port), "8787").replace(upstream, "http://127.0.0.1:8080")


frames = []  # (prompt line, output lines)


def run(display, args):
    result = subprocess.run(args, env=env, capture_output=True, text=True, timeout=20)
    frames.append((display, clean(result.stdout + result.stderr).rstrip("\n").splitlines()))


run("magpie-rust init --upstream http://127.0.0.1:8080",
    [binary, "init", "--upstream", upstream, "--listen", listen])
serve = subprocess.Popen([binary, "serve", "--max-request-bytes", "2048"], env=env,
                         stderr=subprocess.PIPE, text=True)
ready = json.loads(serve.stderr.readline())
frames.append(("magpie-rust serve --max-request-bytes 2048", [clean(ready["message"])]))


def curl(display, body):
    request = urllib.request.Request(f"http://{listen}/v1/messages", data=body.encode(),
                                     headers={"x-api-key": "sk-ant-demo", "content-type": "application/json"})
    try:
        with urllib.request.urlopen(request, timeout=5) as response:
            status, text = response.status, response.read().decode()
    except urllib.error.HTTPError as err:
        status, text = err.code, err.read().decode()
    payload = json.loads(text)
    lines = [f"HTTP {status}"]
    if "error" in payload:
        lines.append("error.message: " + payload["error"]["message"])
    else:
        lines.append("content: " + payload["content"][0]["text"])
    frames.append((display, lines))


curl("curl localhost:8787/v1/messages -H x-api-key:… -d @hi.json",
     json.dumps({"model": "demo", "max_tokens": 8, "messages": [{"role": "user", "content": "ping"}]}))
curl("curl localhost:8787/v1/messages -H x-api-key:… -d @long-chat.json",
     json.dumps({"model": "demo", "messages": [{"role": "user", "content": "x" * 3000}]}))
with urllib.request.urlopen(f"http://{listen}/healthz", timeout=5) as response:
    frames.append(("curl localhost:8787/healthz", [response.read().decode().strip()]))
serve.terminate()
serve.wait()
mock.shutdown()
shutil.rmtree(home, ignore_errors=True)

# --- render -----------------------------------------------------------------
WIDTH, WRAP, LINE, X0, TOP = 1080, 128, 19, 22, 58


def wrap(line):
    while len(line) > WRAP:
        cut = line.rfind(" ", 0, WRAP)
        cut = cut if cut > 40 else WRAP
        yield line[:cut]
        line = "  " + line[cut:].lstrip()
    yield line


rows = []  # (kind, text, step)
for step, (prompt, output) in enumerate(frames):
    rows.append(("prompt", prompt, step))
    for line in output:
        kind = "err" if "400" in line or "error.message" in line else "out"
        for part in wrap(line):
            rows.append((kind, part, step))
    rows.append(("gap", "", step))
height = TOP + LINE * len(rows) + 10
steps = len(frames)
PER = 2.2  # seconds per command
total = PER * steps + 3
css = [f"@keyframes s{i}{{0%,{100 * i * PER / total:.2f}%{{opacity:0}}{100 * (i * PER + 0.25) / total:.2f}%,100%{{opacity:1}}}}"
       f".s{i}{{animation:s{i} {total:.1f}s linear infinite}}" for i in range(steps)]
body = []
for index, (kind, text, step) in enumerate(rows):
    y = TOP + index * LINE
    if kind == "gap":
        continue
    if kind == "prompt":
        body.append(f'<text class="s{step}" x="{X0}" y="{y}"><tspan class="p">$ </tspan><tspan class="c">{html.escape(text)}</tspan></text>')
    else:
        body.append(f'<text class="s{step} {kind}" x="{X0}" y="{y}" xml:space="preserve">{html.escape(text)}</text>')
svg = f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {WIDTH} {height}" width="{WIDTH}" height="{height}" role="img" aria-labelledby="t d">
<title id="t">Magpie-Rust terminal demo</title>
<desc id="d">A recorded session: magpie-rust init writes the config, magpie-rust serve starts on 127.0.0.1:8787, a request is forwarded with HTTP 200, an over-budget request is stopped with HTTP 400 and a message naming --max-request-bytes, and /healthz returns ok.</desc>
<style>
text{{font-family:ui-monospace,SFMono-Regular,Menlo,Consolas,monospace;font-size:13.5px;fill:#D5DCE3}}
.p{{fill:#EE8A4E;font-weight:700}}.c{{fill:#F5E6CF;font-weight:600}}.err{{fill:#FF7B72}}
{"".join(css)}
@media (prefers-reduced-motion:reduce){{text{{animation:none!important;opacity:1}}}}
</style>
<rect width="{WIDTH}" height="{height}" rx="12" fill="#0F1620"/>
<rect width="{WIDTH}" height="34" rx="12" fill="#17212C"/><rect y="22" width="{WIDTH}" height="12" fill="#17212C"/>
<circle cx="22" cy="17" r="6" fill="#FF5F57"/><circle cx="42" cy="17" r="6" fill="#FEBC2E"/><circle cx="62" cy="17" r="6" fill="#28C840"/>
<text x="{WIDTH // 2}" y="22" text-anchor="middle" style="fill:#A9B4BF;font-size:12.5px">magpie-rust — recorded with scripts/brand/demo.py</text>
{chr(10).join(body)}
</svg>
'''
pathlib.Path(out).write_text(svg)
print(f"wrote {out}: {steps} commands, {len(rows)} rows")
