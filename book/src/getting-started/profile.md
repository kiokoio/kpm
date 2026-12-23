# Create a Profile

A profile tells kpm where binaries and bundles come from. For Google Artifact Registry that is three things: the project, the location, and the repository.

## Find the three values

If you can already list the repository with `gcloud`, you have them. The location and repository are what you pass to the command, and the project is on the line it prints first:

```console
$ gcloud artifacts packages list --repository my-repository --location europe-west2
Listing items under project my-project, location europe-west2, repository my-repository.

PACKAGE  CREATE_TIME          UPDATE_TIME          ANNOTATIONS
my-tool  2026-11-17T20:13:34  2026-11-17T20:14:05
```

## Create it

Give the profile any name you like. This one is called `releases`:

```console
$ kpm profile google create releases --project my-project --location europe-west2 --repository my-repository
created the google profile releases
```

## Select it

Creating a profile does not select it. The selected profile is the one commands use when you do not name one:

```console
$ kpm profile google select releases
selected the google profile releases
```

`list` shows every profile, with `*` beside the selected one:

```console
$ kpm profile google list
* releases
```

## More than one profile

You can have as many profiles as you have repositories, for example one for releases and one for test builds. Any command that talks to the registry takes `--profile` to use one that is not selected:

```console
$ kpm bin list-remote --profile test-builds
```

The other profile commands:

| Command | Does |
|---|---|
| `kpm profile google get [name]` | shows what a profile points at (the selected one if no name) |
| `kpm profile google edit <name> ...` | replaces what a profile points at |
| `kpm profile google delete <name>` | removes a profile |
| `kpm profile google selected` | prints the name of the selected profile |

## Check it worked

Ask the registry what it holds. This uses both your login and your profile, so if it prints package names, both are right:

```console
$ kpm bin list-remote
my-tool
```

If you get an error instead, see [When Something Goes Wrong](../reference/troubleshooting.md).

Next: [pull a binary](pull.md).
