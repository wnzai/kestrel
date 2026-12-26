import concurrent.futures
import os
import tempfile
import unittest
from unittest.mock import patch
import companion as c


class Security(unittest.TestCase):
    @unittest.skipUnless(os.name == "posix", "requires Unix symlinks and modes")
    def test_gate_links_and_permissions(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = c.Path(tmp)
            gate = root / "magpie-rust.gate"
            target = root / "中文 路径" / "gate"
            target.parent.mkdir()
            target.write_text("active 1\n")
            target.chmod(0o640)
            (root / "alias").symlink_to("中文 路径/gate")
            gate.symlink_to("alias")
            self.assertEqual(c.change_gate(root, "/trip"), "open")
            self.assertEqual(target.read_text(), "open 2\n")
            self.assertEqual(target.stat().st_mode & 0o777, 0o640)
            self.assertEqual(gate.readlink(), c.Path("alias"))
            self.assertTrue((root / "alias").is_symlink())
            target.chmod(0o444)
            with self.assertRaisesRegex(PermissionError, "read-only"):
                c.change_gate(root, "/resume")
            self.assertEqual(target.read_text(), "open 2\n")
            target.unlink()
            with self.assertRaisesRegex(FileNotFoundError, "dangling symlink"):
                c.change_gate(root, "/resume")
            self.assertTrue(gate.is_symlink())

    def test_local_only(self):
        for bad in ["0.0.0.0", "8.8.8.8", "169.254.1.1", "::"]:
            with self.assertRaises(ValueError):
                c.local(bad)

    def test_once(self):
        p = c.Pairing()
        token = p.token.encode()
        with concurrent.futures.ThreadPoolExecutor() as pool:
            sessions = list(filter(None, pool.map(p.exchange, [token] * 20)))
        self.assertEqual(len(sessions), 1)
        cookie = "__Host-magpie=" + sessions[0]
        self.assertFalse(p.valid(token.decode()))
        self.assertTrue(p.valid(cookie, True))
        self.assertFalse(p.valid(cookie))
        p = c.Pairing()
        p.deadline = 0
        self.assertIsNone(p.exchange(p.token.encode()))

    @patch("companion.http.client.HTTPConnection")
    def test_projection(self, connection):
        response = connection.return_value.getresponse.return_value
        response.status = 200
        response.read.return_value = b'{"current_upstream":"https://mock.local/private","tasks":["secret"],"uptime_s":2,"failover_count":1}'
        self.assertEqual(c.json.loads(c.snapshot(8787)), {"host": "mock.local", "uptime": 2, "failovers": 1, "controls": False, "mode":"active", "requests":0, "errors":0})


if __name__ == "__main__":
    # Chrome treats loopback as a secure context. Production requires TLS.
    with c.ThreadingHTTPServer(("127.0.0.1", 0), c.Handler) as server:
        import tempfile
        tmp = tempfile.TemporaryDirectory()
        server.directory = c.Path(tmp.name)
        gate = server.directory / "magpie-rust.gate"
        gate.write_text("active 0")
        server.actions = c.threading.Lock()
        server.gateway = 0
        server.origin = f"http://127.0.0.1:{server.server_port}"
        server.pair = c.Pairing()
        c.snapshot = lambda *_: c.json.dumps({"host":"mock.local","uptime":72,"failovers":1,
                    "requests":20,"errors":1,"controls":True,"mode":gate.read_text().split()[0]}).encode()
        print(server.origin + "/#" + server.pair.token, flush=True)
        server.serve_forever()
