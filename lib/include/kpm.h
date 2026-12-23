/*
 * kpm.h - the C interface of kpm, a package manager for binaries.
 *
 * Link against the kpm_lib dynamic library (libkpm_lib.so, libkpm_lib.dylib or kpm_lib.dll).
 *
 * Statuses
 *   Every function returns a status: KPM_OK, or one of the KPM_ERROR_ codes. After an
 *   error, kpm_last_error_message() gives the message for the calling thread.
 *
 * Text
 *   Text passed in is NUL-terminated UTF-8, and is only read during the call. An argument
 *   may be NULL only where its description says so.
 *
 * Outputs
 *   A function gives text back through an output pointer. The library allocates it and the
 *   caller gives it back: a string with kpm_string_free(), a list with
 *   kpm_string_list_free(). Every output is set to NULL (or an empty list) at the start of a
 *   call, so after an error there is nothing to free.
 *
 * Stores
 *   Each function comes in two forms. The plain form uses the default store: the directory
 *   KPM_HOME names, else the usual place for the platform. The _core form takes a store
 *   handle as its first argument, for a caller that keeps its binaries and profiles somewhere
 *   of its own. The _core forms that talk to a registry also take the registry's address and
 *   a bearer token, where the plain forms use the real registry and the user's own login.
 *
 * Threads
 *   The functions may be called from any thread. The last error is kept per thread. Two
 *   calls that change the same store at the same time are not kept apart by the library.
 *
 * Blocking
 *   The kpm_blocking_ functions wait for the registry. They must not be called from inside
 *   an async runtime.
 */
#ifndef KPM_H
#define KPM_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ---- Statuses ---------------------------------------------------------------------- */

/* The call did what it was asked. */
#define KPM_OK 0
/* An argument was NULL where it may not be, was not UTF-8, or was not a valid name. */
#define KPM_ERROR_INVALID_ARGUMENT 1
/* The profile, package, version, binary or file of a bundle asked for is not there. */
#define KPM_ERROR_NOT_FOUND 2
/* The local store could not be read or written, or the binary could not be started. */
#define KPM_ERROR_IO 3
/* No credentials for the registry could be had. */
#define KPM_ERROR_CREDENTIALS 4
/* The registry could not be reached, or it refused the request. */
#define KPM_ERROR_REQUEST 5
/* A download does not match its checksum, or the checksum could not be read. */
#define KPM_ERROR_CHECKSUM 6
/*
 * This machine is not a supported target, or the registry holds nothing to give, or a pulled
 * bundle does not hold the files its manifest lists, or what is being pushed cannot be packed.
 */
#define KPM_ERROR_UNSUPPORTED 7
/* What is being pushed is already on the registry, where a version never changes. */
#define KPM_ERROR_ALREADY_EXISTS 8
/* The library hit a bug. Nothing is known about how far the call got. */
#define KPM_ERROR_PANIC 99

/*
 * The message of the last error on the calling thread, or NULL when the last call on this
 * thread succeeded. The text belongs to the library: do not free it, and copy it if it is
 * needed after the next kpm call on the same thread.
 */
const char *kpm_last_error_message(void);

/* ---- Providers --------------------------------------------------------------------- */

/* Google Artifact Registry. */
#define KPM_PROVIDER_GOOGLE 0u

/* ---- Text given back --------------------------------------------------------------- */

/* A list of strings the library gave out. */
typedef struct KpmStringList {
    /* The strings, or NULL when there are none. */
    char **items;
    /* How many strings there are. */
    size_t len;
} KpmStringList;

/* Frees a string the library gave out. NULL is allowed. */
void kpm_string_free(char *string);

/* Frees a list the library gave out and empties it, so a second call does nothing. */
void kpm_string_list_free(KpmStringList *list);

/* ---- Stores ------------------------------------------------------------------------ */

/* A store. Only ever held as a pointer. */
typedef struct KpmStore KpmStore;

/* Opens the default store. Free the handle with kpm_store_free(). */
int32_t kpm_store_new(KpmStore **out_store);

/* Opens a store at base_path. Nothing is created until the store is written to. */
int32_t kpm_store_at(const char *base_path, KpmStore **out_store);

/* Gives the directory of a store. Free out_path with kpm_string_free(). */
int32_t kpm_store_path(const KpmStore *store, char **out_path);

/* Frees a store handle. NULL is allowed. Nothing on disk is touched. */
void kpm_store_free(KpmStore *store);

/* ---- Profiles ---------------------------------------------------------------------- */

/*
 * A profile is a named pointer at one repository on a registry. For Google that is a
 * project, a location (such as "europe-west2") and a repository.
 */

/* Saves a Google profile under name, replacing one of the same name. */
int32_t kpm_create_google_profile(const char *project, const char *location,
                                  const char *repository, const char *name);
int32_t kpm_create_google_profile_core(const KpmStore *store, const char *project,
                                       const char *location, const char *repository,
                                       const char *name);

/* Replaces what an existing Google profile points at. KPM_ERROR_NOT_FOUND if it is not there. */
int32_t kpm_edit_google_profile(const char *project, const char *location,
                                const char *repository, const char *name);
int32_t kpm_edit_google_profile_core(const KpmStore *store, const char *project,
                                     const char *location, const char *repository,
                                     const char *name);

/* Deletes a profile. When it is the selected profile, none is selected afterwards. */
int32_t kpm_delete_profile(uint32_t provider, const char *name);
int32_t kpm_delete_profile_core(const KpmStore *store, uint32_t provider, const char *name);

/*
 * Reads a Google profile. name may be NULL for the selected profile. Free each of the three
 * outputs with kpm_string_free().
 */
int32_t kpm_get_google_profile(const char *name, char **out_project, char **out_location,
                               char **out_repository);
int32_t kpm_get_google_profile_core(const KpmStore *store, const char *name,
                                    char **out_project, char **out_location,
                                    char **out_repository);

/* Lists the names of a provider's profiles, in alphabetical order. */
int32_t kpm_list_profiles(uint32_t provider, KpmStringList *out_names);
int32_t kpm_list_profiles_core(const KpmStore *store, uint32_t provider,
                               KpmStringList *out_names);

/* Selects the profile used when none is named. The profile has to exist. */
int32_t kpm_select_profile(uint32_t provider, const char *name);
int32_t kpm_select_profile_core(const KpmStore *store, uint32_t provider, const char *name);

/*
 * Reads which profile is selected. out_selected is left NULL, with KPM_OK, when none is.
 * Free it with kpm_string_free().
 */
int32_t kpm_read_meta(uint32_t provider, char **out_selected);
int32_t kpm_read_meta_core(const KpmStore *store, uint32_t provider, char **out_selected);

/* ---- Binaries in the local store ---------------------------------------------------- */

/*
 * Creates the directory of a version of a package and gives its path. A pull does this
 * itself; this is for putting a binary in the store by hand.
 */
int32_t kpm_create_package(const char *package, const char *version, char **out_path);
int32_t kpm_create_package_core(const KpmStore *store, const char *package,
                                const char *version, char **out_path);

/* Deletes a version of a package. The package's directory goes with its last version. */
int32_t kpm_delete_package(const char *package, const char *version);
int32_t kpm_delete_package_core(const KpmStore *store, const char *package,
                                const char *version);

/* Lists the names of the packages in the store, in alphabetical order. */
int32_t kpm_list_local_packages(KpmStringList *out_packages);
int32_t kpm_list_local_packages_core(const KpmStore *store, KpmStringList *out_packages);

/* Lists the versions of a package in the store. */
int32_t kpm_list_local_versions(const char *package, KpmStringList *out_versions);
int32_t kpm_list_local_versions_core(const KpmStore *store, const char *package,
                                     KpmStringList *out_versions);

/*
 * Gives the full path of a package's binary, so it can be run directly. version may be NULL
 * for the latest local version.
 */
int32_t kpm_yield_path(const char *package, const char *version, char **out_path);
int32_t kpm_yield_path_core(const KpmStore *store, const char *package, const char *version,
                            char **out_path);

/*
 * Runs a package's binary with the caller's standard input, output and error, and waits for
 * it to finish. version may be NULL for the latest local version, and args may be NULL when
 * args_len is 0.
 *
 * The binary failing is not an error of this call: the status is KPM_OK and out_exit_code
 * holds the binary's exit code, or -1 when it was stopped by a signal.
 */
int32_t kpm_run_inherited_stdio(const char *package, const char *version,
                                const char *const *args, size_t args_len,
                                int32_t *out_exit_code);
int32_t kpm_run_inherited_stdio_core(const KpmStore *store, const char *package,
                                     const char *version, const char *const *args,
                                     size_t args_len, int32_t *out_exit_code);

/* ---- Binaries on a registry --------------------------------------------------------- */

/*
 * In all of these, profile_name may be NULL for the provider's selected profile. The plain
 * forms read the profile from the default store and sign in as the user (for Google: the
 * credentials `gcloud auth application-default login` writes).
 */

/* Lists the names of the packages in a profile's repository. */
int32_t kpm_blocking_list_remote_packages(uint32_t provider, const char *profile_name,
                                          KpmStringList *out_packages);
int32_t kpm_blocking_list_remote_packages_core(const KpmStore *store, uint32_t provider,
                                               const char *profile_name,
                                               const char *registry_host, const char *token,
                                               KpmStringList *out_packages);

/* Lists the versions of a package in a profile's repository. */
int32_t kpm_blocking_list_remote_versions(uint32_t provider, const char *profile_name,
                                          const char *package, KpmStringList *out_versions);
int32_t kpm_blocking_list_remote_versions_core(const KpmStore *store, uint32_t provider,
                                               const char *profile_name, const char *package,
                                               const char *registry_host, const char *token,
                                               KpmStringList *out_versions);

/*
 * Pulls one version of a package for this machine: downloads it, checks it against its
 * published checksum, unpacks it, and gives the path of its binary. A version already in
 * the store is not pulled again. A failed pull leaves nothing behind.
 */
int32_t kpm_blocking_pull_version(uint32_t provider, const char *profile_name,
                                  const char *package, const char *version, char **out_path);
int32_t kpm_blocking_pull_version_core(const KpmStore *store, uint32_t provider,
                                       const char *profile_name, const char *package,
                                       const char *version, const char *registry_host,
                                       const char *token, char **out_path);

/* Pulls the latest version of a package on the registry, as kpm_blocking_pull_version does. */
int32_t kpm_blocking_pull_latest(uint32_t provider, const char *profile_name,
                                 const char *package, char **out_path);
int32_t kpm_blocking_pull_latest_core(const KpmStore *store, uint32_t provider,
                                      const char *profile_name, const char *package,
                                      const char *registry_host, const char *token,
                                      char **out_path);

/*
 * Pushes a binary as a version of a package, and waits until the registry has it. target is
 * the machine it was built for, such as "aarch64-apple-darwin" or "x86_64-unknown-linux-gnu",
 * or NULL for this machine's own. The file at binary may have any name.
 *
 * A version holds one binary for each target, so push once for each. One already on the
 * registry is never replaced: that is KPM_ERROR_ALREADY_EXISTS. Binaries for Windows cannot
 * be pushed yet: those are KPM_ERROR_UNSUPPORTED.
 */
int32_t kpm_blocking_push_version(uint32_t provider, const char *profile_name,
                                  const char *package, const char *version, const char *target,
                                  const char *binary);
int32_t kpm_blocking_push_version_core(const KpmStore *store, uint32_t provider,
                                       const char *profile_name, const char *package,
                                       const char *version, const char *target,
                                       const char *binary, const char *registry_host,
                                       const char *token);

/* ---- Bundles in the local store ----------------------------------------------------- */

/*
 * A bundle is a directory of files kept as one package. The manifest.json at the top of it
 * gives the name and the path of each file: {"files": [{"name": ..., "path": ...}]}. Bundles
 * and binaries are kept apart, so one of each may have the same name.
 *
 * Where a function takes a file_name, it is the name of a file in the manifest, or its path
 * there when more than one file has the name. A name more than one file has is
 * KPM_ERROR_INVALID_ARGUMENT, with the paths to choose from in the message.
 */

/*
 * Creates the directory of a version of a bundle and gives its path. A pull does this
 * itself; this is for putting a bundle in the store by hand.
 */
int32_t kpm_create_bundle(const char *package, const char *version, char **out_path);
int32_t kpm_create_bundle_core(const KpmStore *store, const char *package, const char *version,
                               char **out_path);

/* Deletes a version of a bundle. The bundle's directory goes with its last version. */
int32_t kpm_delete_bundle(const char *package, const char *version);
int32_t kpm_delete_bundle_core(const KpmStore *store, const char *package, const char *version);

/* Lists the names of the bundles in the store, in alphabetical order. */
int32_t kpm_list_local_bundles(KpmStringList *out_bundles);
int32_t kpm_list_local_bundles_core(const KpmStore *store, KpmStringList *out_bundles);

/* Lists the versions of a bundle in the store. */
int32_t kpm_list_local_bundle_versions(const char *package, KpmStringList *out_versions);
int32_t kpm_list_local_bundle_versions_core(const KpmStore *store, const char *package,
                                            KpmStringList *out_versions);

/* Gives the full path of a file of a bundle. version may be NULL for the latest local version. */
int32_t kpm_yield_bundle_path(const char *package, const char *version, const char *file_name,
                              char **out_path);
int32_t kpm_yield_bundle_path_core(const KpmStore *store, const char *package,
                                   const char *version, const char *file_name, char **out_path);

/*
 * Runs a file of a bundle, as kpm_run_inherited_stdio does a binary. The file has to be marked
 * as executable in the bundle's archive.
 */
int32_t kpm_run_bundle_inherited_stdio(const char *package, const char *version,
                                       const char *file_name, const char *const *args,
                                       size_t args_len, int32_t *out_exit_code);
int32_t kpm_run_bundle_inherited_stdio_core(const KpmStore *store, const char *package,
                                            const char *version, const char *file_name,
                                            const char *const *args, size_t args_len,
                                            int32_t *out_exit_code);

/* ---- Bundles on a registry ---------------------------------------------------------- */

/*
 * The registry does not say which packages are bundles, so kpm_blocking_list_remote_packages
 * lists both kinds, and kpm_blocking_list_remote_versions gives the versions of either.
 */

/*
 * Pulls one version of a bundle: downloads it, checks it against its published checksum,
 * unpacks it, checks the files in its manifest are there, and gives the path of its
 * directory. A version already in the store is not pulled again. A failed pull leaves nothing
 * behind.
 */
int32_t kpm_blocking_pull_bundle_version(uint32_t provider, const char *profile_name,
                                         const char *package, const char *version,
                                         char **out_path);
int32_t kpm_blocking_pull_bundle_version_core(const KpmStore *store, uint32_t provider,
                                              const char *profile_name, const char *package,
                                              const char *version, const char *registry_host,
                                              const char *token, char **out_path);

/* Pulls the latest version of a bundle, as kpm_blocking_pull_bundle_version does. */
int32_t kpm_blocking_pull_latest_bundle(uint32_t provider, const char *profile_name,
                                        const char *package, char **out_path);
int32_t kpm_blocking_pull_latest_bundle_core(const KpmStore *store, uint32_t provider,
                                             const char *profile_name, const char *package,
                                             const char *registry_host, const char *token,
                                             char **out_path);

/*
 * Pushes a directory as a version of a bundle, and waits until the registry has it. With a
 * manifest.json at the top of the directory, only the files it lists are pushed. Without one,
 * every file is, except those that are hidden or in a hidden directory, and the bundle is
 * given a manifest listing them. The directory is not changed.
 *
 * A version already on the registry is never replaced: that is KPM_ERROR_ALREADY_EXISTS.
 */
int32_t kpm_blocking_push_bundle_version(uint32_t provider, const char *profile_name,
                                         const char *package, const char *version,
                                         const char *directory);
int32_t kpm_blocking_push_bundle_version_core(const KpmStore *store, uint32_t provider,
                                              const char *profile_name, const char *package,
                                              const char *version, const char *directory,
                                              const char *registry_host, const char *token);

#ifdef __cplusplus
}
#endif

#endif /* KPM_H */
