"""The errors the wrapper raises, one class per status of the C library."""


class KpmError(Exception):
    """A call to the kpm library failed.

    Attributes:
        status: the status the C function returned.
        message: the library's message, the same text the `kpm` command prints.
    """

    def __init__(self, status: int, message: str) -> None:
        super().__init__(message)
        self.status = status
        self.message = message


class InvalidArgumentError(KpmError):
    """An argument was not a valid name, or not one of the values allowed."""


class NotFoundError(KpmError):
    """The profile, package, version, binary or file of a bundle asked for is not there."""


class StoreError(KpmError):
    """The local store could not be read or written, or the binary could not be started."""


class CredentialsError(KpmError):
    """No credentials for the registry could be had."""


class RequestError(KpmError):
    """The registry could not be reached, or it refused the request."""


class ChecksumError(KpmError):
    """A download does not match its checksum, or the checksum could not be read."""


class UnsupportedError(KpmError):
    """This machine is not a supported target, or the registry holds nothing to give, or a
    pulled bundle does not hold the files its manifest lists, or what is being pushed
    cannot be packed."""


class AlreadyExistsError(KpmError):
    """What is being pushed is already on the registry, where a version never changes."""


class LibraryNotFoundError(OSError):
    """The kpm C library could not be found or loaded."""


#: The error class of each status. A status that is not here raises `KpmError` itself.
ERRORS_BY_STATUS = {
    1: InvalidArgumentError,
    2: NotFoundError,
    3: StoreError,
    4: CredentialsError,
    5: RequestError,
    6: ChecksumError,
    7: UnsupportedError,
    8: AlreadyExistsError,
}
