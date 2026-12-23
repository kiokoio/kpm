# What a Repository Has to Hold

kpm pulls binaries and [bundles](#bundles) that someone else has put on the registry. This page is for that someone: it says how a repository must be laid out for kpm to pull from it.

[`kpm bin push` and `kpm bundle push`](../getting-started/push.md) do all of this for you. Read on if you publish with other tools, or want to know what is there.

## Layout

The repository is a **generic** format repository on Google Artifact Registry. It holds packages, a package holds versions, and each version holds one archive per platform with a checksum file beside it:

```text
my-tool-v0.1.2-aarch64-apple-darwin.tar.gz
my-tool-v0.1.2-aarch64-apple-darwin.tar.gz.sha256
my-tool-v0.1.2-x86_64-unknown-linux-gnu.tar.gz
my-tool-v0.1.2-x86_64-unknown-linux-gnu.tar.gz.sha256
```

The file name is always `<package>-<version>-<target>.tar.gz`.

## Targets

| Target | Machine |
|---|---|
| `aarch64-apple-darwin` | macOS on Apple silicon |
| `x86_64-apple-darwin` | macOS on Intel |
| `aarch64-unknown-linux-gnu` | Linux on arm64 |
| `x86_64-unknown-linux-gnu` | Linux on x86_64 |
| `x86_64-pc-windows-msvc` | Windows on x86_64 (a `.zip`, which kpm cannot unpack yet) |

A version does not need every target. A machine whose target is missing gets an error when it pulls.

## The archive

The archive must contain an executable **named after the package**: `my-tool`, or `my-tool.exe` on Windows. It can be at the top of the archive or inside a directory. Other files beside it are unpacked too and left alone.

## The checksum file

The `.sha256` file holds the SHA-256 of the archive as 64 hex digits. Anything after the digits is ignored, so the output of `sha256sum` or `shasum -a 256` works as it is:

```console
$ shasum -a 256 my-tool-v0.1.2-aarch64-apple-darwin.tar.gz > my-tool-v0.1.2-aarch64-apple-darwin.tar.gz.sha256
```

## Bundles

A **bundle** is a directory of files rather than a binary, [pulled](../getting-started/bundles.md) with `kpm bundle`. A version of one is a single archive for every platform, with a checksum file beside it:

```text
my-files-v0.1.0.tar.gz
my-files-v0.1.0.tar.gz.sha256
```

At the top of the archive is a `manifest.json` listing every file by its name and its path from the top of the archive, with `/` between directories:

```json
{
  "files": [
    { "name": "notes.txt", "path": "docs/notes.txt" },
    { "name": "convert", "path": "linux/convert" },
    { "name": "convert", "path": "macos/convert" }
  ]
}
```

- **Names may repeat.** Two files with one name are told apart by their paths.
- **Paths stay inside the bundle.** One that starts with `/` or has `..` in it is refused.
- **Every file listed has to be there.** A pull fails when the manifest is missing or lists a file the archive does not hold.
- **A file that is not listed cannot be asked for** by name, though it is unpacked with the rest.
- **A file meant to be run has to be executable** (`chmod +x`) before it is archived. The archive keeps the setting.

### Making one by hand

`kpm bundle push` writes a manifest when there is none. To do it yourself:

This Python script writes the manifest for every file in a directory. Save it as `write_manifest.py`:

```python
import json
import sys
from pathlib import Path

bundle = Path(sys.argv[1])
manifest = bundle / "manifest.json"
files = [
    {"name": path.name, "path": path.relative_to(bundle).as_posix()}
    for path in sorted(bundle.rglob("*"))
    if path.is_file() and path != manifest
]
manifest.write_text(json.dumps({"files": files}, indent=2) + "\n")
```

Then write the manifest, archive the directory, and make the checksum:

```console
$ python3 write_manifest.py my-files
$ tar -czf my-files-v0.1.0.tar.gz -C my-files .
$ shasum -a 256 my-files-v0.1.0.tar.gz > my-files-v0.1.0.tar.gz.sha256
```

`-C my-files .` archives what is in the directory rather than the directory itself, which puts the manifest at the top. Upload both files to the same version of the package.

## Versions

A version is the name you gave it when uploading, usually a git tag such as `v0.1.2`. kpm orders versions by their numbers to find the latest, and a leading `v` is optional.
