# Pull a Binary

## See what there is

List the packages in the repository, then the versions of the one you want:

```console
$ kpm bin list-remote
my-tool
$ kpm bin list-versions-remote my-tool
v0.1.1
v0.1.2
```

## Pull the latest version

```console
$ kpm bin pull-latest my-tool
/Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
```

The line it prints is the full path of the binary on your machine.

"Latest" is worked out by comparing versions as numbers, so `v0.10.0` is newer than `v0.9.0`, and a pre-release such as `v1.0.0-rc.1` is older than `v1.0.0`.

## Pull one version

```console
$ kpm bin pull-version my-tool v0.1.1
/Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.1/my-tool
```

Both versions are now on your machine, in separate directories. Pulling one never replaces another.

## What a pull does

1. **Picks the build for your machine.** kpm looks at your operating system and processor and asks for that archive, for example `my-tool-v0.1.2-aarch64-apple-darwin.tar.gz`.
2. **Downloads it.**
3. **Checks it.** The registry holds a SHA-256 checksum beside every archive. kpm downloads that too and compares. If they differ, the pull fails and nothing is kept.
4. **Unpacks it** into the local store and removes the archive.

A version that is already in the store is not downloaded again; the pull prints its path straight away.

If a pull fails at any step, the half-finished version is removed, so it is always safe to run the same command again.

## Check it worked

List what is in the local store:

```console
$ kpm bin list-local
my-tool
$ kpm bin list-versions-local my-tool
v0.1.1
v0.1.2
```

Next: [run it](run.md).
