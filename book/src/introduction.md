# Introduction

kpm is a package manager for binaries. It pulls a versioned binary from a registry, keeps it in a store on your machine, and runs it. Several versions of the same binary sit side by side, so you can pin one or move to the newest without losing the old.

It does the same for **bundles**: directories of files, such as templates or a set of tools, kept on the registry as one package.

The first registry it supports is Google Artifact Registry.

## The short version

Once kpm is installed and you are signed in, getting and running a tool is three commands:

```console
$ kpm profile google create releases --project my-project --location europe-west2 --repository my-repository
created the google profile releases
$ kpm bin pull-latest my-tool
/Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
$ kpm bin run my-tool --help
```

The first says where binaries come from. The second downloads the newest version built for your machine, checks it, and unpacks it. The third runs it.

A bundle is pulled the same way, and you name the file in it that you want:

```console
$ kpm bundle pull-latest my-files
/Users/you/Library/Application Support/kpm/bundle/my-files/v0.1.0
$ kpm bundle yield-path my-files notes.txt
/Users/you/Library/Application Support/kpm/bundle/my-files/v0.1.0/docs/notes.txt
```

## How it fits together

- **A profile** is a named pointer at one repository on a registry. You create it once.
- **A pull** downloads the archive (for a binary, the one built for your machine), checks it against the checksum published beside it, and unpacks it into the local store.
- **The local store** holds every pulled binary at `bin/<package>/<version>/`, and every bundle at `bundle/<package>/<version>/`.
- **A push** packs a binary or a directory and puts it on the registry with its checksum, for others to pull.
- **A run** finds the binary, or the file of a bundle, in the store and starts it with your terminal as its input and output.

## What it does not do yet

- **Windows cannot pull.** kpm builds for Windows, but only `.tar.gz` archives can be unpacked so far. Binaries for Windows cannot be pushed either.
- **One registry.** Google Artifact Registry is the only backend.

## Where to start

Work through [Getting Started](getting-started/install.md) in order. It takes you from nothing to a pulled, running binary, and each page ends with a way to check the step worked.

To use kpm from your own program instead of a terminal:

- **From Python or Node,** use the [Python](wrappers/python.md) or [Node](wrappers/node.md) wrapper.
- **From C, or any language that can call C,** use the [C library](c-library/install.md). It does everything the `kpm` command does, and the wrappers are built on it.
- **From Rust,** use the [`kpm-core`](https://crates.io/crates/kpm-core) crate.
