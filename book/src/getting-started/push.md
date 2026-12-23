# Push Your Own

`kpm bin push` and `kpm bundle push` put a binary or a directory on the registry, laid out the way a pull expects to find it.

## What you need

- **Permission to write to the repository.** Reading is not enough: ask its owner for the Artifact Registry Writer role.
- **A profile** pointing at the repository, which has to be of the **generic** format. It is the same [profile](profile.md) you pull with.

## Push a binary

Give the package, the version, and the path of the binary:

```console
$ kpm bin push my-tool v0.1.2 target/release/my-tool
pushed my-tool v0.1.2 for aarch64-apple-darwin
```

The file can be called anything; it is pushed under the package's name and marked as executable. The package is created if it is not there yet.

kpm takes the binary to be built for the machine you are on. It does not look inside to check, so say so when it was built for another:

```console
$ kpm bin push my-tool v0.1.2 build/my-tool-linux --target x86_64-unknown-linux-gnu
pushed my-tool v0.1.2 for x86_64-unknown-linux-gnu
```

A version holds one binary for each [target](../reference/repository.md#targets), so push once for each you build. Windows binaries cannot be pushed yet.

## Push a bundle

Give the bundle, the version, and the path of the directory:

```console
$ kpm bundle push my-files v0.1.0 path/to/my-files
pushed my-files v0.1.0
```

What is pushed depends on whether there is a `manifest.json` at the top of the directory:

- **Without one,** every file is pushed except hidden ones, which are those whose name, or a directory they are in, starts with a dot (`.env`, `.git`). The bundle is given a manifest listing them. Your directory is not changed.
- **With one,** the files it lists are pushed and nothing else is. Use this to leave files out, or to push a hidden one. See [the format](../reference/repository.md#bundles).

A file that is executable in the directory (`chmod +x`) can be run once it is pulled.

## A version is pushed once

What is on the registry is never replaced:

```console
$ kpm bin push my-tool v0.1.2 target/release/my-tool
Error: `my-tool-v0.1.2-aarch64-apple-darwin.tar.gz` is already on the registry
```

Push the change as a new version. If a push was cut short, run the same command again with the same files and it is finished.

Choose version names in lowercase, such as `v0.1.2`, and do not call one `latest`: Artifact Registry refuses both.

## From a program

The [C library](../c-library/functions.md) and the [Python](../wrappers/python.md#push) and [Node](../wrappers/node.md#push) wrappers can push too.

## Check it worked

```console
$ kpm bin list-versions-remote my-tool
v0.1.2
$ kpm bin pull-version my-tool v0.1.2
/Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
```
