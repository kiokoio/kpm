"""Python wrapper for kpm, a package manager for binaries.

Pulls versioned binaries from a registry into a store on the local disk, keeps several
versions side by side, and runs them. Pushes new ones to the registry. Does the same for bundles, which are directories of files
kept as one package. Everything is done by the kpm C library, which has to be installed; see
`kpm.library` for where it is looked for.

Every function takes `store=` to work in a store of the caller's own. Without it the default
store is used, the same one the `kpm` command uses.
"""

from .bin_packages import (
    create_package,
    delete_package,
    list_local_packages,
    list_local_versions,
    list_remote_packages,
    list_remote_versions,
    pull_latest,
    pull_version,
    push_version,
    run_inherited_stdio,
    yield_path,
)
from .bundles import (
    create_bundle,
    delete_bundle,
    list_local_bundle_versions,
    list_local_bundles,
    pull_bundle_version,
    pull_latest_bundle,
    push_bundle_version,
    run_bundle_inherited_stdio,
    yield_bundle_path,
)
from .errors import (
    AlreadyExistsError,
    ChecksumError,
    CredentialsError,
    InvalidArgumentError,
    KpmError,
    LibraryNotFoundError,
    NotFoundError,
    RequestError,
    StoreError,
    UnsupportedError,
)
from .profiles import (
    GoogleProfile,
    ProfileMeta,
    Provider,
    create_google_profile,
    delete_profile,
    edit_google_profile,
    get_google_profile,
    list_profiles,
    read_meta,
    select_profile,
)
from .store import Store

__version__ = "0.1.0"

__all__ = [
    "AlreadyExistsError",
    "ChecksumError",
    "CredentialsError",
    "GoogleProfile",
    "InvalidArgumentError",
    "KpmError",
    "LibraryNotFoundError",
    "NotFoundError",
    "ProfileMeta",
    "Provider",
    "RequestError",
    "Store",
    "StoreError",
    "UnsupportedError",
    "create_bundle",
    "create_google_profile",
    "create_package",
    "delete_bundle",
    "delete_package",
    "delete_profile",
    "edit_google_profile",
    "get_google_profile",
    "list_local_bundle_versions",
    "list_local_bundles",
    "list_local_packages",
    "list_local_versions",
    "list_profiles",
    "list_remote_packages",
    "list_remote_versions",
    "pull_bundle_version",
    "pull_latest",
    "pull_latest_bundle",
    "pull_version",
    "push_bundle_version",
    "push_version",
    "read_meta",
    "run_bundle_inherited_stdio",
    "run_inherited_stdio",
    "select_profile",
    "yield_bundle_path",
    "yield_path",
]
