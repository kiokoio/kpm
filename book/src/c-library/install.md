# Install the Library

kpm is also a dynamic library with a C interface, so a program can pull binaries and bundles, and run them, itself. Anything the `kpm` command does, the library does: it is the same code underneath.

It comes as two files:

| File | What it is |
|---|---|
| `libkpm_lib.so` (Linux), `libkpm_lib.dylib` (macOS), `kpm_lib.dll` (Windows) | the library |
| `kpm.h` | the header, which documents every function |

You do not need the `kpm` command installed to use the library, and the two can be different versions.

## macOS and Linux

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | bash
downloading the kpm C library v0.1.0 for aarch64-apple-darwin
installed /Users/you/.local/lib/libkpm_lib.dylib
installed /Users/you/.local/include/kpm.h

Compile a program against it with:
  cc program.c -I"/Users/you/.local/include" -L"/Users/you/.local/lib" -lkpm_lib -Wl,-rpath,"/Users/you/.local/lib" -o program
```

The script works out which build your machine needs, downloads it, checks it against its published checksum, and puts the library in `~/.local/lib` and the header in `~/.local/include`. It finishes by printing the compile command for where it installed.

For a particular version, give it after `bash -s --`:

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | bash -s -- v0.1.0
```

### Installing somewhere else

Set `KPM_INSTALL_PREFIX`. The library goes in `<prefix>/lib` and the header in `<prefix>/include`:

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | KPM_INSTALL_PREFIX="$HOME/opt/kpm" bash
```

A system-wide prefix such as `/usr/local` needs `sudo`:

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | sudo KPM_INSTALL_PREFIX=/usr/local bash
```

## Windows

Download `libkpm_lib-<version>-x86_64-pc-windows-msvc.zip` from the [releases page](https://github.com/kiokoio/kpm/releases). It holds `kpm_lib.dll`, which your program loads when it runs, `kpm_lib.dll.lib`, which you link against, and `kpm.h`. Note that kpm on Windows cannot pull binaries yet.

## From source

With [Rust](https://rustup.rs) installed and the repository cloned:

```console
$ cargo build --release -p kpm-lib
```

The library is then in `target/release/`, and the header is `lib/include/kpm.h`.

## Check it worked

```console
$ ls ~/.local/lib/libkpm_lib.* ~/.local/include/kpm.h
/Users/you/.local/include/kpm.h
/Users/you/.local/lib/libkpm_lib.dylib
```

Next: [a first program](first-program.md).
