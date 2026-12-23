'use strict';

/**
 * Finds and loads the kpm C library, and holds the plumbing every call shares.
 *
 * The library is looked for, in order, at:
 *
 * 1. the file the environment variable KPM_LIB_PATH names
 * 2. ~/.local/lib, where scripts/install_lib.sh puts it
 * 3. /usr/local/lib
 * 4. wherever the system looks for libraries
 */

const os = require('node:os');
const path = require('node:path');
const koffi = require('koffi');
const errors = require('./errors');

/** The environment variable naming the library file to load. */
const LIBRARY_PATH_ENV = 'KPM_LIB_PATH';

/** Gives the file name of the library on this platform. */
function libraryFileName() {
  if (process.platform === 'darwin') return 'libkpm_lib.dylib';
  if (process.platform === 'win32') return 'kpm_lib.dll';
  return 'libkpm_lib.so';
}

/** Lists where the library is looked for, in order. */
function candidates() {
  const name = libraryFileName();
  const named = process.env[LIBRARY_PATH_ENV];
  // a path that was asked for is the only one tried, so a wrong one is not hidden
  if (named) return [named];
  return [
    path.join(os.homedir(), '.local', 'lib', name),
    path.join('/usr/local/lib', name),
    // a bare name is left to the system's own search
    name,
  ];
}

// the arguments of every function in kpm.h that returns a status, as koffi reads them; a
// string given back is taken as a bare pointer so that it can be freed afterwards
const STORE = 'const KpmStore *store';
const REGISTRY = 'const char *registry_host, const char *token';
const GOOGLE = 'const char *project, const char *location, const char *repository, const char *name';
const OUT_TEXT = '_Out_ void **out';
const OUT_LIST = '_Out_ KpmStringList *out';
const RUN = 'const char *package, const char *version, const char **args, size_t args_len, _Out_ int32_t *out_exit_code';
const RUN_FILE = RUN.replace('const char **args', 'const char *file_name, const char **args');
const GET = 'const char *name, _Out_ void **out_project, _Out_ void **out_location, _Out_ void **out_repository';
const VERSION = 'uint32_t provider, const char *profile_name, const char *package, const char *version';
const PUSH = `${VERSION}, const char *target, const char *binary`;
const PUSH_DIRECTORY = `${VERSION}, const char *directory`;
const SIGNATURES = {
  kpm_store_new: '_Out_ KpmStore **out_store',
  kpm_store_at: 'const char *base_path, _Out_ KpmStore **out_store',
  kpm_store_path: `${STORE}, ${OUT_TEXT}`,
  kpm_create_google_profile: GOOGLE,
  kpm_create_google_profile_core: `${STORE}, ${GOOGLE}`,
  kpm_edit_google_profile: GOOGLE,
  kpm_edit_google_profile_core: `${STORE}, ${GOOGLE}`,
  kpm_delete_profile: 'uint32_t provider, const char *name',
  kpm_delete_profile_core: `${STORE}, uint32_t provider, const char *name`,
  kpm_get_google_profile: GET,
  kpm_get_google_profile_core: `${STORE}, ${GET}`,
  kpm_list_profiles: `uint32_t provider, ${OUT_LIST}`,
  kpm_list_profiles_core: `${STORE}, uint32_t provider, ${OUT_LIST}`,
  kpm_select_profile: 'uint32_t provider, const char *name',
  kpm_select_profile_core: `${STORE}, uint32_t provider, const char *name`,
  kpm_read_meta: `uint32_t provider, ${OUT_TEXT}`,
  kpm_read_meta_core: `${STORE}, uint32_t provider, ${OUT_TEXT}`,
  kpm_create_package: `const char *package, const char *version, ${OUT_TEXT}`,
  kpm_create_package_core: `${STORE}, const char *package, const char *version, ${OUT_TEXT}`,
  kpm_delete_package: 'const char *package, const char *version',
  kpm_delete_package_core: `${STORE}, const char *package, const char *version`,
  kpm_list_local_packages: OUT_LIST,
  kpm_list_local_packages_core: `${STORE}, ${OUT_LIST}`,
  kpm_list_local_versions: `const char *package, ${OUT_LIST}`,
  kpm_list_local_versions_core: `${STORE}, const char *package, ${OUT_LIST}`,
  kpm_yield_path: `const char *package, const char *version, ${OUT_TEXT}`,
  kpm_yield_path_core: `${STORE}, const char *package, const char *version, ${OUT_TEXT}`,
  kpm_run_inherited_stdio: RUN,
  kpm_run_inherited_stdio_core: `${STORE}, ${RUN}`,
  kpm_blocking_list_remote_packages: `uint32_t provider, const char *profile_name, ${OUT_LIST}`,
  kpm_blocking_list_remote_packages_core: `${STORE}, uint32_t provider, const char *profile_name, ${REGISTRY}, ${OUT_LIST}`,
  kpm_blocking_list_remote_versions: `uint32_t provider, const char *profile_name, const char *package, ${OUT_LIST}`,
  kpm_blocking_list_remote_versions_core: `${STORE}, uint32_t provider, const char *profile_name, const char *package, ${REGISTRY}, ${OUT_LIST}`,
  kpm_blocking_pull_version: `uint32_t provider, const char *profile_name, const char *package, const char *version, ${OUT_TEXT}`,
  kpm_blocking_pull_version_core: `${STORE}, uint32_t provider, const char *profile_name, const char *package, const char *version, ${REGISTRY}, ${OUT_TEXT}`,
  kpm_blocking_pull_latest: `uint32_t provider, const char *profile_name, const char *package, ${OUT_TEXT}`,
  kpm_blocking_pull_latest_core: `${STORE}, uint32_t provider, const char *profile_name, const char *package, ${REGISTRY}, ${OUT_TEXT}`,
  kpm_blocking_push_version: PUSH,
  kpm_blocking_push_version_core: `${STORE}, ${PUSH}, ${REGISTRY}`,
  kpm_create_bundle: `const char *package, const char *version, ${OUT_TEXT}`,
  kpm_create_bundle_core: `${STORE}, const char *package, const char *version, ${OUT_TEXT}`,
  kpm_delete_bundle: 'const char *package, const char *version',
  kpm_delete_bundle_core: `${STORE}, const char *package, const char *version`,
  kpm_list_local_bundles: OUT_LIST,
  kpm_list_local_bundles_core: `${STORE}, ${OUT_LIST}`,
  kpm_list_local_bundle_versions: `const char *package, ${OUT_LIST}`,
  kpm_list_local_bundle_versions_core: `${STORE}, const char *package, ${OUT_LIST}`,
  kpm_yield_bundle_path: `const char *package, const char *version, const char *file_name, ${OUT_TEXT}`,
  kpm_yield_bundle_path_core: `${STORE}, const char *package, const char *version, const char *file_name, ${OUT_TEXT}`,
  kpm_run_bundle_inherited_stdio: RUN_FILE,
  kpm_run_bundle_inherited_stdio_core: `${STORE}, ${RUN_FILE}`,
  kpm_blocking_pull_bundle_version: `uint32_t provider, const char *profile_name, const char *package, const char *version, ${OUT_TEXT}`,
  kpm_blocking_pull_bundle_version_core: `${STORE}, uint32_t provider, const char *profile_name, const char *package, const char *version, ${REGISTRY}, ${OUT_TEXT}`,
  kpm_blocking_pull_latest_bundle: `uint32_t provider, const char *profile_name, const char *package, ${OUT_TEXT}`,
  kpm_blocking_pull_latest_bundle_core: `${STORE}, uint32_t provider, const char *profile_name, const char *package, ${REGISTRY}, ${OUT_TEXT}`,
  kpm_blocking_push_bundle_version: PUSH_DIRECTORY,
  kpm_blocking_push_bundle_version_core: `${STORE}, ${PUSH_DIRECTORY}, ${REGISTRY}`,
};

let loaded = null;

/**
 * Gives the functions of the library, loading it the first time it is asked for.
 *
 * @returns {Record<string, Function>} every function of kpm.h, by name
 * @throws {LibraryNotFoundError} the library is at none of the places looked
 */
function library() {
  if (loaded) return loaded;
  const tried = candidates();
  let handle = null;
  for (const candidate of tried) {
    try {
      handle = koffi.load(candidate);
      break;
    } catch {
      // the next place is tried
    }
  }
  if (!handle) {
    throw new errors.classes.LibraryNotFoundError(
      `could not load the kpm C library; looked at: ${tried.join(', ')}. ` +
        `Install it with scripts/install_lib.sh, or set ${LIBRARY_PATH_ENV} to the file.`,
    );
  }

  koffi.opaque('KpmStore');
  koffi.struct('KpmStringList', { items: 'void *', len: 'size_t' });
  const functions = {};
  for (const [name, parameters] of Object.entries(SIGNATURES)) {
    functions[name] = handle.func(`int32_t ${name}(${parameters})`);
  }
  functions.kpm_last_error_message = handle.func('const char *kpm_last_error_message()');
  functions.kpm_string_free = handle.func('void kpm_string_free(void *string)');
  functions.kpm_string_list_free = handle.func(
    'void kpm_string_list_free(_Inout_ KpmStringList *list)',
  );
  functions.kpm_store_free = handle.func('void kpm_store_free(KpmStore *store)');
  loaded = functions;
  return loaded;
}

/**
 * Checks text on its way to the library, keeping null and undefined as "left out".
 *
 * @param {string | null | undefined} value the text
 * @param {string} argument the name of the argument, for the error
 * @returns {string | null} the text, or null when it was left out
 */
function text(value, argument) {
  if (value === null || value === undefined) return null;
  if (typeof value !== 'string') {
    throw new TypeError(`\`${argument}\` has to be a string, not ${typeof value}`);
  }
  if (value.includes('\0')) {
    throw new TypeError(`\`${argument}\` holds a NUL character`);
  }
  return value;
}

/**
 * Checks text that may not be left out.
 *
 * @param {string} value the text
 * @param {string} argument the name of the argument, for the error
 * @returns {string} the text
 */
function requiredText(value, argument) {
  if (value === null || value === undefined) {
    throw new TypeError(`\`${argument}\` is required`);
  }
  return text(value, argument);
}

/** Throws the error of a status that is not OK, with the library's message. */
function check(status) {
  if (status === 0) return;
  const message = library().kpm_last_error_message() ?? `kpm failed with status ${status}`;
  const ErrorClass = errors.byStatus[status] ?? errors.classes.KpmError;
  throw new ErrorClass(status, message);
}

/** Calls a function of the library that gives nothing back. */
function call(name, ...args) {
  check(library()[name](...args));
}

/** Copies a string the library gave out, and frees the library's copy. */
function takeText(pointer) {
  if (pointer === null || pointer === undefined) return null;
  try {
    return koffi.decode(pointer, 'char', -1);
  } finally {
    library().kpm_string_free(pointer);
  }
}

/**
 * Calls a function whose last argument is a string it gives back.
 *
 * @returns {string | null} the string, or null when the function left it unset
 */
function callForText(name, ...args) {
  const out = [null];
  check(library()[name](...args, out));
  return takeText(out[0]);
}

/**
 * Calls a function whose last argument is a list of strings it gives back.
 *
 * @returns {string[]} the strings
 */
function callForList(name, ...args) {
  const out = {};
  check(library()[name](...args, out));
  try {
    const count = Number(out.len);
    if (count === 0) return [];
    return koffi
      .decode(out.items, koffi.array('void *', count))
      .map((item) => koffi.decode(item, 'char', -1));
  } finally {
    library().kpm_string_list_free(out);
  }
}

module.exports = {
  LIBRARY_PATH_ENV,
  call,
  callForList,
  callForText,
  check,
  library,
  libraryFileName,
  requiredText,
  takeText,
  text,
};
