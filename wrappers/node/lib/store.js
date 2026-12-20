'use strict';

/** A store of the caller's own, to pass as `store` in the options of any function. */

const { callForText, check, library, requiredText } = require('./library');

/**
 * A directory kpm keeps binaries and profiles in.
 *
 * Pass one as `store` in the options of any function to work in that directory in place of
 * the default store. Nothing is created on disk until something is written to the store.
 * Call `close()` when done with it.
 */
class Store {
  #handle = null;

  /**
   * Opens a store at a directory.
   *
   * @param {string} directory the directory of the store
   */
  constructor(directory) {
    const out = [null];
    if (directory === Store.#DEFAULT) {
      check(library().kpm_store_new(out));
    } else {
      check(library().kpm_store_at(requiredText(directory, 'directory'), out));
    }
    this.#handle = out[0];
  }

  // what `default()` passes the constructor in place of a directory
  static #DEFAULT = Symbol('the default store');

  /**
   * Opens the default store: the directory KPM_HOME names, else the usual place for this
   * platform. It is the store the functions use when given none.
   *
   * @returns {Store} the store
   */
  static default() {
    return new Store(Store.#DEFAULT);
  }

  /**
   * The handle the C functions take.
   *
   * @throws {Error} the store has been closed
   */
  get handle() {
    if (this.#handle === null) throw new Error('the store is closed');
    return this.#handle;
  }

  /** The directory of the store. */
  get path() {
    return callForText('kpm_store_path', this.handle);
  }

  /** Frees the handle. Nothing on disk is touched, and closing twice does nothing. */
  close() {
    if (this.#handle !== null) {
      library().kpm_store_free(this.#handle);
      this.#handle = null;
    }
  }
}

/**
 * Reads the store out of a function's options.
 *
 * @param {{ store?: Store }} options the options
 * @returns {unknown} the handle of the store, or null when none was given
 */
function storeHandle(options) {
  const store = options.store;
  if (store === null || store === undefined) return null;
  if (!(store instanceof Store)) {
    throw new TypeError('`store` has to be a Store');
  }
  return store.handle;
}

module.exports = { Store, storeHandle };
