# Node

The Node wrapper lets a Node program do everything the `kpm` command does. It calls the [C library](../c-library/install.md) through [koffi](https://koffi.dev), and ships TypeScript types.

## Install

Two things are needed: the C library, and the wrapper. The wrapper is installed from a checkout of the repository.

```console
$ curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | bash
$ git clone https://github.com/kiokoio/kpm.git
$ cd my-project
$ npm install --install-links ../kpm/wrappers/node
```

The first line puts the library in `~/.local/lib`, which is where the wrapper looks for it. [Install the Library](../c-library/install.md) covers other locations and versions.

`--install-links` copies the wrapper into your project. Without it npm only links to the checkout, and the wrapper cannot find its own dependency.

Check it worked:

```console
$ node -e "console.log(require('@kiokoio/kpm').listLocalPackages())"
[]
```

An empty list means the wrapper found the library and read your store. If you have already pulled something with the `kpm` command, it is listed here: the wrapper uses the same store.

### If the library is not found

```text
LibraryNotFoundError: could not load the kpm C library; looked at: ...
```

The wrapper looks for the library, in order, at the file `KPM_LIB_PATH` names, in `~/.local/lib`, in `/usr/local/lib`, and then wherever your system looks. If you installed it somewhere else, point at the file:

```console
$ export KPM_LIB_PATH="$HOME/opt/kpm/lib/libkpm_lib.dylib"
```

## Pull a binary and run it

[Sign in to Google](../getting-started/sign-in.md) first. The wrapper uses the same login as the `kpm` command.

```js
const kpm = require('@kiokoio/kpm');

// say where binaries come from, once
kpm.createGoogleProfile('releases', {
  project: 'my-project',
  location: 'europe-west2',
  repository: 'my-repository',
});
kpm.selectProfile('releases');

// see what there is
console.log(kpm.listRemotePackages());
console.log(kpm.listRemoteVersions('my-tool'));

// download the newest version for this machine, check it, and unpack it
const binary = kpm.pullLatest('my-tool');
console.log('pulled to', binary);

// run it with this program's own input and output
process.exitCode = kpm.runInheritedStdio('my-tool', ['--help']);
```

```console
$ node pull-and-run.js
[ 'my-tool' ]
[ 'v0.1.1', 'v0.1.2' ]
pulled to /Users/you/Library/Application Support/kpm/bin/my-tool/v0.1.2/my-tool
```

After those lines comes your tool's own help.

A profile made here is there for the `kpm` command too, and the other way round, so the first block is only needed if you have not already created the profile.

With ES modules or TypeScript, import it the usual way:

```js
import kpm from '@kiokoio/kpm';
```

## Every call is synchronous

Each function returns when its work is done; none returns a promise. A pull or a push holds up the event loop for as long as the transfer takes, so nothing else in the process runs meanwhile.

That is fine for scripts and command-line tools. In a server, do them in a [worker thread](https://nodejs.org/api/worker_threads.html) so requests keep being answered.

## Versions

Leaving a version out means the latest. To pin one, name it:

```js
kpm.pullVersion('my-tool', 'v0.1.1');
kpm.runInheritedStdio('my-tool', ['--help'], { version: 'v0.1.1' });
console.log(kpm.yieldPath('my-tool', { version: 'v0.1.1' }));
```

`yieldPath` gives the path of the binary, for when you want to start it yourself, for instance with `child_process` to capture its output:

```js
const { execFileSync } = require('node:child_process');
const kpm = require('@kiokoio/kpm');

const output = execFileSync(kpm.yieldPath('my-tool'), ['--version'], { encoding: 'utf8' });
console.log(output);
```

## Bundles

A [bundle](../getting-started/bundles.md) is a directory of files kept as one package. Pulling one gives its directory, and the other functions take the name of the file you want:

```js
const fs = require('node:fs');
const kpm = require('@kiokoio/kpm');

const directory = kpm.pullLatestBundle('my-files');
console.log('pulled to', directory);

const notes = kpm.yieldBundlePath('my-files', 'notes.txt');
console.log(fs.readFileSync(notes, 'utf8'));

process.exitCode = kpm.runBundleInheritedStdio('my-files', 'linux/convert', ['--help']);
```

When more than one file in the bundle has the name, the error lists their paths. Ask again with one of them, such as `linux/convert`. The names and paths are the ones in the `manifest.json` at the top of the directory.

## Push

[Pushing](../getting-started/push.md) puts a binary or a directory on the registry for others to pull. It needs the Artifact Registry Writer role.

```js
kpm.pushVersion('my-tool', 'v0.1.2', 'target/release/my-tool');
kpm.pushVersion('my-tool', 'v0.1.2', 'build/my-tool-linux', {
  target: 'x86_64-unknown-linux-gnu',
});
kpm.pushBundleVersion('my-files', 'v0.1.0', 'path/to/my-files');
```

Without `target`, the binary is taken to be built for the machine you are on. A version already on the registry is never replaced: pushing it again throws `AlreadyExistsError`.

## Errors

A failed call throws a subclass of `kpm.KpmError`. The message is the same text the `kpm` command prints, so [When Something Goes Wrong](../reference/troubleshooting.md) applies.

```js
const kpm = require('@kiokoio/kpm');

try {
  kpm.pullVersion('my-tool', 'v9.9.9');
} catch (error) {
  if (error instanceof kpm.CredentialsError) {
    console.error('run: gcloud auth application-default login');
  } else if (error instanceof kpm.NotFoundError) {
    console.error('not there:', error.message);
  } else if (error instanceof kpm.KpmError) {
    console.error(`kpm failed (status ${error.status}): ${error.message}`);
  } else {
    throw error;
  }
}
```

| Error | Means |
|---|---|
| `NotFoundError` | the profile, package, version, binary or file of a bundle is not there |
| `InvalidArgumentError` | a name is not valid, or more than one file of a bundle has it |
| `CredentialsError` | you are not signed in |
| `RequestError` | the registry could not be reached, or refused the request |
| `ChecksumError` | a download does not match its checksum |
| `UnsupportedError` | there is no build for this machine, nothing to pull, a pulled bundle is missing files, or what is being pushed cannot be packed |
| `AlreadyExistsError` | the version being pushed is already on the registry |
| `StoreError` | the local store could not be read or written |

A binary that runs and exits with a failure is not an error: `runInheritedStdio` returns its exit code.

## A store of your own

Every function takes an options object last. Give `store` in it to keep binaries, bundles and profiles in a directory of your choosing, leaving the default store alone. This is how to try the wrapper, or test code that uses it, without touching anything real.

This example needs no login and no registry. It puts a stand-in binary in a temporary store and runs it:

```js
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const kpm = require('@kiokoio/kpm');

const directory = fs.mkdtempSync(path.join(os.tmpdir(), 'kpm-'));
const store = new kpm.Store(directory);

// a pull would fill this directory; here a shell script stands in for the binary
const versionDirectory = kpm.createPackage('my-tool', 'v0.1.0', { store });
fs.writeFileSync(
  path.join(versionDirectory, 'my-tool'),
  '#!/bin/sh\necho "my-tool was given: $@"\nexit 3\n',
  { mode: 0o755 },
);

console.log(kpm.listLocalPackages({ store }));
console.log(kpm.listLocalVersions('my-tool', { store }));

const exitCode = kpm.runInheritedStdio('my-tool', ['--check', 'model.txt'], { store });
console.log('my-tool exited with', exitCode);

store.close();
fs.rmSync(directory, { recursive: true });
```

```console
$ node own-store.js
[ 'my-tool' ]
[ 'v0.1.0' ]
my-tool was given: --check model.txt
my-tool exited with 3
```

Call `store.close()` when you are done with a store. It frees the handle and touches nothing on disk.

The functions that talk to a registry take `registryHost` and `token` together with `store`, which lets a test point them at a stand-in server in place of the real registry.

## Functions

| Function | Does | Command |
|---|---|---|
| `createGoogleProfile(name, { project, location, repository })` | saves a profile | `kpm profile google create` |
| `editGoogleProfile(name, { project, location, repository })` | replaces what a profile points at | `kpm profile google edit` |
| `deleteProfile(name)` | removes a profile | `kpm profile google delete` |
| `getGoogleProfile(name)` | reads a profile, or the selected one when `name` is left out | `kpm profile google get` |
| `listProfiles()` | names every profile | `kpm profile google list` |
| `selectProfile(name)` | sets the profile used when none is named | `kpm profile google select` |
| `readMeta()` | says which profile is selected | `kpm profile google selected` |
| `listRemotePackages()` | names the packages in the repository | `kpm bin list-remote` |
| `listRemoteVersions(package)` | names the versions of a package | `kpm bin list-versions-remote` |
| `pullLatest(package)` | pulls the newest version | `kpm bin pull-latest` |
| `pullVersion(package, version)` | pulls one version | `kpm bin pull-version` |
| `pushVersion(package, version, binary, { target })` | pushes a binary | `kpm bin push` |
| `listLocalPackages()` | names the packages in the store | `kpm bin list-local` |
| `listLocalVersions(package)` | names the local versions of a package | `kpm bin list-versions-local` |
| `yieldPath(package, { version })` | gives the path of a binary | `kpm bin yield-path` |
| `runInheritedStdio(package, args, { version })` | runs a binary and waits for it | `kpm bin run` |
| `deletePackage(package, version)` | removes a version | `kpm bin delete` |
| `createPackage(package, version)` | makes the directory of a version | `kpm bin create` |
| `pullLatestBundle(package)` | pulls the newest version of a bundle | `kpm bundle pull-latest` |
| `pullBundleVersion(package, version)` | pulls one version of a bundle | `kpm bundle pull-version` |
| `pushBundleVersion(package, version, directory)` | pushes a directory as a version of a bundle | `kpm bundle push` |
| `listLocalBundles()` | names the bundles in the store | `kpm bundle list-local` |
| `listLocalBundleVersions(package)` | names the local versions of a bundle | `kpm bundle list-versions-local` |
| `yieldBundlePath(package, file, { version })` | gives the path of a file of a bundle | `kpm bundle yield-path` |
| `runBundleInheritedStdio(package, file, args, { version })` | runs a file of a bundle and waits for it | `kpm bundle run` |
| `deleteBundle(package, version)` | removes a version of a bundle | `kpm bundle delete` |
| `createBundle(package, version)` | makes the directory of a version of a bundle | `kpm bundle create` |

The registry functions also take `profileName` in their options to use a profile that is not the selected one. The types in `index.d.ts` describe every option.
