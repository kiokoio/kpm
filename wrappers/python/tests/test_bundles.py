import hashlib
import io
import json
import sys
import tarfile
import unittest

from support import StoreTestCase, bundle_files, kpm, serve

VERSIONS = json.dumps(
    {
        "versions": [
            {"name": "projects/p/locations/l/repositories/r/packages/tools/versions/v0.9.0"},
            {"name": "projects/p/locations/l/repositories/r/packages/tools/versions/v0.10.0"},
        ]
    }
)


def archive_of(files):
    """Builds the `.tar.gz` of a bundle from the path and the contents of each file."""
    buffer = io.BytesIO()
    with tarfile.open(fileobj=buffer, mode="w:gz") as archive:
        for path, contents in files.items():
            entry = tarfile.TarInfo(path)
            entry.size = len(contents)
            entry.mode = 0o755
            archive.addfile(entry, io.BytesIO(contents.encode("utf-8")))
    return buffer.getvalue()


class LocalBundlesTest(StoreTestCase):
    def test_bundles_are_kept_apart_from_binaries(self):
        binary = self.add_binary("v9.9.9", package="tools")

        path = kpm.create_bundle("tools", "v0.1.2", store=self.store)

        self.assertEqual(path, self.directory / "bundle" / "tools" / "v0.1.2")
        self.assertEqual(kpm.list_local_bundles(store=self.store), ["tools"])
        self.assertEqual(kpm.list_local_bundle_versions("tools", store=self.store), ["v0.1.2"])

        kpm.delete_bundle("tools", "v0.1.2", store=self.store)

        self.assertEqual(kpm.list_local_bundles(store=self.store), [])
        self.assertTrue(binary.exists())

    def test_yield_bundle_path_finds_a_file_by_its_name_or_its_path(self):
        oldest = self.add_bundle("v0.9.0")
        newest = self.add_bundle("v0.10.0")

        self.assertEqual(
            kpm.yield_bundle_path("tools", "notes.txt", store=self.store),
            newest / "docs" / "notes.txt",
        )
        self.assertEqual(
            kpm.yield_bundle_path("tools", "b/convert", "v0.9.0", store=self.store),
            oldest / "b" / "convert",
        )

    def test_yield_bundle_path_that_finds_no_one_file_says_why(self):
        self.add_bundle("v0.1.2")

        with self.assertRaises(kpm.NotFoundError):
            kpm.yield_bundle_path("tools", "nope", store=self.store)
        with self.assertRaises(kpm.InvalidArgumentError) as raised:
            kpm.yield_bundle_path("tools", "convert", store=self.store)
        self.assertIn("a/convert, b/convert", str(raised.exception))

    @unittest.skipIf(sys.platform == "win32", "the file this runs is a shell script")
    def test_run_runs_the_file_named_with_its_arguments(self):
        output = self.directory / "output"
        self.add_bundle("v0.1.2", "#!/bin/sh\nprintf '%s\\n' \"$0\" \"$2\" > \"$1\"\nexit 7\n")
        self.add_bundle("v0.2.0", "#!/bin/sh\nexit 3\n")

        exit_code = kpm.run_bundle_inherited_stdio(
            "tools", "b/convert", [str(output), "a b"], version="v0.1.2", store=self.store
        )

        self.assertEqual(exit_code, 7)
        script = self.directory / "bundle" / "tools" / "v0.1.2" / "b" / "convert"
        self.assertEqual(output.read_text(), f"{script}\na b\n")
        self.assertEqual(
            kpm.run_bundle_inherited_stdio("tools", "b/convert", store=self.store), 3
        )


class PullBundlesTest(StoreTestCase):
    def registry(self, bodies):
        """Starts a stand-in registry and gives what points a call at it."""
        self.add_profile("test", selected=True)
        host, requests, server = serve(bodies)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        return {"store": self.store, "registry_host": host, "token": "token"}, requests

    def test_pull_latest_bundle_downloads_and_unpacks_the_newest(self):
        archive = archive_of(bundle_files("the contents"))
        checksum = f"{hashlib.sha256(archive).hexdigest()}  tools-v0.10.0.tar.gz\n"
        registry, requests = self.registry([VERSIONS, archive, checksum])

        pulled = kpm.pull_latest_bundle("tools", **registry)

        self.assertEqual(pulled, self.directory / "bundle" / "tools" / "v0.10.0")
        self.assertEqual((pulled / "docs" / "notes.txt").read_text(), "the contents")
        self.assertEqual(len(requests), 3)
        self.assertEqual(requests[1][1], "Bearer token")

        # it is here now, so pulling that version again asks the registry for nothing
        self.assertEqual(kpm.pull_bundle_version("tools", "v0.10.0", **registry), pulled)
        self.assertEqual(len(requests), 3)

    def test_pull_of_a_bundle_that_is_not_whole_leaves_nothing_behind(self):
        files = bundle_files("the contents")
        del files["docs/notes.txt"]
        archive = archive_of(files)
        checksum = f"{hashlib.sha256(archive).hexdigest()}  tools-v0.1.2.tar.gz\n"
        registry, _ = self.registry([archive, checksum])

        with self.assertRaises(kpm.UnsupportedError):
            kpm.pull_bundle_version("tools", "v0.1.2", **registry)

        self.assertFalse((self.directory / "bundle" / "tools").exists())


if __name__ == "__main__":
    unittest.main()
