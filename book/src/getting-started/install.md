# Install

## macOS and Linux

One command installs the latest release:

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | bash
downloading kpm v0.1.0 for aarch64-apple-darwin
installed kpm 0.1.0 to /Users/you/.local/bin/kpm
```

The script works out which build your machine needs, downloads it, checks it against its published checksum, and puts it in `~/.local/bin`.

To install a particular version, give it after `bash -s --`:

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | bash -s -- v0.1.0
```

To install somewhere other than `~/.local/bin`, set `KPM_INSTALL_DIR`:

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install.sh | KPM_INSTALL_DIR=/usr/local/bin bash
```

### If `kpm` is not found afterwards

The install directory is not on your `PATH`. The script tells you when this is the case, and prints the line to add to your shell's startup file:

```console
note: /Users/you/.local/bin is not on your PATH. Add it with:
  export PATH="/Users/you/.local/bin:$PATH"
```

## Windows

Download the `.zip` for `x86_64-pc-windows-msvc` from the [releases page](https://github.com/kiokoio/kpm/releases), unpack it, and put `kpm.exe` somewhere on your `PATH`. Note that kpm on Windows cannot pull binaries yet.

## From source

With [Rust](https://rustup.rs) installed and the repository cloned:

```console
$ git clone https://github.com/kiokoio/kpm.git
$ cd kpm
$ scripts/local_install.sh
```

This builds kpm and installs it to `~/.local/bin`, the same place the install script uses, so it replaces a released kpm.

## Check it worked

```console
$ kpm --version
kpm 0.1.0
```

Next: [sign in to Google](sign-in.md).
