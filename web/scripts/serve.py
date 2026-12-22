"""Test-only static server, bound to loopback and restricted to the build root."""
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit
import os
import sys

base = "/" + os.environ.get("FORMWRIGHT_BASE", "/").strip("/")
if base != "/":
    base += "/"
root = Path(os.environ.get("FORMWRIGHT_TEST_DIST", str(Path(__file__).resolve().parents[1] / "dist"))).resolve()

class Handler(SimpleHTTPRequestHandler):
    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(root), **kwargs)

    def do_GET(self):
        path = urlsplit(self.path).path
        if not path.startswith(base):
            self.send_error(404)
            return
        if base != "/":
            self.path = "/" + self.path[len(base):]
        super().do_GET()

    def do_HEAD(self):
        path = urlsplit(self.path).path
        if not path.startswith(base):
            self.send_error(404)
            return
        if base != "/":
            self.path = "/" + self.path[len(base):]
        super().do_HEAD()

ThreadingHTTPServer(("127.0.0.1", int(sys.argv[1])), Handler).serve_forever()
