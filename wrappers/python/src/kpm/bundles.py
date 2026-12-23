"""Bundles, in the local store and on a registry.

Mirrors `kpm_core::api::bundles`. A bundle is a directory of files kept as one package, with a
`manifest.json` at the top of it giving the name and the path of each file. Each function takes
`store=` to work in a store of the caller's own; without it the default store is used.

The registry does not say which packages are bundles, so `list_remote_packages` lists both
bundles and binaries, and `list_remote_versions` gives the versions of either.
"""

import os
from pathlib import Path
from typing import List, Optional, Sequence, Union

from .bin_packages import call_registry, run_and_wait
from .library import call, call_for_list, call_for_text, encode
from .profiles import Provider
from .store import Store


def create_bundle(package: str, version: str, *, store: Optional[Store] = None) -> Path:
    """Creates the directory of a version of a bundle. A pull does this itself; this is for
    putting a bundle in the store by hand.

    Args:
        package: the name of the bundle.
        version: the version of the bundle.
        store: the store to create it in, or `None` for the default store.

    Returns:
        The path of the directory.
    """
    names = (encode(package, "package"), encode(version, "version"))
    if store is None:
        return Path(call_for_text("kpm_create_bundle", *names))
    return Path(call_for_text("kpm_create_bundle_core", store.handle, *names))


def delete_bundle(package: str, version: str, *, store: Optional[Store] = None) -> None:
    """Deletes a version of a bundle. The bundle's directory goes with its last version.

    Args:
        package: the name of the bundle.
        version: the version to delete.
        store: the store the bundle is in, or `None` for the default store.

    Raises:
        NotFoundError: the bundle or the version is not in the store.
    """
    names = (encode(package, "package"), encode(version, "version"))
    if store is None:
        call("kpm_delete_bundle", *names)
    else:
        call("kpm_delete_bundle_core", store.handle, *names)


def list_local_bundles(*, store: Optional[Store] = None) -> List[str]:
    """Lists the names of the bundles in the store, in alphabetical order.

    Args:
        store: the store to list, or `None` for the default store.
    """
    if store is None:
        return call_for_list("kpm_list_local_bundles")
    return call_for_list("kpm_list_local_bundles_core", store.handle)


def list_local_bundle_versions(package: str, *, store: Optional[Store] = None) -> List[str]:
    """Lists the versions of a bundle in the store.

    Args:
        package: the name of the bundle.
        store: the store the bundle is in, or `None` for the default store.

    Raises:
        NotFoundError: the bundle is not in the store.
    """
    name = encode(package, "package")
    if store is None:
        return call_for_list("kpm_list_local_bundle_versions", name)
    return call_for_list("kpm_list_local_bundle_versions_core", store.handle, name)


def yield_bundle_path(
    package: str,
    file_name: str,
    version: Optional[str] = None,
    *,
    store: Optional[Store] = None,
) -> Path:
    """Gives the full path of a file of a bundle.

    Args:
        package: the name of the bundle.
        file_name: the name of the file in the bundle's `manifest.json`, or its path there
            when more than one file has the name.
        version: the version to look in, or `None` for the latest local version.
        store: the store the bundle is in, or `None` for the default store.

    Raises:
        NotFoundError: the bundle, the version or the file is not in the store.
        InvalidArgumentError: more than one file has the name; the message gives their paths.
    """
    names = (
        encode(package, "package"),
        encode(version, "version"),
        encode(file_name, "file_name"),
    )
    if store is None:
        return Path(call_for_text("kpm_yield_bundle_path", *names))
    return Path(call_for_text("kpm_yield_bundle_path_core", store.handle, *names))


def run_bundle_inherited_stdio(
    package: str,
    file_name: str,
    args: Sequence[str] = (),
    *,
    version: Optional[str] = None,
    store: Optional[Store] = None,
) -> int:
    """Runs a file of a bundle with this process's standard input, output and error, and waits
    for it to finish. The file has to be marked as executable in the bundle's archive.

    The file failing is not an error here: how it finished is the number given back.

    Args:
        package: the name of the bundle.
        file_name: the name of the file in the bundle's `manifest.json`, or its path there
            when more than one file has the name.
        args: the arguments to give the file.
        version: the version to run, or `None` for the latest local version.
        store: the store the bundle is in, or `None` for the default store.

    Returns:
        The file's exit code, or -1 when it was stopped by a signal.

    Raises:
        NotFoundError: the bundle, the version or the file is not in the store.
        InvalidArgumentError: more than one file has the name; the message gives their paths.
    """
    names = (
        encode(package, "package"),
        encode(version, "version"),
        encode(file_name, "file_name"),
    )
    return run_and_wait("kpm_run_bundle_inherited_stdio", names, args, store)


def pull_bundle_version(
    package: str,
    version: str,
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> Path:
    """Pulls one version of a bundle: downloads it, checks it against its published checksum,
    unpacks it and checks the files in its manifest are there. A version already in the store
    is not pulled again, and a failed pull leaves nothing behind.

    Args:
        package: the name of the bundle.
        version: the version to pull.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store to pull into; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Returns:
        The path of the directory of the bundle.
    """
    names = (
        encode(profile_name, "profile_name"),
        encode(package, "package"),
        encode(version, "version"),
    )
    return Path(
        call_registry(
            call_for_text,
            "kpm_blocking_pull_bundle_version",
            provider,
            names,
            store,
            registry_host,
            token,
        )
    )


def pull_latest_bundle(
    package: str,
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> Path:
    """Pulls the latest version of a bundle on the registry, as `pull_bundle_version` does.

    Args:
        package: the name of the bundle.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store to pull into; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Returns:
        The path of the directory of the bundle.
    """
    names = (encode(profile_name, "profile_name"), encode(package, "package"))
    return Path(
        call_registry(
            call_for_text,
            "kpm_blocking_pull_latest_bundle",
            provider,
            names,
            store,
            registry_host,
            token,
        )
    )


def push_bundle_version(
    package: str,
    version: str,
    directory: Union[str, "os.PathLike[str]"],
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> None:
    """Pushes a directory as a version of a bundle, and waits until the registry has it. A
    version already on the registry is never replaced.

    With a `manifest.json` at the top of the directory, only the files it lists are pushed.
    Without one, every file is, except those that are hidden or in a hidden directory, and the
    bundle is given a manifest listing them. The directory is not changed.

    Args:
        package: the name of the bundle.
        version: the version to push.
        directory: the path of the directory.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store the profile is in; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Raises:
        AlreadyExistsError: the version is already on the registry.
        NotFoundError: there is no profile to use, or nothing at the path.
        UnsupportedError: the directory cannot be made into a bundle.
    """
    names = (
        encode(profile_name, "profile_name"),
        encode(package, "package"),
        encode(version, "version"),
        encode(os.fspath(directory), "directory"),
    )
    call_registry(
        call, "kpm_blocking_push_bundle_version", provider, names, store, registry_host, token
    )
