# kpm-core

The library behind [`kpm`](https://github.com/kiokoio/kpm), a package manager for binaries.

`kpm-core` pulls versioned binaries from a registry into a store on the local disk, keeps
several versions of each side by side, and runs them. Use it when a program of yours needs a
particular build of a tool and should fetch it on demand; use the `kpm` command when you
want the same thing from a terminal.

> **Status:** early. The only registry so far is Google Artifact Registry, archives are
> `.tar.gz` only (so nothing can be pulled on Windows yet), and the API may change between
> 0.x versions.

## Install

```toml
[dependencies]
kpm-core = "0.1"
# the calls that talk to a registry are async and need a runtime
tokio = { version = "1", features = ["rt", "macros"] }
```

## Example

Point a profile at a repository once, then pull and run:

```rust
use kpm_core::api::bin_packages::{
    pull_latest::pull_latest, runs::inherited_stdio::run_inherited_stdio,
};
use kpm_core::api::profiles::{create::create_profile, select::select_profile};
use kpm_core::models::profile::{Profile, Provider};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    // say where the binaries are, and make it the profile used when none is named
    let profile = Profile::new_google("my-project", "europe-west2", "my-repository");
    create_profile(profile, "releases")?;
    select_profile(Provider::Google, "releases")?;

    // download the newest version for this machine, check it, and unpack it
    let binary = pull_latest(Provider::Google, None, "my-tool").await?;
    println!("pulled to {}", binary.display());

    // run it with this process's input and output
    let status = run_inherited_stdio("my-tool", None, ["--help"])?;
    std::process::exit(status.code().unwrap_or(1));
}
```

## What is in it

Everything is a function under `kpm_core::api`, one module per function.

**`api::profiles`** — a profile is a named pointer at one repository on a registry.

| Function | Does |
|---|---|
| `create::create_profile` | saves a profile |
| `edit::edit_profile` | replaces what an existing profile points at |
| `delete::delete_profile` | removes a profile |
| `get::get_google_profile` | reads a profile by name, or the selected one |
| `list::list_profiles` | names every profile of a provider |
| `select::select_profile` | sets the profile used when none is named |
| `read_meta::read_meta` | reads which profile is selected |

**`api::bin_packages`** — binaries, on the registry and in the local store.

| Function | Does |
|---|---|
| `list_remote::list_remote_packages` | names the packages a repository holds |
| `list_versions_remote::list_remote_versions` | names the versions of a package on the registry |
| `pull_version::pull_version` | downloads one version, checks it, unpacks it |
| `pull_latest::pull_latest` | the same, for the newest version on the registry |
| `list_local::list_local_packages` | names the packages in the local store |
| `list_versions_local::list_local_versions` | names the local versions of a package |
| `yield_path::yield_path` | gives the full path of a binary, to run it yourself |
| `runs::inherited_stdio::run_inherited_stdio` | runs a binary with the caller's input and output |
| `delete::delete_package` | removes a version from the local store |
| `create::create_package` | makes the directory of a version, to fill by hand |

Wherever a version is optional, leaving it out means the latest. Versions are compared as
numbers, so `v0.10.0` is newer than `v0.9.0`, and a pre-release is older than its release.

The functions that talk to a registry are `async` and return `models::error::RegistryError`;
the rest are synchronous and return `std::io::Error`.

## Using a store of your own

Each function above opens the default store. Beside each is a `_core` twin
(`pull_version_core`, `yield_path_core`, ...) that takes the store as its first argument, so
a test or a service can keep its binaries and profiles somewhere of its own:

```rust
use kpm_core::api::bin_packages::{
    create::create_package_core, list_versions_local::list_local_versions_core,
};
use kpm_core::local_store::dirs::PackageManagerStore;

fn main() -> Result<(), std::io::Error> {
    let store = PackageManagerStore {
        base_path: std::env::temp_dir().join("my-kpm-store"),
    };
    create_package_core(&store, "my-tool", "v0.1.0")?;
    assert_eq!(list_local_versions_core(&store, "my-tool")?, ["v0.1.0"]);
    Ok(())
}
```

The `_core` twins of the registry functions also take the registry's address and a bearer
token, so they can be pointed at a stand-in server.

## What it expects of a registry

A repository holds packages, a package holds versions, and a version holds one archive per
platform with its checksum beside it:

```text
<package>-<version>-<target>.tar.gz
<package>-<version>-<target>.tar.gz.sha256
```

- `<target>` is one of `aarch64-apple-darwin`, `x86_64-apple-darwin`,
  `aarch64-unknown-linux-gnu`, `x86_64-unknown-linux-gnu` or `x86_64-pc-windows-msvc`.
- The `.sha256` file holds the SHA-256 of the archive as hex, the way `sha256sum` writes it.
  A download that does not match is thrown away and nothing is unpacked.
- The archive holds an executable named after the package (`my-tool`, or `my-tool.exe`).

## Signing in to Google Artifact Registry

`kpm-core` uses Application Default Credentials and never calls `gcloud` itself. Sign in
once with:

```bash
gcloud auth application-default login
```

It reads the file that command writes (`~/.config/gcloud/application_default_credentials.json`,
or the file `GOOGLE_APPLICATION_CREDENTIALS` names). Without one, the registry calls fail
with a message saying to run the command above. Signing in with `gcloud auth login` alone is
not enough: that is a separate login.

Where no one can sign in, it uses the first of these that applies, with nothing to set up
beyond what the machine already has:

- an access token in the environment variable `KPM_GOOGLE_ACCESS_TOKEN`, used as it is
- a credentials file of type `external_account` (workload identity federation, as a CI
  job's login step writes), which it follows to a token
- the metadata server of a machine on Google Cloud, when there is no credentials file

## The local store

| Platform | Default location |
|---|---|
| macOS | `~/Library/Application Support/kpm` |
| Linux | `~/.local/share/kpm` |
| Windows | `%LOCALAPPDATA%\kpm` |

Set `KPM_HOME` to keep it somewhere else. Inside it, binaries are at
`bin/<package>/<version>/` and profiles at `profiles/<provider>/<name>/profile.json`.

## License

MIT
