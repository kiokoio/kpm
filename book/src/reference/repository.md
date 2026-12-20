# What a Repository Has to Hold

kpm pulls binaries that someone else has put on the registry. This page is for that someone: it says how a repository must be laid out for kpm to pull from it.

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

## Versions

A version is the name you gave it when uploading, usually a git tag such as `v0.1.2`. kpm orders versions by their numbers to find the latest, and a leading `v` is optional.
