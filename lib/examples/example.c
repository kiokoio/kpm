/*
 * A tour of the kpm C interface that needs no registry and no login: it keeps a store in a
 * directory of its own, saves a profile, puts a stand-in binary in the store, and runs it.
 *
 * Build and run from the repository root (macOS or Linux):
 *
 *   cargo build -p kpm-lib
 *   cc lib/examples/example.c -I lib/include -L target/debug -lkpm_lib \
 *      -Wl,-rpath,"$PWD/target/debug" -o /tmp/kpm-example
 *   /tmp/kpm-example /tmp/kpm-example-store
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/stat.h>

#include "kpm.h"

/* Stops with the library's message when a call did not work. */
static void check(int32_t status, const char *what) {
    if (status != KPM_OK) {
        fprintf(stderr, "%s failed (status %d): %s\n", what, status, kpm_last_error_message());
        exit(1);
    }
}

int main(int argc, char **argv) {
    if (argc != 2) {
        fprintf(stderr, "usage: %s <directory for the store>\n", argv[0]);
        return 2;
    }

    /* a store of our own, so the user's real store is left alone */
    KpmStore *store = NULL;
    check(kpm_store_at(argv[1], &store), "kpm_store_at");

    /* a profile, selected so later calls need not name it */
    check(kpm_create_google_profile_core(store, "my-project", "europe-west2", "my-repository",
                                         "releases"),
          "kpm_create_google_profile_core");
    check(kpm_select_profile_core(store, KPM_PROVIDER_GOOGLE, "releases"),
          "kpm_select_profile_core");

    char *project = NULL, *location = NULL, *repository = NULL;
    check(kpm_get_google_profile_core(store, NULL, &project, &location, &repository),
          "kpm_get_google_profile_core");
    printf("selected profile: %s / %s / %s\n", project, location, repository);
    kpm_string_free(project);
    kpm_string_free(location);
    kpm_string_free(repository);

    /* a pull would fill this directory; here a shell script stands in for the binary */
    char *directory = NULL;
    check(kpm_create_package_core(store, "my-tool", "v0.1.0", &directory),
          "kpm_create_package_core");
    char script[4096];
    snprintf(script, sizeof script, "%s/my-tool", directory);
    kpm_string_free(directory);
    FILE *file = fopen(script, "w");
    if (file == NULL) {
        perror("fopen");
        return 1;
    }
    fputs("#!/bin/sh\necho \"my-tool was given: $@\"\nexit 3\n", file);
    fclose(file);
    chmod(script, 0755);

    KpmStringList versions = {0};
    check(kpm_list_local_versions_core(store, "my-tool", &versions),
          "kpm_list_local_versions_core");
    for (size_t index = 0; index < versions.len; index++) {
        printf("local version: %s\n", versions.items[index]);
    }
    kpm_string_list_free(&versions);

    char *binary = NULL;
    check(kpm_yield_path_core(store, "my-tool", NULL, &binary), "kpm_yield_path_core");
    printf("binary: %s\n", binary);
    kpm_string_free(binary);

    /* the binary exiting with 3 is not an error of the call: it is in exit_code */
    const char *args[] = {"--check", "model.txt"};
    int32_t exit_code = 0;
    fflush(stdout);
    check(kpm_run_inherited_stdio_core(store, "my-tool", NULL, args, 2, &exit_code),
          "kpm_run_inherited_stdio_core");
    printf("my-tool exited with %d\n", exit_code);

    /* an error, to show the status and the message */
    char *missing = NULL;
    int32_t status = kpm_yield_path_core(store, "no-such-tool", NULL, &missing);
    printf("asking for a missing package gave status %d: %s\n", status,
           kpm_last_error_message());

    kpm_store_free(store);
    return 0;
}
