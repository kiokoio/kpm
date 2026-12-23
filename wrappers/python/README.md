# kpm for Python

Python wrapper for [kpm](https://github.com/kiokoio/kpm), a package manager for binaries. It calls the kpm C library with `ctypes`, so it has no Python dependencies.

## Install

The C library first, then the wrapper:

```bash
curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | bash
pip install "git+https://github.com/kiokoio/kpm.git#subdirectory=wrappers/python"
```

## Use

```python
import kpm

kpm.create_google_profile("releases", project="my-project", location="europe-west2", repository="my-repository")
kpm.select_profile("releases")

binary = kpm.pull_latest("my-tool")
print("pulled to", binary)

exit_code = kpm.run_inherited_stdio("my-tool", ["--help"])
```

A bundle is a directory of files kept as one package, and has functions of its own:

```python
kpm.pull_latest_bundle("my-files")
print(kpm.yield_bundle_path("my-files", "notes.txt"))
```

Both can be pushed to the registry too:

```python
kpm.push_version("my-tool", "v0.1.2", "target/release/my-tool")
kpm.push_bundle_version("my-files", "v0.1.0", "path/to/my-files")
```

Every function takes `store=` to work in a store of your own, which is how the tests avoid touching the real one:

```python
with kpm.Store("/tmp/my-store") as store:
    print(kpm.list_local_packages(store=store))
```

## Where the library is looked for

1. the file `KPM_LIB_PATH` names
2. `~/.local/lib`, where `install_lib.sh` puts it
3. `/usr/local/lib`
4. wherever the system looks for libraries

## Tests

```bash
cargo build -p kpm-lib
KPM_LIB_PATH="$PWD/target/debug/libkpm_lib.dylib" python3 -m unittest discover -s wrappers/python/tests
```

The full guide is in the [kpm book](https://kiokoio.github.io/kpm/).
