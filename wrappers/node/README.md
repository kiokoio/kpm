# kpm for Node

Node wrapper for [kpm](https://github.com/kiokoio/kpm), a package manager for binaries. It calls the kpm C library through [koffi](https://koffi.dev), and ships TypeScript types.

## Install

The C library first, then the wrapper from a checkout of the repository:

```bash
curl -fsSL https://raw.githubusercontent.com/kiokoio/kpm/main/scripts/install_lib.sh | bash
git clone https://github.com/kiokoio/kpm.git
npm install --install-links ./kpm/wrappers/node
```

## Use

```js
const kpm = require('@kiokoio/kpm');

kpm.createGoogleProfile('releases', {
  project: 'my-project',
  location: 'europe-west2',
  repository: 'my-repository',
});
kpm.selectProfile('releases');

const binary = kpm.pullLatest('my-tool');
console.log('pulled to', binary);

process.exitCode = kpm.runInheritedStdio('my-tool', ['--help']);
```

A bundle is a directory of files kept as one package, and has functions of its own:

```js
kpm.pullLatestBundle('my-files');
console.log(kpm.yieldBundlePath('my-files', 'notes.txt'));
```

Both can be pushed to the registry too:

```js
kpm.pushVersion('my-tool', 'v0.1.2', 'target/release/my-tool');
kpm.pushBundleVersion('my-files', 'v0.1.0', 'path/to/my-files');
```

Every function is synchronous, and takes `store` in its options to work in a store of your own:

```js
const store = new kpm.Store('/tmp/my-store');
console.log(kpm.listLocalPackages({ store }));
store.close();
```

## Where the library is looked for

1. the file `KPM_LIB_PATH` names
2. `~/.local/lib`, where `install_lib.sh` puts it
3. `/usr/local/lib`
4. wherever the system looks for libraries

## Tests

```bash
cargo build -p kpm-lib
cd wrappers/node && npm install
KPM_LIB_PATH="$PWD/../../target/debug/libkpm_lib.dylib" npm test
```

The full guide is in the [kpm book](https://kiokoio.github.io/kpm/).
