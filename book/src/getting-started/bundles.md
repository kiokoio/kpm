# Use a Bundle

A bundle is a directory of files kept on the registry as one package: templates, data, or several tools that belong together. The `kpm bundle` commands mirror the `kpm bin` ones, with one difference: a bundle holds many files, so you name the one you want.

Bundles use the same login and the same profiles as binaries, so there is nothing more to set up.

## See what there is

```console
$ kpm bundle list-remote
my-files
my-tool
$ kpm bundle list-versions-remote my-files
v0.1.0
```

The registry does not say which packages are bundles, so `list-remote` lists everything in the repository. Here `my-tool` is a binary.

## Pull it

```console
$ kpm bundle pull-latest my-files
/Users/you/Library/Application Support/kpm/bundle/my-files/v0.1.0
```

The line it prints is the directory of the bundle. To pull one version, name it:

```console
$ kpm bundle pull-version my-files v0.1.0
```

A pull checks the download against its checksum, as it does for a binary, and then checks that every file the bundle says it has is there. If anything is wrong, nothing is kept.

Bundles and binaries are stored apart, so a bundle never replaces a binary of the same name.

## Look inside

Every bundle has a `manifest.json` at the top that lists its files, each with a name and a path:

```json
{
  "files": [
    { "name": "notes.txt", "path": "docs/notes.txt" },
    { "name": "convert", "path": "linux/convert" },
    { "name": "convert", "path": "macos/convert" }
  ]
}
```

These names and paths are what you give to the commands below.

## Find a file

```console
$ kpm bundle yield-path my-files notes.txt
/Users/you/Library/Application Support/kpm/bundle/my-files/v0.1.0/docs/notes.txt
```

When more than one file has the name, kpm does not guess:

```console
$ kpm bundle yield-path my-files convert
Error: the local bundle `my-files` has more than one file `convert`, ask for one by its path: linux/convert, macos/convert
```

Ask again with the path:

```console
$ kpm bundle yield-path my-files macos/convert
/Users/you/Library/Application Support/kpm/bundle/my-files/v0.1.0/macos/convert
```

This looks in the latest version in the local store. Add `--version v0.1.0` to look in another.

## Run a file

```console
$ kpm bundle run my-files macos/convert --help
```

Everything after the file is handed to it untouched, and kpm exits with the file's own exit code. To run one version, put `--version` before the bundle's name:

```console
$ kpm bundle run --version v0.1.0 my-files macos/convert --help
```

kpm does not choose a build for your machine here, as it does for a binary. A bundle is the same on every platform, so one with tools for several has a file for each, and you name the one for yours.

## Remove a version

```console
$ kpm bundle delete my-files v0.1.0
deleted my-files v0.1.0
```

When you delete the last version of a bundle, the bundle's directory goes with it.

## Check it worked

List what is in the local store:

```console
$ kpm bundle list-local
my-files
$ kpm bundle list-versions-local my-files
v0.1.0
```

To publish a bundle of your own, see [What a Repository Has to Hold](../reference/repository.md#bundles).
