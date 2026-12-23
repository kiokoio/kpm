'use strict';

/**
 * Bundles, in the local store and on a registry.
 *
 * Mirrors kpm_core::api::bundles. A bundle is a directory of files kept as one package, with a
 * manifest.json at the top of it giving the name and the path of each file. Each function takes
 * `store` in its options to work in a store of the caller's own; without it the default store
 * is used.
 *
 * The registry does not say which packages are bundles, so listRemotePackages lists both
 * bundles and binaries, and listRemoteVersions gives the versions of either.
 */

const { callRegistry, runAndWait } = require('./binPackages');
const { call, callForList, callForText, requiredText, text } = require('./library');
const { storeHandle } = require('./store');

/**
 * Creates the directory of a version of a bundle. A pull does this itself; this is for putting
 * a bundle in the store by hand.
 *
 * @param {string} packageName the name of the bundle
 * @param {string} version the version of the bundle
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {string} the path of the directory
 */
function createBundle(packageName, version, options = {}) {
  const names = [requiredText(packageName, 'packageName'), requiredText(version, 'version')];
  const store = storeHandle(options);
  if (store === null) return callForText('kpm_create_bundle', ...names);
  return callForText('kpm_create_bundle_core', store, ...names);
}

/**
 * Deletes a version of a bundle. The bundle's directory goes with its last version.
 *
 * @param {string} packageName the name of the bundle
 * @param {string} version the version to delete
 * @param {{ store?: import('./store').Store }} [options]
 * @throws {NotFoundError} the bundle or the version is not in the store
 */
function deleteBundle(packageName, version, options = {}) {
  const names = [requiredText(packageName, 'packageName'), requiredText(version, 'version')];
  const store = storeHandle(options);
  if (store === null) call('kpm_delete_bundle', ...names);
  else call('kpm_delete_bundle_core', store, ...names);
}

/**
 * Lists the names of the bundles in the store, in alphabetical order.
 *
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {string[]} the names
 */
function listLocalBundles(options = {}) {
  const store = storeHandle(options);
  if (store === null) return callForList('kpm_list_local_bundles');
  return callForList('kpm_list_local_bundles_core', store);
}

/**
 * Lists the versions of a bundle in the store.
 *
 * @param {string} packageName the name of the bundle
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {string[]} the versions
 * @throws {NotFoundError} the bundle is not in the store
 */
function listLocalBundleVersions(packageName, options = {}) {
  const name = requiredText(packageName, 'packageName');
  const store = storeHandle(options);
  if (store === null) return callForList('kpm_list_local_bundle_versions', name);
  return callForList('kpm_list_local_bundle_versions_core', store, name);
}

/** Checks the arguments saying which file of which bundle to use. */
function fileOf(packageName, fileName, options) {
  return [
    requiredText(packageName, 'packageName'),
    text(options.version, 'version'),
    requiredText(fileName, 'fileName'),
  ];
}

/**
 * Gives the full path of a file of a bundle.
 *
 * @param {string} packageName the name of the bundle
 * @param {string} fileName the name of the file in the bundle's manifest.json, or its path
 *   there when more than one file has the name
 * @param {{ version?: string | null, store?: import('./store').Store }} [options] `version`
 *   is the version to look in; without it the latest local version is used
 * @returns {string} the path of the file
 * @throws {NotFoundError} the bundle, the version or the file is not in the store
 * @throws {InvalidArgumentError} more than one file has the name; the message gives their paths
 */
function yieldBundlePath(packageName, fileName, options = {}) {
  const names = fileOf(packageName, fileName, options);
  const store = storeHandle(options);
  if (store === null) return callForText('kpm_yield_bundle_path', ...names);
  return callForText('kpm_yield_bundle_path_core', store, ...names);
}

/**
 * Runs a file of a bundle with this process's standard input, output and error, and waits for
 * it to finish. The file has to be marked as executable in the bundle's archive.
 *
 * The file failing is not an error here: how it finished is the number given back.
 *
 * @param {string} packageName the name of the bundle
 * @param {string} fileName the file to run, as for yieldBundlePath
 * @param {string[]} [args] the arguments to give the file
 * @param {{ version?: string | null, store?: import('./store').Store }} [options] `version`
 *   is the version to run; without it the latest local version is used
 * @returns {number} the file's exit code, or -1 when it was stopped by a signal
 * @throws {NotFoundError} the bundle, the version or the file is not in the store
 * @throws {InvalidArgumentError} more than one file has the name; the message gives their paths
 */
function runBundleInheritedStdio(packageName, fileName, args = [], options = {}) {
  const names = fileOf(packageName, fileName, options);
  return runAndWait('kpm_run_bundle_inherited_stdio', names, args, options);
}

/**
 * Pulls one version of a bundle: downloads it, checks it against its published checksum,
 * unpacks it and checks the files in its manifest are there. A version already in the store is
 * not pulled again, and a failed pull leaves nothing behind.
 *
 * @param {string} packageName the name of the bundle
 * @param {string} version the version to pull
 * @param {object} [options] as for listRemotePackages
 * @returns {string} the path of the directory of the bundle
 */
function pullBundleVersion(packageName, version, options = {}) {
  return callRegistry(callForText, 'kpm_blocking_pull_bundle_version', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
    requiredText(version, 'version'),
  ]);
}

/**
 * Pulls the latest version of a bundle on the registry, as pullBundleVersion does.
 *
 * @param {string} packageName the name of the bundle
 * @param {object} [options] as for listRemotePackages
 * @returns {string} the path of the directory of the bundle
 */
function pullLatestBundle(packageName, options = {}) {
  return callRegistry(callForText, 'kpm_blocking_pull_latest_bundle', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
  ]);
}

/**
 * Pushes a directory as a version of a bundle, and waits until the registry has it. A version
 * already on the registry is never replaced.
 *
 * With a manifest.json at the top of the directory, only the files it lists are pushed. Without
 * one, every file is, except those that are hidden or in a hidden directory, and the bundle is
 * given a manifest listing them. The directory is not changed.
 *
 * @param {string} packageName the name of the bundle
 * @param {string} version the version to push
 * @param {string} directory the path of the directory
 * @param {object} [options] as for listRemotePackages
 * @throws {AlreadyExistsError} the version is already on the registry
 * @throws {NotFoundError} there is no profile to use, or no directory at the path
 * @throws {UnsupportedError} the directory cannot be made into a bundle
 */
function pushBundleVersion(packageName, version, directory, options = {}) {
  callRegistry(call, 'kpm_blocking_push_bundle_version', options, [
    text(options.profileName, 'profileName'),
    requiredText(packageName, 'packageName'),
    requiredText(version, 'version'),
    requiredText(directory, 'directory'),
  ]);
}

module.exports = {
  createBundle,
  deleteBundle,
  listLocalBundleVersions,
  listLocalBundles,
  pullBundleVersion,
  pullLatestBundle,
  pushBundleVersion,
  runBundleInheritedStdio,
  yieldBundlePath,
};
