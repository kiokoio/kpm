'use strict';

/**
 * Binaries, in the local store and on a registry.
 *
 * Mirrors kpm_core::api::bin_packages. Each function takes `store` in its options to work in
 * a store of the caller's own; without it the default store is used.
 *
 * The functions that talk to a registry wait for it, and normally sign in as the user. Given
 * `store`, `registryHost` and `token` together they use those in place of the default store,
 * the real registry and the user's login, so a test can point them at a stand-in server.
 */

const { call, callForList, callForText, requiredText, text } = require('./library');
const { providerOf } = require('./profiles');
const { storeHandle } = require('./store');

/**
 * Creates the directory of a version of a package. A pull does this itself; this is for
 * putting a binary in the store by hand.
 *
 * @param {string} packageName the name of the package
 * @param {string} version the version of the package
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {string} the path of the directory
 */
function createPackage(packageName, version, options = {}) {
  const names = [requiredText(packageName, 'packageName'), requiredText(version, 'version')];
  const store = storeHandle(options);
  if (store === null) return callForText('kpm_create_package', ...names);
  return callForText('kpm_create_package_core', store, ...names);
}

/**
 * Deletes a version of a package. The package's directory goes with its last version.
 *
 * @param {string} packageName the name of the package
 * @param {string} version the version to delete
 * @param {{ store?: import('./store').Store }} [options]
 * @throws {NotFoundError} the package or the version is not in the store
 */
function deletePackage(packageName, version, options = {}) {
  const names = [requiredText(packageName, 'packageName'), requiredText(version, 'version')];
  const store = storeHandle(options);
  if (store === null) call('kpm_delete_package', ...names);
  else call('kpm_delete_package_core', store, ...names);
}

/**
 * Lists the names of the packages in the store, in alphabetical order.
 *
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {string[]} the names
 */
function listLocalPackages(options = {}) {
  const store = storeHandle(options);
  if (store === null) return callForList('kpm_list_local_packages');
  return callForList('kpm_list_local_packages_core', store);
}

/**
 * Lists the versions of a package in the store.
 *
 * @param {string} packageName the name of the package
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {string[]} the versions
 * @throws {NotFoundError} the package is not in the store
 */
function listLocalVersions(packageName, options = {}) {
  const name = requiredText(packageName, 'packageName');
  const store = storeHandle(options);
  if (store === null) return callForList('kpm_list_local_versions', name);
  return callForList('kpm_list_local_versions_core', store, name);
}

/**
 * Gives the full path of a package's binary, so it can be run directly.
 *
 * @param {string} packageName the name of the package
 * @param {{ version?: string | null, store?: import('./store').Store }} [options] `version`
 *   is the version to give the binary of; without it the latest local version is used
 * @returns {string} the path of the binary
 * @throws {NotFoundError} the package, the version or its binary is not in the store
 */
function yieldPath(packageName, options = {}) {
  const names = [requiredText(packageName, 'packageName'), text(options.version, 'version')];
  const store = storeHandle(options);
  if (store === null) return callForText('kpm_yield_path', ...names);
  return callForText('kpm_yield_path_core', store, ...names);
}

/**
 * Runs a package's binary with this process's standard input, output and error, and waits
 * for it to finish.
 *
 * The binary failing is not an error here: how it finished is the number given back.
 *
 * @param {string} packageName the name of the package
 * @param {string[]} [args] the arguments to give the binary
 * @param {{ version?: string | null, store?: import('./store').Store }} [options] `version`
 *   is the version to run; without it the latest local version is used
 * @returns {number} the binary's exit code, or -1 when it was stopped by a signal
 * @throws {NotFoundError} the package, the version or its binary is not in the store
 */
function runInheritedStdio(packageName, args = [], options = {}) {
  const names = [requiredText(packageName, 'packageName'), text(options.version, 'version')];
  return runAndWait('kpm_run_inherited_stdio', names, args, options);
}

/**
 * Calls a function that runs something with this process's input and output.
 *
 * @param {string} name the name of the plain C function
 * @param {(string | null)[]} names the arguments saying what to run
 * @param {string[]} args the arguments to give what is run
 * @param {object} options the options the caller of the wrapper gave
 * @returns {number} the exit code, or -1 when it was stopped by a signal
 */
function runAndWait(name, names, args, options) {
  if (!Array.isArray(args)) {
    // a lone string would otherwise be mistaken for the options
    throw new TypeError('`args` has to be an array of strings');
  }
  const values = args.map((value, index) => requiredText(value, `args[${index}]`));
  const exitCode = [-1];
  const rest = [...names, values.length === 0 ? null : values, values.length, exitCode];
  const store = storeHandle(options);
  if (store === null) call(name, ...rest);
  else call(`${name}_core`, store, ...rest);
  return exitCode[0];
}

/**
 * Works out which form of a registry function to call.
 *
 * @returns {null | unknown[]} null for the plain form, or the store's handle, the registry's
 *   address and the token for the form that takes a store
 * @throws {TypeError} only some of `store`, `registryHost` and `token` were given
 */
function registryOf(options) {
  const given = [options.store, options.registryHost, options.token].map(
    (value) => value !== null && value !== undefined,
  );
  if (!given.some(Boolean)) return null;
  if (!given.every(Boolean)) {
    throw new TypeError('`store`, `registryHost` and `token` go together: give all three or none');
  }
  return [
    storeHandle(options),
    text(options.registryHost, 'registryHost'),
    text(options.token, 'token'),
  ];
}

/**
 * Calls a registry function in whichever form the options ask for.
 *
 * @param {Function} caller call, callForList or callForText
 * @param {string} name the name of the plain C function
 * @param {object} options the options the caller of the wrapper gave
 * @param {(string | null)[]} names the arguments between the provider and the registry's address
 */
function callRegistry(caller, name, options, names) {
  const registry = registryOf(options);
  const provider = providerOf(options);
  if (registry === null) return caller(name, provider, ...names);
  const [store, registryHost, token] = registry;
  return caller(`${name}_core`, store, provider, ...names, registryHost, token);
}

/**
 * Lists the names of the packages in a profile's repository.
 *
 * @param {object} [options] `profileName` is the profile to use, the selected one when left
 *   out; `provider`; and `store`, `registryHost` and `token`, which go together
 * @returns {string[]} the names
 */
function listRemotePackages(options = {}) {
  return callRegistry(callForList, 'kpm_blocking_list_remote_packages', options, [
    text(options.profileName, 'profileName'),
  ]);
}

/**
 * Lists the versions of a package in a profile's repository.
 *
 * @param {string} packageName the name of the package
 * @param {object} [options] as for listRemotePackages
 * @returns {string[]} the versions
 */
function listRemoteVersions(packageName, options = {}) {
  return callRegistry(callForList, 'kpm_blocking_list_remote_versions', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
  ]);
}

/**
 * Pulls one version of a package for this machine: downloads it, checks it against its
 * published checksum and unpacks it. A version already in the store is not pulled again, and
 * a failed pull leaves nothing behind.
 *
 * @param {string} packageName the name of the package
 * @param {string} version the version to pull
 * @param {object} [options] as for listRemotePackages
 * @returns {string} the path of the binary
 */
function pullVersion(packageName, version, options = {}) {
  return callRegistry(callForText, 'kpm_blocking_pull_version', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
    requiredText(version, 'version'),
  ]);
}

/**
 * Pulls the latest version of a package on the registry, as pullVersion does.
 *
 * @param {string} packageName the name of the package
 * @param {object} [options] as for listRemotePackages
 * @returns {string} the path of the binary
 */
function pullLatest(packageName, options = {}) {
  return callRegistry(callForText, 'kpm_blocking_pull_latest', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
  ]);
}

/**
 * Pushes a binary as a version of a package, and waits until the registry has it. A version
 * holds one binary for each target, so push once for each. One already on the registry is never
 * replaced.
 *
 * @param {string} packageName the name of the package
 * @param {string} version the version to push
 * @param {string} binary the path of the binary, whose file name does not have to be the package's
 * @param {object} [options] as for listRemotePackages, and `target`, the machine the binary was
 *   built for, such as `x86_64-unknown-linux-gnu`; without it this machine's own is used
 * @throws {AlreadyExistsError} the version is already on the registry
 * @throws {NotFoundError} there is no profile to use, or no binary at the path
 * @throws {UnsupportedError} the target is Windows, whose archives cannot be packed yet
 */
function pushVersion(packageName, version, binary, options = {}) {
  callRegistry(call, 'kpm_blocking_push_version', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
    requiredText(version, 'version'),
    text(options.target, 'target'),
    requiredText(binary, 'binary'),
  ]);
}

module.exports = {
  // shared with bundles, and not given out by index.js
  callRegistry,
  runAndWait,
  createPackage,
  deletePackage,
  listLocalPackages,
  listLocalVersions,
  listRemotePackages,
  listRemoteVersions,
  pullLatest,
  pullVersion,
  pushVersion,
  runInheritedStdio,
  yieldPath,
};
