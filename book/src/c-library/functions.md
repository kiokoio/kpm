# Functions

Every function is listed here with what it does. The exact signatures and argument rules are in `kpm.h`.

Each function below also has a `_core` form that takes a `KpmStore *` as its first argument. See [two forms of each function](conventions.md#two-forms-of-each-function).

## Housekeeping

| Function | Does |
|---|---|
| `kpm_last_error_message` | gives the message of the last error on this thread |
| `kpm_string_free` | frees a string the library gave out |
| `kpm_string_list_free` | frees a list the library gave out |

## Stores

| Function | Does |
|---|---|
| `kpm_store_new` | opens the default store |
| `kpm_store_at` | opens a store at a directory you choose |
| `kpm_store_path` | gives the directory of a store |
| `kpm_store_free` | frees a store handle; nothing on disk is touched |

## Profiles

| Function | Does | Command |
|---|---|---|
| `kpm_create_google_profile` | saves a profile | `kpm profile google create` |
| `kpm_edit_google_profile` | replaces what a profile points at | `kpm profile google edit` |
| `kpm_delete_profile` | removes a profile | `kpm profile google delete` |
| `kpm_get_google_profile` | reads a profile, or the selected one | `kpm profile google get` |
| `kpm_list_profiles` | names every profile | `kpm profile google list` |
| `kpm_select_profile` | sets the profile used when none is named | `kpm profile google select` |
| `kpm_read_meta` | gives the name of the selected profile | `kpm profile google selected` |

Functions that take a `provider` want `KPM_PROVIDER_GOOGLE`.

## Binaries in the local store

| Function | Does | Command |
|---|---|---|
| `kpm_list_local_packages` | names the packages in the store | `kpm bin list-local` |
| `kpm_list_local_versions` | names the local versions of a package | `kpm bin list-versions-local` |
| `kpm_yield_path` | gives the path of a binary | `kpm bin yield-path` |
| `kpm_run_inherited_stdio` | runs a binary and waits for it | `kpm bin run` |
| `kpm_delete_package` | removes a version | `kpm bin delete` |
| `kpm_create_package` | makes the directory of a version, to fill by hand | `kpm bin create` |

## Binaries on a registry

| Function | Does | Command |
|---|---|---|
| `kpm_blocking_list_remote_packages` | names the packages in a repository | `kpm bin list-remote` |
| `kpm_blocking_list_remote_versions` | names the versions of a package | `kpm bin list-versions-remote` |
| `kpm_blocking_pull_version` | downloads, checks and unpacks one version | `kpm bin pull-version` |
| `kpm_blocking_pull_latest` | the same, for the newest version | `kpm bin pull-latest` |
| `kpm_blocking_push_version` | packs a binary and puts it on the registry | `kpm bin push` |

These wait for the registry. Their plain forms sign in as you, with the credentials `gcloud auth application-default login` writes.

## Bundles in the local store

A [bundle](../getting-started/bundles.md) is a directory of files kept as one package.

| Function | Does | Command |
|---|---|---|
| `kpm_list_local_bundles` | names the bundles in the store | `kpm bundle list-local` |
| `kpm_list_local_bundle_versions` | names the local versions of a bundle | `kpm bundle list-versions-local` |
| `kpm_yield_bundle_path` | gives the path of a file of a bundle | `kpm bundle yield-path` |
| `kpm_run_bundle_inherited_stdio` | runs a file of a bundle and waits for it | `kpm bundle run` |
| `kpm_delete_bundle` | removes a version | `kpm bundle delete` |
| `kpm_create_bundle` | makes the directory of a version, to fill by hand | `kpm bundle create` |

## Bundles on a registry

| Function | Does | Command |
|---|---|---|
| `kpm_blocking_pull_bundle_version` | downloads, checks and unpacks one version | `kpm bundle pull-version` |
| `kpm_blocking_pull_latest_bundle` | the same, for the newest version | `kpm bundle pull-latest` |
| `kpm_blocking_push_bundle_version` | packs a directory and puts it on the registry | `kpm bundle push` |

The pulls give the path of the bundle's directory. To see what a registry holds, use `kpm_blocking_list_remote_packages` and `kpm_blocking_list_remote_versions`, which cover bundles and binaries alike.
