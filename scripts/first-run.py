"""Exercise the installed CLI in a temporary directory. No account required."""
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
import json
import threading
import time
from http.server import BaseHTTPRequestHandler, HTTPServer
from urllib.request import ProxyHandler, build_opener


class Models(BaseHTTPRequestHandler):
    def do_GET(self):
        if self.path != "/v1/models":
            self.send_error(404)
            return
        self.send_response(200)
        self.send_header("Content-Type", "application/json")
        self.end_headers()
        self.wfile.write(b'{"object":"list","data":[{"id":"local-demo","object":"model"}]}')


binary = shutil.which(sys.argv[1] if len(sys.argv) > 1 else "magpie-rust")
if not binary:
    sys.exit("Install magpie-rust or pass the executable path.")
binary = str(Path(binary).resolve())
with tempfile.TemporaryDirectory() as directory:
    root = Path(directory)
    env = dict(os.environ, CI="1", UNRATTLE_OFFLINE="1")
    for key in list(env):
        if key.startswith(("MAGPIE_", "CODEX_", "CLAUDE_", "ANTHROPIC_", "OPENAI_", "GEMINI_")):
            del env[key]
    env.update(MAGPIE_RUST_HOME=directory, HOME=directory, USERPROFILE=directory,
               CODEX_HOME=str(root / ".codex"), XDG_CONFIG_HOME=str(root / ".config"))

    def run(*args):
        subprocess.run([binary, *args], cwd=root, env=env, check=True, timeout=90)

    run("--version")
    config = root / ".codex" / "config.toml"
    config.parent.mkdir()
    original = b'# demo\r\nmodel = "demo"\r\n'
    config.write_bytes(original)
    with HTTPServer(("127.0.0.1", 0), Models) as upstream:
        threading.Thread(target=upstream.serve_forever, daemon=True).start()
        with HTTPServer(("127.0.0.1", 0), Models) as reservation:
            address = f"127.0.0.1:{reservation.server_port}"
        run("init", "--listen", address, "--upstream", f"http://127.0.0.1:{upstream.server_port}")
        run("connect", "codex")
        if config.read_bytes() == original:
            sys.exit("Client config did not change")
        gateway = subprocess.Popen([binary, "serve"], cwd=root, env=env)
        try:
            opener = build_opener(ProxyHandler({}))
            for attempt in range(50):
                if gateway.poll() is not None:
                    sys.exit("Gateway exited early")
                try:
                    with opener.open(f"http://{address}/v1/models", timeout=2) as response:
                        if json.load(response)["data"][0]["id"] != "local-demo":
                            sys.exit("Wrong model")
                    break
                except OSError:
                    time.sleep(0.1)
            else:
                sys.exit("Gateway did not forward the model list")
        finally:
            gateway.terminate()
            gateway.wait(timeout=10)
            upstream.shutdown()
        run("disconnect", "all")
        if config.read_bytes() != original:
            sys.exit("Original config was not restored")
        print("PASS - local model list forwarded and Codex config restored byte for byte")
