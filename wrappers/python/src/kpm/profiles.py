"""Profiles: named pointers at a repository on a registry.

Mirrors `kpm_core::api::profiles`. Each function takes `store=` to work in a store of the
caller's own; without it the default store is used.
"""

import ctypes
import enum
from dataclasses import dataclass
from typing import List, Optional

from .library import call, call_for_list, call_for_text, check, encode, library, take_text
from .store import Store


class Provider(enum.IntEnum):
    """The registries a profile can point at."""

    #: Google Artifact Registry.
    GOOGLE = 0


@dataclass(frozen=True)
class GoogleProfile:
    """Where a repository is on Google Artifact Registry."""

    #: The Google Cloud project the repository is in.
    project: str
    #: The location of the repository, such as `europe-west2`.
    location: str
    #: The name of the repository.
    repository: str


@dataclass(frozen=True)
class ProfileMeta:
    """What is remembered about a provider's profiles."""

    #: The name of the profile used when none is named, or `None` when none is selected.
    selected: Optional[str]


def create_google_profile(
    name: str,
    *,
    project: str,
    location: str,
    repository: str,
    store: Optional[Store] = None,
) -> None:
    """Saves a Google profile, replacing one of the same name.

    Args:
        name: the name to give the profile.
        project: the Google Cloud project the repository is in.
        location: the location of the repository.
        repository: the name of the repository.
        store: the store to save it in, or `None` for the default store.
    """
    fields = (
        encode(project, "project"),
        encode(location, "location"),
        encode(repository, "repository"),
        encode(name, "name"),
    )
    if store is None:
        call("kpm_create_google_profile", *fields)
    else:
        call("kpm_create_google_profile_core", store.handle, *fields)


def edit_google_profile(
    name: str,
    *,
    project: str,
    location: str,
    repository: str,
    store: Optional[Store] = None,
) -> None:
    """Replaces what an existing Google profile points at.

    Args:
        name: the name of the profile, which has to exist.
        project: the Google Cloud project the repository is in.
        location: the location of the repository.
        repository: the name of the repository.
        store: the store the profile is in, or `None` for the default store.

    Raises:
        NotFoundError: there is no profile of that name.
    """
    fields = (
        encode(project, "project"),
        encode(location, "location"),
        encode(repository, "repository"),
        encode(name, "name"),
    )
    if store is None:
        call("kpm_edit_google_profile", *fields)
    else:
        call("kpm_edit_google_profile_core", store.handle, *fields)


def delete_profile(
    name: str, *, provider: Provider = Provider.GOOGLE, store: Optional[Store] = None
) -> None:
    """Deletes a profile. When it is the selected profile, none is selected afterwards.

    Args:
        name: the name of the profile.
        provider: the provider the profile belongs to.
        store: the store the profile is in, or `None` for the default store.

    Raises:
        NotFoundError: there is no profile of that name.
    """
    if store is None:
        call("kpm_delete_profile", int(provider), encode(name, "name"))
    else:
        call("kpm_delete_profile_core", store.handle, int(provider), encode(name, "name"))


def get_google_profile(
    name: Optional[str] = None, *, store: Optional[Store] = None
) -> GoogleProfile:
    """Reads a Google profile.

    Args:
        name: the name of the profile, or `None` for the selected profile.
        store: the store the profile is in, or `None` for the default store.

    Raises:
        NotFoundError: there is no profile of that name, or none is selected.
    """
    project, location, repository = ctypes.c_void_p(), ctypes.c_void_p(), ctypes.c_void_p()
    outputs = (ctypes.byref(project), ctypes.byref(location), ctypes.byref(repository))
    if store is None:
        status = library().kpm_get_google_profile(encode(name, "name"), *outputs)
    else:
        status = library().kpm_get_google_profile_core(
            store.handle, encode(name, "name"), *outputs
        )
    check(status)
    return GoogleProfile(
        project=take_text(project), location=take_text(location), repository=take_text(repository)
    )


def list_profiles(
    *, provider: Provider = Provider.GOOGLE, store: Optional[Store] = None
) -> List[str]:
    """Lists the names of a provider's profiles, in alphabetical order.

    Args:
        provider: the provider to list the profiles of.
        store: the store the profiles are in, or `None` for the default store.
    """
    if store is None:
        return call_for_list("kpm_list_profiles", int(provider))
    return call_for_list("kpm_list_profiles_core", store.handle, int(provider))


def select_profile(
    name: str, *, provider: Provider = Provider.GOOGLE, store: Optional[Store] = None
) -> None:
    """Selects the profile used when none is named.

    Args:
        name: the name of the profile, which has to exist.
        provider: the provider the profile belongs to.
        store: the store the profile is in, or `None` for the default store.

    Raises:
        NotFoundError: there is no profile of that name.
    """
    if store is None:
        call("kpm_select_profile", int(provider), encode(name, "name"))
    else:
        call("kpm_select_profile_core", store.handle, int(provider), encode(name, "name"))


def read_meta(
    *, provider: Provider = Provider.GOOGLE, store: Optional[Store] = None
) -> ProfileMeta:
    """Reads what is remembered about a provider's profiles: which one is selected.

    Args:
        provider: the provider to read about.
        store: the store the profiles are in, or `None` for the default store.
    """
    if store is None:
        selected = call_for_text("kpm_read_meta", int(provider))
    else:
        selected = call_for_text("kpm_read_meta_core", store.handle, int(provider))
    return ProfileMeta(selected=selected)
