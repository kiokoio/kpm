# How the Interface Works

Every function in the library follows the same few rules. `kpm.h` states them too, and documents each function.

## Statuses

Every function returns an `int32_t` status.

| Status | Value | Means |
|---|---|---|
| `KPM_OK` | 0 | the call did what it was asked |
| `KPM_ERROR_INVALID_ARGUMENT` | 1 | an argument was `NULL` where it may not be, was not UTF-8, or was not a valid name |
| `KPM_ERROR_NOT_FOUND` | 2 | the profile, package, version, binary or file of a bundle is not there |
| `KPM_ERROR_IO` | 3 | the local store could not be read or written, or the binary could not be started |
| `KPM_ERROR_CREDENTIALS` | 4 | no credentials for the registry could be had |
| `KPM_ERROR_REQUEST` | 5 | the registry could not be reached, or it refused the request |
| `KPM_ERROR_CHECKSUM` | 6 | a download does not match its checksum |
| `KPM_ERROR_UNSUPPORTED` | 7 | this machine is not a supported target, the registry holds nothing to give, a pulled bundle is missing files, or what is being pushed cannot be packed |
| `KPM_ERROR_ALREADY_EXISTS` | 8 | the version being pushed is already on the registry |
| `KPM_ERROR_PANIC` | 99 | the library hit a bug |

After an error, `kpm_last_error_message()` returns the message. These are the same messages the `kpm` command prints, so [When Something Goes Wrong](../reference/troubleshooting.md) applies here too.

The message belongs to the library. Do not free it, and copy it if you need it after your next call, because the next call on the same thread replaces it.

## Text going in

Strings you pass are NUL-terminated UTF-8. The library only reads them during the call, so they can be freed or reused straight after.

An argument may be `NULL` only where the header says so. Where it is allowed it means "the default": a `NULL` version is the latest version, a `NULL` profile name is the selected profile, and a `NULL` target is this machine's own.

## Text coming out

Results come back through output pointers, and the library allocates them. You give them back:

```c
char *path = NULL;
if (kpm_yield_path("my-tool", NULL, &path) == KPM_OK) {
    puts(path);
    kpm_string_free(path);
}
```

Lists come back as a `KpmStringList`, which holds an array and its length:

```c
KpmStringList versions = {0};
if (kpm_list_local_versions("my-tool", &versions) == KPM_OK) {
    for (size_t index = 0; index < versions.len; index++) {
        puts(versions.items[index]);
    }
    kpm_string_list_free(&versions);
}
```

Every output is set to `NULL`, or to an empty list, at the start of a call. So after an error there is nothing to free, and freeing anyway is harmless: both free functions accept `NULL` and an empty list.

## Two forms of each function

Each function comes as a pair.

**The plain form** uses the default store, the same one the `kpm` command uses:

```c
kpm_list_local_packages(&packages);
```

**The `_core` form** takes a store handle first. Use it to keep binaries, bundles and profiles somewhere of your own, for instance in a test:

```c
KpmStore *store = NULL;
kpm_store_at("/tmp/my-store", &store);
kpm_list_local_packages_core(store, &packages);
kpm_store_free(store);
```

The `_core` forms of the registry functions also take the registry's address and a bearer token, where the plain forms use the real registry and your own login. That lets a test point them at a stand-in server.

## Running a binary

`kpm_run_inherited_stdio` waits for the binary to finish. The binary failing is not an error of the call: the status is `KPM_OK` and the binary's exit code is in `out_exit_code`. A status other than `KPM_OK` means the binary could not be found or started.

The binary shares your program's standard output. If your program has printed anything with `printf`, call `fflush(stdout)` before running, or the two outputs can appear out of order.

## Files of a bundle

`kpm_yield_bundle_path` and `kpm_run_bundle_inherited_stdio` take a `file_name`. It is the name of a file in the bundle's `manifest.json`, or its path there:

```c
char *path = NULL;
if (kpm_yield_bundle_path("my-files", NULL, "docs/notes.txt", &path) == KPM_OK) {
    puts(path);
    kpm_string_free(path);
}
```

When more than one file has the name, the status is `KPM_ERROR_INVALID_ARGUMENT` and the message lists their paths. Running a file of a bundle follows the same rules as running a binary.

## Threads and blocking

- The functions can be called from any thread, and the last error is kept per thread.
- The library does not stop two calls from changing the same store at once. If two threads might pull the same version or edit the same profile, arrange that yourself.
- The `kpm_blocking_` functions wait for the registry and can take as long as a download or an upload takes. They must not be called from inside an async runtime.

## Other languages

There are ready-made wrappers for [Python](../wrappers/python.md) and [Node](../wrappers/node.md). Anything else that can load a C library can use this one too, such as Go with cgo. The rules above are all there is to it.
