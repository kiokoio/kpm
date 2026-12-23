"""Binaries, in the local store and on a registry.

Mirrors `kpm_core::api::bin_packages`. Each function takes `store=` to work in a store of
the caller's own; without it the default store is used.

The functions that talk to a registry wait for it, and normally sign in as the user. Given
`store`, `registry_host` and `token` together they use those in place of the default store,
the real registry and the user's login, so a test can point them at a stand-in server.
"""

import ctypes
import os
import sys
from pathlib import Path
from typing import Callable, List, Optional, Sequence, Union

from .library import call, call_for_list, call_for_text, encode, text_array
from .profiles import Provider
from .store import Store


def create_package(package: str, version: str, *, store: Optional[Store] = None) -> Path:
    """Creates the directory of a version of a package. A pull does this itself; this is for
    putting a binary in the store by hand.

    Args:
        package: the name of the package.
        version: the version of the package.
        store: the store to create it in, or `None` for the default store.

    Returns:
        The path of the directory.
    """
    names = (encode(package, "package"), encode(version, "version"))
    if store is None:
        return Path(call_for_text("kpm_create_package", *names))
    return Path(call_for_text("kpm_create_package_core", store.handle, *names))


def delete_package(package: str, version: str, *, store: Optional[Store] = None) -> None:
    """Deletes a version of a package. The package's directory goes with its last version.

    Args:
        package: the name of the package.
        version: the version to delete.
        store: the store the package is in, or `None` for the default store.

    Raises:
        NotFoundError: the package or the version is not in the store.
    """
    names = (encode(package, "package"), encode(version, "version"))
    if store is None:
        call("kpm_delete_package", *names)
    else:
        call("kpm_delete_package_core", store.handle, *names)


def list_local_packages(*, store: Optional[Store] = None) -> List[str]:
    """Lists the names of the packages in the store, in alphabetical order.

    Args:
        store: the store to list, or `None` for the default store.
    """
    if store is None:
        return call_for_list("kpm_list_local_packages")
    return call_for_list("kpm_list_local_packages_core", store.handle)


def list_local_versions(package: str, *, store: Optional[Store] = None) -> List[str]:
    """Lists the versions of a package in the store.

    Args:
        package: the name of the package.
        store: the store the package is in, or `None` for the default store.

    Raises:
        NotFoundError: the package is not in the store.
    """
    if store is None:
        return call_for_list("kpm_list_local_versions", encode(package, "package"))
    return call_for_list(
        "kpm_list_local_versions_core", store.handle, encode(package, "package")
    )


def yield_path(
    package: str, version: Optional[str] = None, *, store: Optional[Store] = None
) -> Path:
    """Gives the full path of a package's binary, so it can be run directly.

    Args:
        package: the name of the package.
        version: the version to give the binary of, or `None` for the latest local version.
        store: the store the package is in, or `None` for the default store.

    Raises:
        NotFoundError: the package, the version or its binary is not in the store.
    """
    names = (encode(package, "package"), encode(version, "version"))
    if store is None:
        return Path(call_for_text("kpm_yield_path", *names))
    return Path(call_for_text("kpm_yield_path_core", store.handle, *names))


def run_inherited_stdio(
    package: str,
    args: Sequence[str] = (),
    *,
    version: Optional[str] = None,
    store: Optional[Store] = None,
) -> int:
    """Runs a package's binary with this process's standard input, output and error, and
    waits for it to finish.

    The binary failing is not an error here: how it finished is the number given back.

    Args:
        package: the name of the package.
        args: the arguments to give the binary.
        version: the version to run, or `None` for the latest local version.
        store: the store the package is in, or `None` for the default store.

    Returns:
        The binary's exit code, or -1 when it was stopped by a signal.

    Raises:
        NotFoundError: the package, the version or its binary is not in the store.
    """
    names = (encode(package, "package"), encode(version, "version"))
    return run_and_wait("kpm_run_inherited_stdio", names, args, store)


def run_and_wait(
    name: str, names: Sequence[Optional[bytes]], args: Sequence[str], store: Optional[Store]
) -> int:
    """Calls a function that runs something with this process's input and output.

    Args:
        name: the name of the plain C function.
        names: the arguments saying what to run.
        args: the arguments to give what is run.
        store: the store it is in, or `None` for the default store.

    Returns:
        The exit code, or -1 when it was stopped by a signal.
    """
    array, count = text_array(args, "args")
    exit_code = ctypes.c_int32(-1)
    rest = (*names, array, count, ctypes.byref(exit_code))
    # what Python has printed so far goes out first, so the two outputs stay in order
    sys.stdout.flush()
    sys.stderr.flush()
    if store is None:
        call(name, *rest)
    else:
        call(f"{name}_core", store.handle, *rest)
    return exit_code.value


def call_registry(
    caller: Callable,
    name: str,
    provider: Provider,
    names: Sequence[Optional[bytes]],
    store: Optional[Store],
    registry_host: Optional[str],
    token: Optional[str],
):
    """Calls a registry function in whichever form the caller of the wrapper asked for.

    Args:
        caller: `call`, `call_for_list` or `call_for_text`.
        name: the name of the plain C function.
        provider: the provider of the registry.
        names: the arguments between the provider and the registry's address.
        store: the store to use; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Raises:
        ValueError: only some of `store`, `registry_host` and `token` were given.
    """
    given = [value is not None for value in (store, registry_host, token)]
    if not any(given):
        return caller(name, int(provider), *names)
    if not all(given):
        raise ValueError(
            "`store`, `registry_host` and `token` go together: give all three or none"
        )
    return caller(
        f"{name}_core",
        store.handle,
        int(provider),
        *names,
        encode(registry_host, "registry_host"),
        encode(token, "token"),
    )


def list_remote_packages(
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> List[str]:
    """Lists the names of the packages in a profile's repository.

    Args:
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store the profile is in; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.
    """
    names = (encode(profile_name, "profile_name"),)
    return call_registry(
        call_for_list,
        "kpm_blocking_list_remote_packages",
        provider,
        names,
        store,
        registry_host,
        token,
    )


def list_remote_versions(
    package: str,
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> List[str]:
    """Lists the versions of a package in a profile's repository.

    Args:
        package: the name of the package.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store the profile is in; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.
    """
    names = (encode(profile_name, "profile_name"), encode(package, "package"))
    return call_registry(
        call_for_list,
        "kpm_blocking_list_remote_versions",
        provider,
        names,
        store,
        registry_host,
        token,
    )


def pull_version(
    package: str,
    version: str,
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> Path:
    """Pulls one version of a package for this machine: downloads it, checks it against its
    published checksum and unpacks it. A version already in the store is not pulled again,
    and a failed pull leaves nothing behind.

    Args:
        package: the name of the package.
        version: the version to pull.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store to pull into; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Returns:
        The path of the binary.
    """
    names = (
        encode(profile_name, "profile_name"),
        encode(package, "package"),
        encode(version, "version"),
    )
    return Path(
        call_registry(
            call_for_text,
            "kpm_blocking_pull_version",
            provider,
            names,
            store,
            registry_host,
            token,
        )
    )


def pull_latest(
    package: str,
    *,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> Path:
    """Pulls the latest version of a package on the registry, as `pull_version` does.

    Args:
        package: the name of the package.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store to pull into; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Returns:
        The path of the binary.
    """
    names = (encode(profile_name, "profile_name"), encode(package, "package"))
    return Path(
        call_registry(
            call_for_text,
            "kpm_blocking_pull_latest",
            provider,
            names,
            store,
            registry_host,
            token,
        )
    )


def push_version(
    package: str,
    version: str,
    binary: Union[str, "os.PathLike[str]"],
    *,
    target: Optional[str] = None,
    profile_name: Optional[str] = None,
    provider: Provider = Provider.GOOGLE,
    store: Optional[Store] = None,
    registry_host: Optional[str] = None,
    token: Optional[str] = None,
) -> None:
    """Pushes a binary as a version of a package, and waits until the registry has it. A version
    holds one binary for each target, so push once for each. One already on the registry is
    never replaced.

    Args:
        package: the name of the package.
        version: the version to push.
        binary: the path of the binary, whose file name does not have to be the package's.
        target: the machine the binary was built for, such as `x86_64-unknown-linux-gnu`, or
            `None` for this machine's own.
        profile_name: the name of the profile, or `None` for the provider's selected profile.
        provider: the provider of the registry.
        store: the store the profile is in; given with `registry_host` and `token`.
        registry_host: the URL of the registry.
        token: the bearer token for the registry.

    Raises:
        AlreadyExistsError: the version is already on the registry.
        NotFoundError: there is no profile to use, or nothing at the path.
        UnsupportedError: the target is Windows, whose archives cannot be packed yet.
    """
    names = (
        encode(profile_name, "profile_name"),
        encode(package, "package"),
        encode(version, "version"),
        encode(target, "target"),
        encode(os.fspath(binary), "binary"),
    )
    call_registry(
        call, "kpm_blocking_push_version", provider, names, store, registry_host, token
    )
