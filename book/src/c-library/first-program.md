# A First Program

This program pulls the latest version of a tool and runs it. It is the C form of `kpm bin pull-latest my-tool` followed by `kpm bin run my-tool --help`.

It uses the same login and the same profiles as the `kpm` command, so [sign in to Google](../getting-started/sign-in.md) and [create and select a profile](../getting-started/profile.md) first. A profile made on the command line is there for the library, and the other way round.

## The program

Save this as `program.c`:

```c
#include <stdio.h>

#include "kpm.h"

int main(void) {
    /* download the newest version for this machine, check it, and unpack it */
    char *binary = NULL;
    int32_t status = kpm_blocking_pull_latest(KPM_PROVIDER_GOOGLE, NULL, "my-tool", &binary);
    if (status != KPM_OK) {
        fprintf(stderr, "could not pull my-tool: %s\n", kpm_last_error_message());
        return 1;
    }
    printf("my-tool is at %s\n", binary);
    kpm_string_free(binary);

    /* run it with this program's own input and output */
    const char *args[] = {"--help"};
    int32_t exit_code = 0;
    fflush(stdout);
    status = kpm_run_inherited_stdio("my-tool", NULL, args, 1, &exit_code);
    if (status != KPM_OK) {
        fprintf(stderr, "could not run my-tool: %s\n", kpm_last_error_message());
        return 1;
    }
    return exit_code;
}
```

Four things in it are true of every call to the library:

- **The return value is a status.** `KPM_OK` means it worked. Anything else is an error, and `kpm_last_error_message()` says what went wrong.
- **Results come back through a pointer.** `&binary` is where the library writes the path.
- **You free what the library gives you.** `kpm_string_free(binary)` hands the string back.
- **`NULL` means "the default".** The first `NULL` is the profile name, so the selected profile is used. The second is the version, so the latest is run.

## Build and run it

Use the compile command the install script printed. For the default install location:

```console
$ cc program.c -I"$HOME/.local/include" -L"$HOME/.local/lib" -lkpm_lib -Wl,-rpath,"$HOME/.local/lib" -o program
$ ./program
my-tool is at /Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
```

After that line comes your tool's own help, printed straight to your terminal.

The parts of the compile command:

| Part | Does |
|---|---|
| `-I".../include"` | tells the compiler where `kpm.h` is |
| `-L".../lib" -lkpm_lib` | tells the linker where the library is, and to use it |
| `-Wl,-rpath,".../lib"` | tells the finished program where to find the library when it runs |

Without the last part the program builds but fails to start, because the system does not look in `~/.local/lib` by itself.

## Trying it without a registry

The repository has a longer example, [`lib/examples/example.c`](https://github.com/kiokoio/kpm/blob/main/lib/examples/example.c), that needs no login and no registry. It keeps a store in a directory you name, saves a profile, puts a stand-in binary in the store and runs it. It is a good way to see the interface work before pointing it at anything real.

Next: [how the interface works](conventions.md).
