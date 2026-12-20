"""A store of the caller's own, to pass as `store=` to any function."""

import os
from pathlib import Path
from typing import Optional, Union

import ctypes

from .library import call_for_text, check, encode, library


class Store:
    """A directory kpm keeps binaries and profiles in.

    Pass one as `store=` to any function to work in that directory in place of the default
    store. Nothing is created on disk until something is written to the store.

    The handle is freed when the object is closed, used as a context manager, or collected::

        with kpm.Store("/tmp/my-store") as store:
            kpm.list_local_packages(store=store)
    """

    def __init__(self, path: Union[str, "os.PathLike[str]"]) -> None:
        """Opens a store at a directory.

        Args:
            path: the directory of the store.
        """
        self._handle: Optional[ctypes.c_void_p] = None
        handle = ctypes.c_void_p()
        check(library().kpm_store_at(encode(os.fspath(path), "path"), ctypes.byref(handle)))
        self._handle = handle

    @classmethod
    def default(cls) -> "Store":
        """Opens the default store: the directory `KPM_HOME` names, else the usual place for
        this platform. It is the store the functions use when given none."""
        store = cls.__new__(cls)
        store._handle = None
        handle = ctypes.c_void_p()
        check(library().kpm_store_new(ctypes.byref(handle)))
        store._handle = handle
        return store

    @property
    def handle(self) -> ctypes.c_void_p:
        """The handle the C functions take.

        Raises:
            ValueError: the store has been closed.
        """
        if self._handle is None:
            raise ValueError("the store is closed")
        return self._handle

    @property
    def path(self) -> Path:
        """The directory of the store."""
        return Path(call_for_text("kpm_store_path", self.handle))

    def close(self) -> None:
        """Frees the handle. Nothing on disk is touched, and closing twice does nothing."""
        if self._handle is not None:
            library().kpm_store_free(self._handle)
            self._handle = None

    def __enter__(self) -> "Store":
        return self

    def __exit__(self, *exc_info) -> None:
        self.close()

    def __del__(self) -> None:
        try:
            self.close()
        except Exception:
            # the interpreter may be shutting down, with the library already gone
            pass

    def __repr__(self) -> str:
        if self._handle is None:
            return "Store(<closed>)"
        return f"Store({str(self.path)!r})"
