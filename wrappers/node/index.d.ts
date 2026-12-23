/** Node wrapper for kpm, a package manager for binaries. */

/** A call to the kpm library failed. */
export class KpmError extends Error {
  /** The status the C function returned. */
  status: number;
  constructor(status: number, message: string);
}
/** An argument was not a valid name, or not one of the values allowed. */
export class InvalidArgumentError extends KpmError {}
/** The profile, package, version, binary or file of a bundle asked for is not there. */
export class NotFoundError extends KpmError {}
/** The local store could not be read or written, or the binary could not be started. */
export class StoreError extends KpmError {}
/** No credentials for the registry could be had. */
export class CredentialsError extends KpmError {}
/** The registry could not be reached, or it refused the request. */
export class RequestError extends KpmError {}
/** A download does not match its checksum, or the checksum could not be read. */
export class ChecksumError extends KpmError {}
/**
 * This machine is not a supported target, or the registry holds nothing to give, or a pulled
 * bundle does not hold the files its manifest lists, or what is being pushed cannot be packed.
 */
export class UnsupportedError extends KpmError {}
/** What is being pushed is already on the registry, where a version never changes. */
export class AlreadyExistsError extends KpmError {}
/** The kpm C library could not be found or loaded. */
export class LibraryNotFoundError extends Error {}

/** A directory kpm keeps binaries and profiles in. Call `close()` when done with it. */
export class Store {
  /** Opens a store at a directory. Nothing is created until the store is written to. */
  constructor(directory: string);
  /** Opens the default store, the one the functions use when given none. */
  static default(): Store;
  /** The directory of the store. */
  readonly path: string;
  /** Frees the handle. Nothing on disk is touched, and closing twice does nothing. */
  close(): void;
}

/** The registries a profile can point at. */
export const Provider: {
  /** Google Artifact Registry. */
  readonly GOOGLE: 0;
};

/** Where a repository is on Google Artifact Registry. */
export interface GoogleProfile {
  /** The Google Cloud project the repository is in. */
  project: string;
  /** The location of the repository, such as `europe-west2`. */
  location: string;
  /** The name of the repository. */
  repository: string;
}

/** Works in a store of the caller's own; without it the default store is used. */
export interface StoreOptions {
  store?: Store;
}

export interface ProviderOptions extends StoreOptions {
  /** The provider, Google when left out. */
  provider?: number;
}

export interface VersionOptions extends StoreOptions {
  /** The version to use; the latest local version when left out. */
  version?: string | null;
}

/** `store`, `registryHost` and `token` go together: give all three or none. */
export interface RegistryOptions extends ProviderOptions {
  /** The profile to use; the provider's selected profile when left out. */
  profileName?: string | null;
  /** The URL of the registry, in place of the real one. */
  registryHost?: string;
  /** The bearer token for the registry, in place of the user's own login. */
  token?: string;
}

export interface PushOptions extends RegistryOptions {
  /**
   * The machine the binary was built for, such as `x86_64-unknown-linux-gnu`; this machine's own
   * when left out.
   */
  target?: string | null;
}

/** Saves a Google profile, replacing one of the same name. */
export function createGoogleProfile(name: string, profile: GoogleProfile, options?: StoreOptions): void;
/** Replaces what an existing Google profile points at. */
export function editGoogleProfile(name: string, profile: GoogleProfile, options?: StoreOptions): void;
/** Deletes a profile. When it is the selected profile, none is selected afterwards. */
export function deleteProfile(name: string, options?: ProviderOptions): void;
/** Reads a Google profile, the selected one when `name` is null or left out. */
export function getGoogleProfile(name?: string | null, options?: StoreOptions): GoogleProfile;
/** Lists the names of a provider's profiles, in alphabetical order. */
export function listProfiles(options?: ProviderOptions): string[];
/** Selects the profile used when none is named. */
export function selectProfile(name: string, options?: ProviderOptions): void;
/** Reads which profile is selected, null when none is. */
export function readMeta(options?: ProviderOptions): { selected: string | null };

/** Creates the directory of a version of a package and gives its path. */
export function createPackage(packageName: string, version: string, options?: StoreOptions): string;
/** Deletes a version of a package. */
export function deletePackage(packageName: string, version: string, options?: StoreOptions): void;
/** Lists the names of the packages in the store, in alphabetical order. */
export function listLocalPackages(options?: StoreOptions): string[];
/** Lists the versions of a package in the store. */
export function listLocalVersions(packageName: string, options?: StoreOptions): string[];
/** Gives the full path of a package's binary. */
export function yieldPath(packageName: string, options?: VersionOptions): string;
/**
 * Runs a package's binary with this process's input and output and waits for it. Gives the
 * binary's exit code, or -1 when it was stopped by a signal.
 */
export function runInheritedStdio(packageName: string, args?: string[], options?: VersionOptions): number;

/** Lists the names of the packages in a profile's repository. */
export function listRemotePackages(options?: RegistryOptions): string[];
/** Lists the versions of a package in a profile's repository. */
export function listRemoteVersions(packageName: string, options?: RegistryOptions): string[];
/** Pulls one version of a package and gives the path of its binary. */
export function pullVersion(packageName: string, version: string, options?: RegistryOptions): string;
/** Pulls the latest version of a package and gives the path of its binary. */
export function pullLatest(packageName: string, options?: RegistryOptions): string;
/** Pushes the binary at a path as a version of a package, for one target. */
export function pushVersion(packageName: string, version: string, binary: string, options?: PushOptions): void;

/** Creates the directory of a version of a bundle and gives its path. */
export function createBundle(packageName: string, version: string, options?: StoreOptions): string;
/** Deletes a version of a bundle. */
export function deleteBundle(packageName: string, version: string, options?: StoreOptions): void;
/** Lists the names of the bundles in the store, in alphabetical order. */
export function listLocalBundles(options?: StoreOptions): string[];
/** Lists the versions of a bundle in the store. */
export function listLocalBundleVersions(packageName: string, options?: StoreOptions): string[];
/**
 * Gives the full path of a file of a bundle. `fileName` is the name of the file in the bundle's
 * manifest.json, or its path there when more than one file has the name.
 */
export function yieldBundlePath(packageName: string, fileName: string, options?: VersionOptions): string;
/**
 * Runs a file of a bundle with this process's input and output and waits for it. Gives the
 * file's exit code, or -1 when it was stopped by a signal.
 */
export function runBundleInheritedStdio(packageName: string, fileName: string, args?: string[], options?: VersionOptions): number;
/** Pulls one version of a bundle and gives the path of its directory. */
export function pullBundleVersion(packageName: string, version: string, options?: RegistryOptions): string;
/** Pulls the latest version of a bundle and gives the path of its directory. */
export function pullLatestBundle(packageName: string, options?: RegistryOptions): string;
/**
 * Pushes a directory as a version of a bundle. With a manifest.json in it, only the files listed
 * are pushed; without one, every file that is not hidden is.
 */
export function pushBundleVersion(packageName: string, version: string, directory: string, options?: RegistryOptions): void;
