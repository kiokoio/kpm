# kpm

An open source package manager for binaries with multiple backends.

`kpm` pulls versioned binaries from a registry into a store on your machine, keeps several
versions side by side, and runs them. The first backend is Google Artifact Registry.

> **Status:** early. Pulling works on macOS and Linux; Windows builds of `kpm` exist but
> cannot unpack archives yet.

## Install

The latest release, on macOS or Linux:

```bash
curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | bash
```

A particular version:

```bash
curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | bash -s -- v0.1.0
```

The binary goes to `~/.local/bin`; set `KPM_INSTALL_DIR` to put it somewhere else. Windows
builds are on the [releases page](https://github.com/kiokoio/kpm/releases).

To build from a checkout instead (needs [Rust](https://rustup.rs)):

```bash
scripts/local_install.sh
```

## Quick start

Sign in to Google once. `kpm` reads these credentials and never calls `gcloud` itself:

```bash
gcloud auth application-default login
```

On a CI job or a machine on Google Cloud there is no one to sign in: `kpm` uses workload
identity federation, the metadata server, or a token in `KPM_GOOGLE_ACCESS_TOKEN` instead.
See [Signing In Without a Person](book/src/reference/machines.md).

Create a profile that points at a repository, and select it:

```bash
kpm profile google create releases --project my-project --location europe-west2 --repository my-repository
```

```bash
kpm profile google select releases
```

See what is there, pull it, and run it:

```bash
kpm bin list-remote
```

```bash
kpm bin pull-latest my-tool
```

```bash
kpm bin run my-tool --help
```

Everything after the package name goes to the binary untouched. Run `kpm --help`, or
`--help` on any command, for the rest.

## How it works

- **Profiles** say where binaries come from. A profile is a named pointer at one repository
  on a registry, and the selected profile is used when a command does not name one.
- **Pulling** downloads the archive built for your machine, checks it against the SHA-256
  published beside it, and unpacks it. A download that does not match is thrown away.
- **Pushing** does the reverse: `kpm bin push my-tool v0.1.2 path/to/my-tool` packs a binary
  and publishes it with its checksum. A version already on the registry is never replaced.
- **The local store** keeps each binary at `bin/<package>/<version>/`, so versions never
  overwrite each other. Commands that take an optional version use the latest when it is
  left out.
- **Running** finds the binary in the store and starts it with your terminal as its input
  and output. `kpm bin yield-path` prints the path if you would rather run it yourself.

The store is at `~/Library/Application Support/kpm` on macOS, `~/.local/share/kpm` on Linux
and `%LOCALAPPDATA%\kpm` on Windows. Set `KPM_HOME` to move it.

## Use it as a library

Everything the command does is in the [`kpm-core`](core/README.md) crate, for programs that
need to fetch and run a tool themselves.

## Repository layout

| Path | Holds |
|---|---|
| `bin/` | the `kpm` command |
| `core/` | the `kpm-core` library |
| `scripts/` | install and publish scripts |

## License

[MIT](LICENSE)
