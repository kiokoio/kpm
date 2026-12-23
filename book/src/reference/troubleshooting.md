# When Something Goes Wrong

kpm prints one line starting with `Error:` and exits with code 1. These are the ones you are most likely to meet.

## `no Google credentials found, run gcloud auth application-default login or set KPM_GOOGLE_ACCESS_TOKEN`

You are not signed in for programs, even if `gcloud` itself works. Run the command in the message. [Sign In to Google](../getting-started/sign-in.md) explains why there are two logins.

On a CI job or a server, where no one can sign in, see [Signing In Without a Person](machines.md).

## `could not read the Google credentials file: ... are not supported`

There is a credentials file, but of a kind kpm cannot use, such as a service account key. [Signing In Without a Person](machines.md) lists what works; the quickest fix is a token in `KPM_GOOGLE_ACCESS_TOKEN`.

## `could not read the Google credentials file: the file's ... is not ...`

The credentials file is for workload identity federation and names a URL kpm will not send a token to: one that is not `https`, or a token endpoint that is not Google's own. A file written by a CI system's login step never does; check where the file came from.

## `the metadata server did not give a token: ...`

The machine is on Google Cloud, but its metadata server answered that it was busy each time kpm asked. Run the command again in a moment.

## `could not get the workload's own token: ...`

The credentials file is for workload identity federation, and the place it names for the workload's token did not give one. In a CI job this usually means the job may not ask for an identity token (on GitHub Actions, it needs the permission `id-token: write`), or the login step ran in an earlier job.

## `no google profile is selected`

A command needed a profile and none is selected. Either select one:

```console
$ kpm profile google select releases
```

or name one on the command with `--profile`.

## `there is no google profile named ...`

The name does not match a profile. `kpm profile google list` shows the ones you have.

## `request to the registry failed: ...`

kpm reached Google and was refused, or could not reach it at all. The rest of the message says which.

- **A 403 status** means your account may not read the repository. Ask its owner for the Artifact Registry Reader role.
- **A 404 status** usually means the project, location or repository in the profile is wrong, or the package or version does not exist. Check with `kpm profile google get`. Pulling a bundle with `kpm bin`, or a binary with `kpm bundle`, gives this too, because their archives are named differently.
- **A connection error** means the machine is offline or something is blocking the request.

## `the registry refused the upload: ...`

kpm reached the registry, and it would not take what you pushed. The rest of the message is the registry's own.

- **A 401 status** means the sign-in was not accepted. Sign in again, or set a new token if you use `KPM_GOOGLE_ACCESS_TOKEN`.
- **A 403 status** means your account may not write to the repository. Ask its owner for the Artifact Registry Writer role.
- **A 404 status** usually means the project, location or repository in the profile is wrong.
- **A 400 status** usually means it does not allow the package or version name, or the repository is not of the generic format.

## `... is already on the registry`

That version has been pushed before, and a version is never replaced. Push under a new version.

## `... does not match its checksum`

The archive that arrived is not the one that was published. Run the pull again; if it happens twice, the archive or its checksum on the registry is wrong and whoever published it needs to know. Nothing is kept from a failed pull.

## `... does not hold a SHA-256 checksum`

The `.sha256` file on the registry is not in the form kpm reads. See [the checksum file](repository.md#the-checksum-file).

## `version ... of the local package ... has no ...`

The archive unpacked, but there is no executable named after the package inside it. See [the archive](repository.md#the-archive).

## `there is no local package named ...`

You tried to use a package that has not been pulled. `kpm bin list-local` shows the binaries in the store, and `kpm bundle list-local` the bundles. The two are kept apart, so a bundle is not found by `kpm bin`, nor a binary by `kpm bundle`.

## `the local bundle ... has more than one file ...`

Files in different directories of the bundle share the name. Ask for one by its path; the message lists them.

## `the local bundle ... has no file ...`

The bundle's `manifest.json` does not list a file with that name or path. Open the manifest to see what it does list; `kpm bundle pull-latest` prints the directory it is in.

## `could not read the bundle's manifest.json: ...` or `the bundle has no file at ...`

The bundle is not whole: its manifest is missing, or lists a file that is not there. From a pull, the archive on the registry is wrong and whoever published it needs to know; the usual cause is archiving the directory instead of its contents. See [bundles](repository.md#bundles). For a bundle already in the store, delete that version and pull it again.

## `Permission denied` from `kpm bundle run`

The file is not marked as executable. Either it is not a program, or it was archived without `chmod +x`.
