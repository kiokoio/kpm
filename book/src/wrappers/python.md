# Python

The Python wrapper lets a Python program do everything the `kpm` command does. It calls the [C library](../c-library/install.md) through `ctypes`, which is part of Python, so it has no dependencies of its own.

## Install

Two things are needed: the C library, and the wrapper.

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | bash
$ pip install "git+https://github.com/kiokoio/kpm.git#subdirectory=wrappers/python"
```

The first line puts the library in `~/.local/lib`, which is where the wrapper looks for it. [Install the Library](../c-library/install.md) covers other locations and versions.

Check it worked:

```console
$ python3 -c "import kpm; print(kpm.list_local_packages())"
[]
```

An empty list means the wrapper found the library and read your store. If you have already pulled something with the `kpm` command, it is listed here: the wrapper uses the same store.

### If the library is not found

```text
kpm.errors.LibraryNotFoundError: could not load the kpm C library; looked at: ...
```

The wrapper looks for the library, in order, at the file `KPM_LIB_PATH` names, in `~/.local/lib`, in `/usr/local/lib`, and then wherever your system looks. If you installed it somewhere else, point at the file:

```console
$ export KPM_LIB_PATH="$HOME/opt/kpm/lib/libkpm_lib.dylib"
```

## Pull a binary and run it

[Sign in to Google](../getting-started/sign-in.md) first. The wrapper uses the same login as the `kpm` command.

```python
import sys

import kpm

# say where binaries come from, once
kpm.create_google_profile(
    "releases",
    project="my-project",
    location="europe-west2",
    repository="my-repository",
)
kpm.select_profile("releases")

# see what there is
print(kpm.list_remote_packages())
print(kpm.list_remote_versions("my-tool"))

# download the newest version for this machine, check it, and unpack it
binary = kpm.pull_latest("my-tool")
print("pulled to", binary)

# run it with this program's own input and output
exit_code = kpm.run_inherited_stdio("my-tool", ["--help"])
sys.exit(exit_code)
```

```console
$ python3 pull_and_run.py
['my-tool']
['v0.1.1', 'v0.1.2']
pulled to /Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
```

After those lines comes your tool's own help.

A profile made here is there for the `kpm` command too, and the other way round, so the first block is only needed if you have not already created the profile.

## Versions

Leaving a version out means the latest. To pin one, name it:

```python
kpm.pull_version("my-tool", "v0.1.1")
kpm.run_inherited_stdio("my-tool", ["--help"], version="v0.1.1")
print(kpm.yield_path("my-tool", "v0.1.1"))
```

`yield_path` gives the path of the binary as a `pathlib.Path`, for when you want to start it yourself, for instance with `subprocess` to capture its output:

```python
import subprocess

import kpm

result = subprocess.run(
    [kpm.yield_path("my-tool"), "--version"], capture_output=True, text=True
)
print(result.stdout)
```

## Bundles

A [bundle](../getting-started/bundles.md) is a directory of files kept as one package. Pulling one gives its directory, and the other functions take the name of the file you want:

```python
directory = kpm.pull_latest_bundle("my-files")
print("pulled to", directory)

notes = kpm.yield_bundle_path("my-files", "notes.txt")
print(notes.read_text())

exit_code = kpm.run_bundle_inherited_stdio("my-files", "linux/convert", ["--help"])
```

When more than one file in the bundle has the name, the error lists their paths. Ask again with one of them, such as `linux/convert`. The names and paths are the ones in the `manifest.json` at the top of the directory.

## Push

[Pushing](../getting-started/push.md) puts a binary or a directory on the registry for others to pull. It needs the Artifact Registry Writer role.

```python
kpm.push_version("my-tool", "v0.1.2", "target/release/my-tool")
kpm.push_version(
    "my-tool", "v0.1.2", "build/my-tool-linux", target="x86_64-unknown-linux-gnu"
)
kpm.push_bundle_version("my-files", "v0.1.0", "path/to/my-files")
```

Without `target=`, the binary is taken to be built for the machine you are on. A version already on the registry is never replaced: pushing it again raises `AlreadyExistsError`.

## Errors

A failed call raises a subclass of `kpm.KpmError`. The message is the same text the `kpm` command prints, so [When Something Goes Wrong](../reference/troubleshooting.md) applies.

```python
import kpm

try:
    kpm.pull_version("my-tool", "v9.9.9")
except kpm.CredentialsError:
    print("run: gcloud auth application-default login")
except kpm.NotFoundError as error:
    print("not there:", error)
except kpm.KpmError as error:
    print(f"kpm failed (status {error.status}): {error}")
```

| Error | Means |
|---|---|
| `NotFoundError` | the profile, package, version, binary or file of a bundle is not there |
| `InvalidArgumentError` | a name is not valid, or more than one file of a bundle has it |
| `CredentialsError` | you are not signed in |
| `RequestError` | the registry could not be reached, or refused the request |
| `ChecksumError` | a download does not match its checksum |
| `UnsupportedError` | there is no build for this machine, nothing to pull, a pulled bundle is missing files, or what is being pushed cannot be packed |
| `AlreadyExistsError` | the version being pushed is already on the registry |
| `StoreError` | the local store could not be read or written |

A binary that runs and exits with a failure is not an error: `run_inherited_stdio` returns its exit code.

## A store of your own

Every function takes `store=`. Give it a `kpm.Store` to keep binaries, bundles and profiles in a directory of your choosing, leaving the default store alone. This is how to try the wrapper, or test code that uses it, without touching anything real.

This example needs no login and no registry. It puts a stand-in binary in a temporary store and runs it:

```python
import os
import tempfile

import kpm

with tempfile.TemporaryDirectory() as directory, kpm.Store(directory) as store:
    # a pull would fill this directory; here a shell script stands in for the binary
    version_directory = kpm.create_package("my-tool", "v0.1.0", store=store)
    script = version_directory / "my-tool"
    script.write_text('#!/bin/sh\necho "my-tool was given: $@"\nexit 3\n')
    os.chmod(script, 0o755)

    print(kpm.list_local_packages(store=store))
    print(kpm.list_local_versions("my-tool", store=store))

    exit_code = kpm.run_inherited_stdio("my-tool", ["--check", "model.txt"], store=store)
    print("my-tool exited with", exit_code)
```

```console
$ python3 own_store.py
['my-tool']
['v0.1.0']
my-tool was given: --check model.txt
my-tool exited with 3
```

The functions that talk to a registry take `registry_host=` and `token=` together with `store=`, which lets a test point them at a stand-in server in place of the real registry.

## Functions

| Function | Does | Command |
|---|---|---|
| `create_google_profile(name, project=, location=, repository=)` | saves a profile | `kpm profile google create` |
| `edit_google_profile(name, project=, location=, repository=)` | replaces what a profile points at | `kpm profile google edit` |
| `delete_profile(name)` | removes a profile | `kpm profile google delete` |
| `get_google_profile(name=None)` | reads a profile, or the selected one | `kpm profile google get` |
| `list_profiles()` | names every profile | `kpm profile google list` |
| `select_profile(name)` | sets the profile used when none is named | `kpm profile google select` |
| `read_meta()` | says which profile is selected | `kpm profile google selected` |
| `list_remote_packages()` | names the packages in the repository | `kpm bin list-remote` |
| `list_remote_versions(package)` | names the versions of a package | `kpm bin list-versions-remote` |
| `pull_latest(package)` | pulls the newest version | `kpm bin pull-latest` |
| `pull_version(package, version)` | pulls one version | `kpm bin pull-version` |
| `push_version(package, version, binary, target=None)` | pushes a binary | `kpm bin push` |
| `list_local_packages()` | names the packages in the store | `kpm bin list-local` |
| `list_local_versions(package)` | names the local versions of a package | `kpm bin list-versions-local` |
| `yield_path(package, version=None)` | gives the path of a binary | `kpm bin yield-path` |
| `run_inherited_stdio(package, args=(), version=None)` | runs a binary and waits for it | `kpm bin run` |
| `delete_package(package, version)` | removes a version | `kpm bin delete` |
| `create_package(package, version)` | makes the directory of a version | `kpm bin create` |
| `pull_latest_bundle(package)` | pulls the newest version of a bundle | `kpm bundle pull-latest` |
| `pull_bundle_version(package, version)` | pulls one version of a bundle | `kpm bundle pull-version` |
| `push_bundle_version(package, version, directory)` | pushes a directory as a version of a bundle | `kpm bundle push` |
| `list_local_bundles()` | names the bundles in the store | `kpm bundle list-local` |
| `list_local_bundle_versions(package)` | names the local versions of a bundle | `kpm bundle list-versions-local` |
| `yield_bundle_path(package, file_name, version=None)` | gives the path of a file of a bundle | `kpm bundle yield-path` |
| `run_bundle_inherited_stdio(package, file_name, args=(), version=None)` | runs a file of a bundle and waits for it | `kpm bundle run` |
| `delete_bundle(package, version)` | removes a version of a bundle | `kpm bundle delete` |
| `create_bundle(package, version)` | makes the directory of a version of a bundle | `kpm bundle create` |

The registry functions also take `profile_name=` to use a profile that is not the selected one. Every function has a docstring: `help(kpm.pull_version)`.
