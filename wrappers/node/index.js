'use strict';

/**
 * Node wrapper for kpm, a package manager for binaries.
 *
 * Pulls versioned binaries from a registry into a store on the local disk, keeps several
 * versions side by side, and runs them. Pushes new ones to the registry. Does the same for bundles, which are directories of
 * files kept as one package. Everything is done by the kpm C library, which has to be
 * installed; see lib/library.js for where it is looked for.
 *
 * Every function is synchronous: it returns when the work is done, and the ones that talk to
 * a registry hold up the event loop until the registry has answered.
 *
 * Every function takes a last `options` object. Give `store` in it to work in a store of your
 * own; without it the default store is used, the same one the `kpm` command uses.
 */

const errors = require('./lib/errors');
const { Store } = require('./lib/store');
const profiles = require('./lib/profiles');
const { callRegistry, runAndWait, ...binPackages } = require('./lib/binPackages');
const bundles = require('./lib/bundles');

module.exports = {
  ...errors.classes,
  Store,
  ...profiles,
  ...binPackages,
  ...bundles,
};
