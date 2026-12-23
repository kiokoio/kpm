"""Finds and loads the kpm C library, and holds the plumbing every call shares.

The library is looked for, in order, at:

1. the file the environment variable `KPM_LIB_PATH` names
2. `~/.local/lib`, where `scripts/install_lib.sh` puts it
3. `/usr/local/lib`
4. wherever the system looks for libraries
"""

import ctypes
import os
import sys
from pathlib import Path
from typing import List, Optional, Sequence

from .errors import ERRORS_BY_STATUS, KpmError, LibraryNotFoundError

#: The environment variable naming the library file to load.
LIBRARY_PATH_ENV = "KPM_LIB_PATH"

_OK = 0


class StringList(ctypes.Structure):
    """A list of strings the library gave out, as `KpmStringList` in kpm.h."""

    _fields_ = [("items", ctypes.POINTER(ctypes.c_char_p)), ("len", ctypes.c_size_t)]


def library_file_name() -> str:
    """Gives the file name of the library on this platform."""
    if sys.platform == "darwin":
        return "libkpm_lib.dylib"
    if sys.platform == "win32":
        return "kpm_lib.dll"
    return "libkpm_lib.so"


def _candidates() -> List[str]:
    """Lists where the library is looked for, in order."""
    name = library_file_name()
    named = os.environ.get(LIBRARY_PATH_ENV)
    if named:
        # a path that was asked for is the only one tried, so a wrong one is not hidden
        return [named]
    return [
        str(Path.home() / ".local" / "lib" / name),
        str(Path("/usr/local/lib") / name),
        # a bare name is left to the system's own search
        name,
    ]


_library: Optional[ctypes.CDLL] = None


def library() -> ctypes.CDLL:
    """Gives the loaded library, loading it the first time it is asked for.

    Raises:
        LibraryNotFoundError: the library is at none of the places looked.
    """
    global _library
    if _library is not None:
        return _library
    tried = _candidates()
    for candidate in tried:
        try:
            loaded = ctypes.CDLL(candidate)
        except OSError:
            continue
        _declare(loaded)
        _library = loaded
        return loaded
    raise LibraryNotFoundError(
        "could not load the kpm C library; looked at: "
        + ", ".join(tried)
        + f". Install it with scripts/install_lib.sh, or set {LIBRARY_PATH_ENV} to the file."
    )


def _declare(lib: ctypes.CDLL) -> None:
    """Tells ctypes the arguments and result of every function in kpm.h.

    Without this ctypes passes pointers as C ints, which cuts them short on 64-bit machines.
    """
    text = ctypes.c_char_p
    store = ctypes.c_void_p
    provider = ctypes.c_uint32
    # a string given back is taken as a bare pointer, so that it can be freed afterwards
    out_text = ctypes.POINTER(ctypes.c_void_p)
    out_list = ctypes.POINTER(StringList)
    registry = [text, text]

    signatures = {
        "kpm_store_new": [ctypes.POINTER(store)],
        "kpm_store_at": [text, ctypes.POINTER(store)],
        "kpm_store_path": [store, out_text],
        "kpm_create_google_profile": [text, text, text, text],
        "kpm_create_google_profile_core": [store, text, text, text, text],
        "kpm_edit_google_profile": [text, text, text, text],
        "kpm_edit_google_profile_core": [store, text, text, text, text],
        "kpm_delete_profile": [provider, text],
        "kpm_delete_profile_core": [store, provider, text],
        "kpm_get_google_profile": [text, out_text, out_text, out_text],
        "kpm_get_google_profile_core": [store, text, out_text, out_text, out_text],
        "kpm_list_profiles": [provider, out_list],
        "kpm_list_profiles_core": [store, provider, out_list],
        "kpm_select_profile": [provider, text],
        "kpm_select_profile_core": [store, provider, text],
        "kpm_read_meta": [provider, out_text],
        "kpm_read_meta_core": [store, provider, out_text],
        "kpm_create_package": [text, text, out_text],
        "kpm_create_package_core": [store, text, text, out_text],
        "kpm_delete_package": [text, text],
        "kpm_delete_package_core": [store, text, text],
        "kpm_list_local_packages": [out_list],
        "kpm_list_local_packages_core": [store, out_list],
        "kpm_list_local_versions": [text, out_list],
        "kpm_list_local_versions_core": [store, text, out_list],
        "kpm_yield_path": [text, text, out_text],
        "kpm_yield_path_core": [store, text, text, out_text],
        "kpm_run_inherited_stdio": [
            text,
            text,
            ctypes.POINTER(text),
            ctypes.c_size_t,
            ctypes.POINTER(ctypes.c_int32),
        ],
        "kpm_run_inherited_stdio_core": [
            store,
            text,
            text,
            ctypes.POINTER(text),
            ctypes.c_size_t,
            ctypes.POINTER(ctypes.c_int32),
        ],
        "kpm_blocking_list_remote_packages": [provider, text, out_list],
        "kpm_blocking_list_remote_packages_core": [store, provider, text, *registry, out_list],
        "kpm_blocking_list_remote_versions": [provider, text, text, out_list],
        "kpm_blocking_list_remote_versions_core": [
            store,
            provider,
            text,
            text,
            *registry,
            out_list,
        ],
        "kpm_blocking_pull_version": [provider, text, text, text, out_text],
        "kpm_blocking_pull_version_core": [store, provider, text, text, text, *registry, out_text],
        "kpm_blocking_pull_latest": [provider, text, text, out_text],
        "kpm_blocking_pull_latest_core": [store, provider, text, text, *registry, out_text],
        "kpm_blocking_push_version": [provider, text, text, text, text, text],
        "kpm_blocking_push_version_core": [
            store,
            provider,
            text,
            text,
            text,
            text,
            text,
            *registry,
        ],
        "kpm_create_bundle": [text, text, out_text],
        "kpm_create_bundle_core": [store, text, text, out_text],
        "kpm_delete_bundle": [text, text],
        "kpm_delete_bundle_core": [store, text, text],
        "kpm_list_local_bundles": [out_list],
        "kpm_list_local_bundles_core": [store, out_list],
        "kpm_list_local_bundle_versions": [text, out_list],
        "kpm_list_local_bundle_versions_core": [store, text, out_list],
        "kpm_yield_bundle_path": [text, text, text, out_text],
        "kpm_yield_bundle_path_core": [store, text, text, text, out_text],
        "kpm_run_bundle_inherited_stdio": [
            text,
            text,
            text,
            ctypes.POINTER(text),
            ctypes.c_size_t,
            ctypes.POINTER(ctypes.c_int32),
        ],
        "kpm_run_bundle_inherited_stdio_core": [
            store,
            text,
            text,
            text,
            ctypes.POINTER(text),
            ctypes.c_size_t,
            ctypes.POINTER(ctypes.c_int32),
        ],
        "kpm_blocking_pull_bundle_version": [provider, text, text, text, out_text],
        "kpm_blocking_pull_bundle_version_core": [
            store,
            provider,
            text,
            text,
            text,
            *registry,
            out_text,
        ],
        "kpm_blocking_pull_latest_bundle": [provider, text, text, out_text],
        "kpm_blocking_pull_latest_bundle_core": [store, provider, text, text, *registry, out_text],
        "kpm_blocking_push_bundle_version": [provider, text, text, text, text],
        "kpm_blocking_push_bundle_version_core": [
            store,
            provider,
            text,
            text,
            text,
            text,
            *registry,
        ],
    }
    for name, arguments in signatures.items():
        function = getattr(lib, name)
        function.argtypes = arguments
        function.restype = ctypes.c_int32

    lib.kpm_last_error_message.argtypes = []
    lib.kpm_last_error_message.restype = ctypes.c_char_p
    lib.kpm_string_free.argtypes = [ctypes.c_void_p]
    lib.kpm_string_free.restype = None
    lib.kpm_string_list_free.argtypes = [out_list]
    lib.kpm_string_list_free.restype = None
    lib.kpm_store_free.argtypes = [store]
    lib.kpm_store_free.restype = None


def encode(value: Optional[str], argument: str) -> Optional[bytes]:
    """Turns text into what the library reads, keeping `None` as "left out".

    Args:
        value: the text, or `None`.
        argument: the name of the argument, for the error.
    """
    if value is None:
        return None
    if not isinstance(value, str):
        raise TypeError(f"`{argument}` has to be a str, not {type(value).__name__}")
    if "\0" in value:
        raise ValueError(f"`{argument}` holds a NUL character")
    return value.encode("utf-8")


def check(status: int) -> None:
    """Raises the error of a status that is not OK, with the library's message."""
    if status == _OK:
        return
    message = library().kpm_last_error_message()
    text = message.decode("utf-8", "replace") if message else f"kpm failed with status {status}"
    raise ERRORS_BY_STATUS.get(status, KpmError)(status, text)


def call(name: str, *arguments) -> None:
    """Calls a function of the library that gives nothing back.

    Args:
        name: the name of the C function.
        arguments: its arguments.
    """
    check(getattr(library(), name)(*arguments))


def call_for_text(name: str, *arguments) -> Optional[str]:
    """Calls a function whose last argument is a string it gives back.

    Returns:
        The string, or `None` when the function left it unset.
    """
    out = ctypes.c_void_p()
    check(getattr(library(), name)(*arguments, ctypes.byref(out)))
    return take_text(out)


def take_text(pointer: ctypes.c_void_p) -> Optional[str]:
    """Copies a string the library gave out, and frees the library's copy."""
    if not pointer.value:
        return None
    try:
        return ctypes.string_at(pointer.value).decode("utf-8")
    finally:
        library().kpm_string_free(pointer)


def call_for_list(name: str, *arguments) -> List[str]:
    """Calls a function whose last argument is a list of strings it gives back."""
    out = StringList()
    check(getattr(library(), name)(*arguments, ctypes.byref(out)))
    try:
        return [out.items[index].decode("utf-8") for index in range(out.len)]
    finally:
        library().kpm_string_list_free(ctypes.byref(out))


def text_array(values: Sequence[str], argument: str):
    """Builds the array of strings the library reads arguments from.

    Returns:
        The array, or `None` for no values, and how many values there are.
    """
    if isinstance(values, (str, bytes)):
        # a lone string would otherwise be passed one letter at a time
        raise TypeError(f"`{argument}` has to be a list of str, not one {type(values).__name__}")
    encoded = [encode(value, f"{argument}[{index}]") for index, value in enumerate(values)]
    if not encoded:
        return None, 0
    return (ctypes.c_char_p * len(encoded))(*encoded), len(encoded)
