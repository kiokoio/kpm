# Run It

## Run the latest version

```console
$ kpm bin run my-tool --help
```

kpm finds the newest version of `my-tool` in the local store and starts it. Everything after the package name is handed to the binary untouched, so here `--help` goes to `my-tool`, not to kpm, and what you see is your tool's own help.

The binary uses your terminal directly: it reads what you type and prints straight to your screen, exactly as if you had run it yourself.

## Run one version

Put `--version` before the package name:

```console
$ kpm bin run --version v0.1.1 my-tool --help
```

The order matters. Anything after the package name belongs to the binary, so a `--version` placed there would be passed to `my-tool` instead.

## Exit codes

kpm exits with the binary's own exit code, so it can stand in for the binary in a script:

```console
$ kpm bin run my-tool check model.txt
$ echo $?
0
```

## Run the binary yourself

To call the binary directly, without kpm in between, ask for its path:

```console
$ kpm bin yield-path my-tool
/Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
$ kpm bin yield-path my-tool --version v0.1.1
/Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.1/my-tool
```

In a shell that is one line:

```console
$ "$(kpm bin yield-path my-tool)" --help
```

## Remove a version

```console
$ kpm bin delete my-tool v0.1.1
deleted my-tool v0.1.1
```

When you delete the last version of a package, the package's directory goes with it.

## Check it worked

If `kpm bin run my-tool --help` printed your tool's help, everything is working: kpm is installed, you are signed in, your profile points at the right repository, and the binary pulled and ran.

Next: [use a bundle](bundles.md), if your repository holds directories of files as well as binaries.
