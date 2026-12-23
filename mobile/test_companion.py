import concurrent.futures
import unittest
from unittest.mock import patch
import companion as c


class Security(unittest.TestCase):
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
