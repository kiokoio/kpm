import json
import subprocess
import sys
from pathlib import Path
import unittest

from support import EXE_SUFFIX, StoreTestCase, kpm, serve

PACKAGES = json.dumps(
    {
        "packages": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler"},
            {"name": "projects/p/locations/l/repositories/r/packages/other"},
        ]
    }
)
VERSIONS = json.dumps(
    {
        "versions": [
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.9.0"},
            {"name": "projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.10.0"},
        ]
    }
)
#: An address nothing is listening at.
UNREACHABLE = "http://127.0.0.1:9"


class LocalPackagesTest(StoreTestCase):
    def test_create_makes_the_directory_and_gives_its_path(self):
        path = kpm.create_package("kioko-compiler", "v0.1.2", store=self.store)

        self.assertEqual(path, self.directory / "bin" / "kioko-compiler" / "v0.1.2")
        self.assertTrue(path.is_dir())

    def test_lists_follow_what_is_created_and_deleted(self):
        kpm.create_package("kioko-compiler", "v0.1.1", store=self.store)
        kpm.create_package("kioko-compiler", "v0.1.2", store=self.store)
        kpm.create_package("other", "v1.0.0", store=self.store)

        self.assertEqual(kpm.list_local_packages(store=self.store), ["kioko-compiler", "other"])
        self.assertEqual(
            sorted(kpm.list_local_versions("kioko-compiler", store=self.store)),
            ["v0.1.1", "v0.1.2"],
        )

        kpm.delete_package("other", "v1.0.0", store=self.store)

        self.assertEqual(kpm.list_local_packages(store=self.store), ["kioko-compiler"])

    def test_versions_of_a_package_that_is_not_there_is_not_found(self):
        with self.assertRaises(kpm.NotFoundError) as raised:
            kpm.list_local_versions("kioko-compiler", store=self.store)

        self.assertEqual(
            str(raised.exception), "there is no local package named `kioko-compiler`"
        )

    def test_yield_path_without_a_version_gives_the_latest(self):
        self.add_binary("v0.9.0")
        newest = self.add_binary("v0.10.0")

        self.assertEqual(kpm.yield_path("kioko-compiler", store=self.store), newest)

    def test_yield_path_gives_the_version_asked_for(self):
        oldest = self.add_binary("v0.9.0")
        self.add_binary("v0.10.0")

        self.assertEqual(kpm.yield_path("kioko-compiler", "v0.9.0", store=self.store), oldest)

    def test_yield_path_of_a_version_that_is_not_there_is_not_found(self):
        self.add_binary("v0.9.0")

        with self.assertRaises(kpm.NotFoundError):
            kpm.yield_path("kioko-compiler", "v9.9.9", store=self.store)


@unittest.skipIf(sys.platform == "win32", "the binaries of these tests are shell scripts")
class RunTest(StoreTestCase):
    def test_run_gives_the_binary_its_arguments_and_its_exit_code_back(self):
        output = self.directory / "output"
        self.add_binary("v0.1.2", "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$1\"\nexit 7\n")

        exit_code = kpm.run_inherited_stdio(
            "kioko-compiler", [str(output), "--check", "a b"], store=self.store
        )

        # the binary failing is not an error: it is the number given back
        self.assertEqual(exit_code, 7)
        self.assertEqual(output.read_text(), f"{output}\n--check\na b\n")

    def test_run_without_arguments_runs_the_version_asked_for(self):
        self.add_binary("v0.1.2", "#!/bin/sh\nexit 2\n")
        self.add_binary("v0.2.0", "#!/bin/sh\nexit 3\n")

        self.assertEqual(kpm.run_inherited_stdio("kioko-compiler", store=self.store), 3)
        self.assertEqual(
            kpm.run_inherited_stdio("kioko-compiler", version="v0.1.2", store=self.store), 2
        )

    def test_what_the_binary_prints_reaches_this_process_own_output(self):
        # run in a process of its own, whose output can be read
        self.add_binary("v0.1.2", '#!/bin/sh\necho "to output"\necho "to error" >&2\n')
        source = Path(__file__).resolve().parent.parent / "src"
        script = (
            f"import sys; sys.path.insert(0, {str(source)!r}); import kpm; "
            "print('before', flush=False); "
            f"sys.exit(kpm.run_inherited_stdio('kioko-compiler', store=kpm.Store({str(self.directory)!r})))"
        )

        child = subprocess.run([sys.executable, "-c", script], capture_output=True, text=True)

        self.assertEqual(child.returncode, 0, child.stderr)
        # what Python printed first comes first, though it had not been flushed
        self.assertEqual(child.stdout, "before\nto output\n")
        self.assertEqual(child.stderr, "to error\n")

    def test_run_of_a_package_that_is_not_there_is_not_found(self):
        with self.assertRaises(kpm.NotFoundError):
            kpm.run_inherited_stdio("kioko-compiler", store=self.store)

    def test_a_lone_string_of_arguments_is_a_type_error(self):
        self.add_binary("v0.1.2", "#!/bin/sh\nexit 0\n")

        with self.assertRaises(TypeError):
            kpm.run_inherited_stdio("kioko-compiler", "--help", store=self.store)


class RegistryTest(StoreTestCase):
    def registry(self, bodies):
        """Starts a stand-in registry and gives what points a call at it."""
        host, requests, server = serve(bodies)
        self.addCleanup(server.server_close)
        self.addCleanup(server.shutdown)
        return {"store": self.store, "registry_host": host, "token": "token"}, requests

    def test_list_remote_packages_asks_the_registry(self):
        self.add_profile("test", selected=True)
        registry, requests = self.registry([PACKAGES])

        self.assertEqual(kpm.list_remote_packages(**registry), ["kioko-compiler", "other"])

        path, authorization = requests[0]
        self.assertTrue(
            path.startswith(
                "/projects/something-123456/locations/europe-west2/repositories/test/packages"
            )
        )
        self.assertEqual(authorization, "Bearer token")

    def test_list_remote_versions_asks_the_registry(self):
        self.add_profile("test")
        registry, requests = self.registry([VERSIONS])

        versions = kpm.list_remote_versions("kioko-compiler", profile_name="test", **registry)

        self.assertEqual(versions, ["v0.9.0", "v0.10.0"])
        self.assertIn("/packages/kioko-compiler/versions", requests[0][0])

    def test_pull_latest_takes_the_newest_version(self):
        # the newest version is already here, so the versions are the only request
        self.add_profile("test", selected=True)
        newest = self.add_binary("v0.10.0")
        registry, requests = self.registry([VERSIONS])

        self.assertEqual(kpm.pull_latest("kioko-compiler", **registry), newest)
        self.assertEqual(len(requests), 1)

    def test_pull_version_already_here_does_not_ask_the_registry(self):
        self.add_profile("test", selected=True)
        binary = self.add_binary("v0.1.2")

        pulled = kpm.pull_version(
            "kioko-compiler", "v0.1.2", store=self.store, registry_host=UNREACHABLE, token="t"
        )

        self.assertEqual(pulled, binary)

    def test_pull_that_cannot_reach_the_registry_leaves_nothing_behind(self):
        self.add_profile("test", selected=True)

        with self.assertRaises(kpm.RequestError) as raised:
            kpm.pull_version(
                "kioko-compiler", "v0.1.2", store=self.store, registry_host=UNREACHABLE, token="t"
            )

        self.assertEqual(raised.exception.status, 5)
        self.assertFalse((self.directory / "bin" / "kioko-compiler").exists())

    def test_a_registry_call_with_no_profile_is_not_found(self):
        with self.assertRaises(kpm.NotFoundError):
            kpm.list_remote_packages(store=self.store, registry_host=UNREACHABLE, token="t")

    def test_a_store_without_a_registry_and_token_is_refused(self):
        with self.assertRaises(ValueError):
            kpm.list_remote_packages(store=self.store)


if __name__ == "__main__":
    unittest.main()
