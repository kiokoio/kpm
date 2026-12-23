'use strict';

/** The errors the wrapper throws, one class per status of the C library. */

/** A call to the kpm library failed. */
class KpmError extends Error {
  /**
   * @param {number} status the status the C function returned
   * @param {string} message the library's message, the same text the `kpm` command prints
   */
  constructor(status, message) {
    super(message);
    this.name = this.constructor.name;
    this.status = status;
  }
}

/** An argument was not a valid name, or not one of the values allowed. */
class InvalidArgumentError extends KpmError {}
/** The profile, package, version, binary or file of a bundle asked for is not there. */
class NotFoundError extends KpmError {}
/** The local store could not be read or written, or the binary could not be started. */
class StoreError extends KpmError {}
/** No credentials for the registry could be had. */
class CredentialsError extends KpmError {}
/** The registry could not be reached, or it refused the request. */
class RequestError extends KpmError {}
/** A download does not match its checksum, or the checksum could not be read. */
class ChecksumError extends KpmError {}
/**
 * This machine is not a supported target, or the registry holds nothing to give, or a pulled
 * bundle does not hold the files its manifest lists, or what is being pushed cannot be packed.
 */
class UnsupportedError extends KpmError {}
/** What is being pushed is already on the registry, where a version never changes. */
class AlreadyExistsError extends KpmError {}

/** The kpm C library could not be found or loaded. */
class LibraryNotFoundError extends Error {
  constructor(message) {
    super(message);
    this.name = 'LibraryNotFoundError';
  }
}

/** The error class of each status. A status that is not here throws KpmError itself. */
const byStatus = {
  1: InvalidArgumentError,
  2: NotFoundError,
  3: StoreError,
  4: CredentialsError,
  5: RequestError,
  6: ChecksumError,
  7: UnsupportedError,
  8: AlreadyExistsError,
};

module.exports = {
  byStatus,
  classes: {
    KpmError,
    InvalidArgumentError,
    NotFoundError,
    StoreError,
    CredentialsError,
    RequestError,
    ChecksumError,
    UnsupportedError,
    AlreadyExistsError,
    LibraryNotFoundError,
  },
};
