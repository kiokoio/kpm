'use strict';

/**
 * Profiles: named pointers at a repository on a registry.
 *
 * Mirrors kpm_core::api::profiles. Each function takes `store` in its options to work in a
 * store of the caller's own; without it the default store is used.
 */

const { call, callForList, callForText, check, library, requiredText, takeText, text } = require('./library');
const { storeHandle } = require('./store');

/** The registries a profile can point at. */
const Provider = Object.freeze({
  /** Google Artifact Registry. */
  GOOGLE: 0,
});

/**
 * Reads the provider out of a function's options.
 *
 * @param {{ provider?: number }} options the options
 * @returns {number} the provider, Google when none was given
 */
function providerOf(options) {
  const provider = options.provider ?? Provider.GOOGLE;
  if (!Number.isInteger(provider) || provider < 0) {
    throw new TypeError('`provider` has to be one of the values of Provider');
  }
  return provider;
}

/** Reads the three fields of a Google profile, in the order the library takes them. */
function googleFields(name, profile) {
  if (profile === null || typeof profile !== 'object') {
    throw new TypeError('`profile` has to be an object with project, location and repository');
  }
  return [
    requiredText(profile.project, 'profile.project'),
    requiredText(profile.location, 'profile.location'),
    requiredText(profile.repository, 'profile.repository'),
    requiredText(name, 'name'),
  ];
}

/**
 * Saves a Google profile, replacing one of the same name.
 *
 * @param {string} name the name to give the profile
 * @param {{ project: string, location: string, repository: string }} profile where the repository is
 * @param {{ store?: import('./store').Store }} [options]
 */
function createGoogleProfile(name, profile, options = {}) {
  const fields = googleFields(name, profile);
  const store = storeHandle(options);
  if (store === null) call('kpm_create_google_profile', ...fields);
  else call('kpm_create_google_profile_core', store, ...fields);
}

/**
 * Replaces what an existing Google profile points at.
 *
 * @param {string} name the name of the profile, which has to exist
 * @param {{ project: string, location: string, repository: string }} profile where the repository is
 * @param {{ store?: import('./store').Store }} [options]
 * @throws {NotFoundError} there is no profile of that name
 */
function editGoogleProfile(name, profile, options = {}) {
  const fields = googleFields(name, profile);
  const store = storeHandle(options);
  if (store === null) call('kpm_edit_google_profile', ...fields);
  else call('kpm_edit_google_profile_core', store, ...fields);
}

/**
 * Deletes a profile. When it is the selected profile, none is selected afterwards.
 *
 * @param {string} name the name of the profile
 * @param {{ provider?: number, store?: import('./store').Store }} [options]
 * @throws {NotFoundError} there is no profile of that name
 */
function deleteProfile(name, options = {}) {
  const args = [providerOf(options), requiredText(name, 'name')];
  const store = storeHandle(options);
  if (store === null) call('kpm_delete_profile', ...args);
  else call('kpm_delete_profile_core', store, ...args);
}

/**
 * Reads a Google profile.
 *
 * @param {string | null} [name] the name of the profile, or null for the selected profile
 * @param {{ store?: import('./store').Store }} [options]
 * @returns {{ project: string, location: string, repository: string }} where the repository is
 * @throws {NotFoundError} there is no profile of that name, or none is selected
 */
function getGoogleProfile(name = null, options = {}) {
  const [project, location, repository] = [[null], [null], [null]];
  const outputs = [text(name, 'name'), project, location, repository];
  const store = storeHandle(options);
  if (store === null) check(library().kpm_get_google_profile(...outputs));
  else check(library().kpm_get_google_profile_core(store, ...outputs));
  return {
    project: takeText(project[0]),
    location: takeText(location[0]),
    repository: takeText(repository[0]),
  };
}

/**
 * Lists the names of a provider's profiles, in alphabetical order.
 *
 * @param {{ provider?: number, store?: import('./store').Store }} [options]
 * @returns {string[]} the names
 */
function listProfiles(options = {}) {
  const store = storeHandle(options);
  if (store === null) return callForList('kpm_list_profiles', providerOf(options));
  return callForList('kpm_list_profiles_core', store, providerOf(options));
}

/**
 * Selects the profile used when none is named.
 *
 * @param {string} name the name of the profile, which has to exist
 * @param {{ provider?: number, store?: import('./store').Store }} [options]
 * @throws {NotFoundError} there is no profile of that name
 */
function selectProfile(name, options = {}) {
  const args = [providerOf(options), requiredText(name, 'name')];
  const store = storeHandle(options);
  if (store === null) call('kpm_select_profile', ...args);
  else call('kpm_select_profile_core', store, ...args);
}

/**
 * Reads what is remembered about a provider's profiles: which one is selected.
 *
 * @param {{ provider?: number, store?: import('./store').Store }} [options]
 * @returns {{ selected: string | null }} the name of the selected profile, or null
 */
function readMeta(options = {}) {
  const store = storeHandle(options);
  const selected =
    store === null
      ? callForText('kpm_read_meta', providerOf(options))
      : callForText('kpm_read_meta_core', store, providerOf(options));
  return { selected };
}

module.exports = {
  Provider,
  createGoogleProfile,
  deleteProfile,
  editGoogleProfile,
  getGoogleProfile,
  listProfiles,
  providerOf,
  readMeta,
  selectProfile,
};
