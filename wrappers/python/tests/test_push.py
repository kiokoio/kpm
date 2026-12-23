import sys
import unittest

from support import StoreTestCase, kpm, serve_uploads

LINUX = "x86_64-unknown-linux-gnu"


class PushTest(StoreTestCase):
    def setUp(self):
        super().setUp()
        self.add_profile("test", selected=True)
        host, self.files, server = serve_uploads()
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        self.registry = {"store": self.store, "registry_host": host, "token": "token"}

    # a Windows machine's own archives can be neither packed nor unpacked yet
    @unittest.skipIf(sys.platform == "win32", "binaries for Windows cannot be pushed yet")
    def test_a_pushed_binary_can_be_pulled(self):
        binary = self.directory / "build-output"
        binary.write_text("the compiler")

        kpm.push_version("kioko-compiler", "v0.1.2", binary, **self.registry)
        pulled = kpm.pull_version("kioko-compiler", "v0.1.2", **self.registry)

        self.assertEqual(pulled.name, "kioko-compiler")
        self.assertEqual(pulled.read_text(), "the compiler")

    def test_a_binary_is_pushed_for_the_target_named_and_only_once(self):
        binary = self.directory / "build-output"
        binary.write_text("the compiler")

        kpm.push_version("tools", "v0.1.2", str(binary), target=LINUX, **self.registry)

        archive = f"tools:v0.1.2:tools-v0.1.2-{LINUX}.tar.gz"
        self.assertEqual(list(self.files), [f"{archive}.sha256", archive])
        with self.assertRaises(kpm.AlreadyExistsError) as raised:
            kpm.push_version("tools", "v0.1.2", binary, target=LINUX, **self.registry)
        self.assertEqual(raised.exception.status, 8)
        with self.assertRaises(kpm.InvalidArgumentError):
            kpm.push_version("tools", "v0.1.2", binary, target="nope", **self.registry)

    def test_a_pushed_directory_can_be_pulled(self):
        directory = self.directory / "to-push"
        (directory / "docs").mkdir(parents=True)
        (directory / "docs" / "notes.txt").write_text("the notes")
        (directory / ".env").write_text("SECRET=1")

        kpm.push_bundle_version("tools", "v0.1.2", directory, **self.registry)
        pulled = kpm.pull_bundle_version("tools", "v0.1.2", **self.registry)

        self.assertEqual((pulled / "docs" / "notes.txt").read_text(), "the notes")
        self.assertFalse((pulled / ".env").exists())
        with self.assertRaises(kpm.NotFoundError):
            kpm.push_bundle_version("tools", "v0.2.0", directory / "nope", **self.registry)


if __name__ == "__main__":
    unittest.main()
