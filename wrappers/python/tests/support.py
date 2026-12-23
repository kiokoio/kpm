"""What the tests share: a store on a temporary directory, and a stand-in registry."""

import json
import os
import re
import shutil
import sys
import tempfile
import threading
import unittest
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path

# the tests run against the source tree, without the package being installed
sys.path.insert(0, str(Path(__file__).resolve().parent.parent / "src"))

import kpm  # noqa: E402

#: The file name of a binary on the machine the tests run on.
EXE_SUFFIX = ".exe" if sys.platform == "win32" else ""


class StoreTestCase(unittest.TestCase):
    """A test with a store of its own on a temporary directory, removed afterwards."""

    def setUp(self) -> None:
        self.directory = Path(tempfile.mkdtemp(prefix="kpm-python-test-")).resolve()
        self.store = kpm.Store(self.directory)
        self.addCleanup(shutil.rmtree, self.directory, True)
        self.addCleanup(self.store.close)

    def add_profile(self, name: str = "test", selected: bool = False) -> None:
        """Saves a Google profile in the test's store."""
        kpm.create_google_profile(
            name,
            project="something-123456",
            location="europe-west2",
            repository="test",
            store=self.store,
        )
        if selected:
            kpm.select_profile(name, store=self.store)

    def add_binary(self, version: str, contents: str = "", package: str = "kioko-compiler") -> Path:
        """Puts a binary for a version of a package in the test's store."""
        directory = self.directory / "bin" / package / version
        directory.mkdir(parents=True)
        binary = directory / f"{package}{EXE_SUFFIX}"
        binary.write_text(contents or version)
        os.chmod(binary, 0o755)
        return binary

    def add_bundle(self, version: str, contents: str = "") -> Path:
        """Puts a version of the bundle `tools` in the test's store, by its files."""
        directory = self.directory / "bundle" / "tools" / version
        for path, text in bundle_files(contents or version).items():
            file = directory / path
            file.parent.mkdir(parents=True, exist_ok=True)
            file.write_text(text)
            os.chmod(file, 0o755)
        return directory


def bundle_files(contents: str) -> dict:
    """Gives the path and the contents of each file of a bundle, its manifest included. Two of
    the files have the name `convert`."""
    paths = ["a/convert", "b/convert", "docs/notes.txt"]
    manifest = {"files": [{"name": path.split("/")[-1], "path": path} for path in paths]}
    return {"manifest.json": json.dumps(manifest), **{path: contents for path in paths}}


def serve(bodies):
    """Stands in for a registry: answers one request per body given, in order.

    Returns:
        The URL of the stand-in, the list its request paths are added to, and the server.
    """
    remaining = list(bodies)
    requests = []

    class Handler(BaseHTTPRequestHandler):
        def do_GET(self):  # noqa: N802
            requests.append((self.path, self.headers.get("Authorization")))
            body = remaining.pop(0)
            body = body.encode("utf-8") if isinstance(body, str) else body
            self.send_response(200)
            self.send_header("Content-Type", "application/json")
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_address[1]}", requests, server


def serve_uploads():
    """Stands in for a registry that keeps what is pushed to it, so it can be pulled again.

    Returns:
        The URL of the stand-in, the files it holds by `<package>:<version>:<file name>`, and the
        server.
    """
    files = {}
    sessions = []

    class Handler(BaseHTTPRequestHandler):
        def answer(self, status, body=b"", headers=()):
            self.send_response(status)
            for name, value in headers:
                self.send_header(name, value)
            self.send_header("Content-Length", str(len(body)))
            self.end_headers()
            self.wfile.write(body)

        def read_body(self):
            return self.rfile.read(int(self.headers["Content-Length"]))

        def do_POST(self):  # noqa: N802
            # says which file is coming, and is told where to send it
            meta = json.loads(self.read_body())
            sessions.append(f"{meta['packageId']}:{meta['versionId']}:{meta['filename']}")
            location = f"http://{self.headers['Host']}/session/{len(sessions) - 1}"
            self.answer(200, headers=[("Location", location)])

        def do_PUT(self):  # noqa: N802
            name = sessions[int(self.path.rsplit("/", 1)[1])]
            contents = self.read_body()
            operation = {"name": "operations/1", "done": True}
            if name in files:
                operation["error"] = {"code": 6, "message": "the file already exists"}
            else:
                files[name] = contents
            self.answer(200, json.dumps({"operation": operation}).encode("utf-8"))

        def do_GET(self):  # noqa: N802
            name = re.search(r"/files/(.+):download", self.path).group(1)
            if name in files:
                self.answer(200, files[name])
            else:
                self.answer(404)

        def log_message(self, *args):
            pass

    server = HTTPServer(("127.0.0.1", 0), Handler)
    threading.Thread(target=server.serve_forever, daemon=True).start()
    return f"http://127.0.0.1:{server.server_address[1]}", files, server
