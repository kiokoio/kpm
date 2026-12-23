# The Local Store

Everything kpm keeps on your machine is in one directory.

## Where it is

| Platform | Location |
|---|---|
| macOS | `~/Library/Application Support/kpm` |
| Linux | `~/.local/share/kpm` |
| Windows | `%LOCALAPPDATA%\kpm` |

Set the environment variable `KPM_HOME` to keep it somewhere else:

```console
$ KPM_HOME=/tmp/kpm-scratch kpm bin list-local
```

That is also a simple way to try kpm without touching your real store.

## What is in it

```text
kpm/
  bin/
    my-tool/
      v0.1.1/
        my-tool
      v0.1.2/
        my-tool
  bundle/
    my-files/
      v0.1.0/
        manifest.json        the name and path of each file
        docs/
          notes.txt
  profiles/
    google/
      metadata.json          which profile is selected
      releases/
        profile.json         the project, location and repository
```

- **`bin/<package>/<version>/`** holds the unpacked contents of one pulled version.
- **`bundle/<package>/<version>/`** holds the files of one pulled bundle and its `manifest.json`.
- **`profiles/<provider>/<name>/profile.json`** holds one profile.
- **`profiles/<provider>/metadata.json`** records which profile is selected.

No credentials are kept here. The Google login stays in the file `gcloud` wrote.

## Clearing it

Deleting the directory removes every pulled binary and bundle and every profile. kpm creates what it needs again the next time you use it.
