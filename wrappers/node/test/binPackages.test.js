'use strict';

const assert = require('node:assert/strict');
const { spawnSync } = require('node:child_process');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const { addBinary, addProfile, kpm, serve, tempStore } = require('./support');

const PACKAGES = JSON.stringify({
  packages: [
    { name: 'projects/p/locations/l/repositories/r/packages/kioko-compiler' },
    { name: 'projects/p/locations/l/repositories/r/packages/other' },
  ],
});
const VERSIONS = JSON.stringify({
  versions: [
    { name: 'projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.9.0' },
    { name: 'projects/p/locations/l/repositories/r/packages/kioko-compiler/versions/v0.10.0' },
  ],
});
// an address nothing is listening at
const UNREACHABLE = 'http://127.0.0.1:9';
// the binaries of the run tests are shell scripts
const unix = { skip: process.platform === 'win32' };

test('create makes the directory and gives its path', (t) => {
  const { store, directory } = tempStore(t);

  const created = kpm.createPackage('kioko-compiler', 'v0.1.2', { store });

  assert.equal(created, path.join(directory, 'bin', 'kioko-compiler', 'v0.1.2'));
  assert.ok(fs.statSync(created).isDirectory());
});

test('lists follow what is created and deleted', (t) => {
  const { store } = tempStore(t);
  kpm.createPackage('kioko-compiler', 'v0.1.1', { store });
  kpm.createPackage('kioko-compiler', 'v0.1.2', { store });
  kpm.createPackage('other', 'v1.0.0', { store });

  assert.deepEqual(kpm.listLocalPackages({ store }), ['kioko-compiler', 'other']);
  assert.deepEqual(kpm.listLocalVersions('kioko-compiler', { store }).sort(), ['v0.1.1', 'v0.1.2']);

  kpm.deletePackage('other', 'v1.0.0', { store });

  assert.deepEqual(kpm.listLocalPackages({ store }), ['kioko-compiler']);
});

test('versions of a package that is not there is not found', (t) => {
  const { store } = tempStore(t);

  assert.throws(() => kpm.listLocalVersions('kioko-compiler', { store }), {
    name: 'NotFoundError',
    message: 'there is no local package named `kioko-compiler`',
  });
});

test('yieldPath gives the latest version, or the one asked for', (t) => {
  const { store, directory } = tempStore(t);
  const oldest = addBinary(directory, 'v0.9.0');
  const newest = addBinary(directory, 'v0.10.0');

  assert.equal(kpm.yieldPath('kioko-compiler', { store }), newest);
  assert.equal(kpm.yieldPath('kioko-compiler', { store, version: 'v0.9.0' }), oldest);
  assert.throws(
    () => kpm.yieldPath('kioko-compiler', { store, version: 'v9.9.9' }),
    kpm.NotFoundError,
  );
});

test('run gives the binary its arguments and its exit code back', unix, (t) => {
  const { store, directory } = tempStore(t);
  const output = path.join(directory, 'output');
  addBinary(directory, 'v0.1.2', '#!/bin/sh\nprintf \'%s\\n\' "$@" > "$1"\nexit 7\n');

  const exitCode = kpm.runInheritedStdio('kioko-compiler', [output, '--check', 'a b'], { store });

  // the binary failing is not an error: it is the number given back
  assert.equal(exitCode, 7);
  assert.equal(fs.readFileSync(output, 'utf8'), `${output}\n--check\na b\n`);
});

test('run without arguments runs the version asked for', unix, (t) => {
  const { store, directory } = tempStore(t);
  addBinary(directory, 'v0.1.2', '#!/bin/sh\nexit 2\n');
  addBinary(directory, 'v0.2.0', '#!/bin/sh\nexit 3\n');

  assert.equal(kpm.runInheritedStdio('kioko-compiler', [], { store }), 3);
  assert.equal(kpm.runInheritedStdio('kioko-compiler', [], { store, version: 'v0.1.2' }), 2);
});

test('what the binary prints reaches this process\'s own output', unix, (t) => {
  // Node closes its standard streams in programs it did not start itself, so this is run in a
  // process of its own whose output can be read
  const { directory } = tempStore(t);
  addBinary(directory, 'v0.1.2', '#!/bin/sh\necho "to output"\necho "to error" >&2\n');
  const script = `
    const kpm = require(${JSON.stringify(path.join(__dirname, '..'))});
    const store = new kpm.Store(${JSON.stringify(directory)});
    process.exitCode = kpm.runInheritedStdio('kioko-compiler', [], { store });
  `;

  const child = spawnSync(process.execPath, ['-e', script], { encoding: 'utf8' });

  assert.equal(child.status, 0, child.stderr);
  assert.equal(child.stdout, 'to output\n');
  assert.equal(child.stderr, 'to error\n');
});

test('run of a package that is not there is not found', (t) => {
  const { store } = tempStore(t);

  assert.throws(() => kpm.runInheritedStdio('kioko-compiler', [], { store }), kpm.NotFoundError);
  assert.throws(() => kpm.runInheritedStdio('kioko-compiler', '--help', { store }), TypeError);
});

test('listRemotePackages asks the registry', async (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'test', true);
  const registry = await serve(t, [PACKAGES]);

  const packages = kpm.listRemotePackages({ store, registryHost: registry.host, token: 'token' });

  assert.deepEqual(packages, ['kioko-compiler', 'other']);
  const [request] = await registry.requests();
  assert.ok(
    request.url.startsWith(
      '/projects/something-123456/locations/europe-west2/repositories/test/packages',
    ),
  );
  assert.equal(request.authorization, 'Bearer token');
});

test('listRemoteVersions asks the registry', async (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'test');
  const registry = await serve(t, [VERSIONS]);

  const versions = kpm.listRemoteVersions('kioko-compiler', {
    store,
    profileName: 'test',
    registryHost: registry.host,
    token: 'token',
  });

  assert.deepEqual(versions, ['v0.9.0', 'v0.10.0']);
  const [request] = await registry.requests();
  assert.ok(request.url.includes('/packages/kioko-compiler/versions'));
});

test('pullLatest takes the newest version', async (t) => {
  // the newest version is already here, so the versions are the only request
  const { store, directory } = tempStore(t);
  addProfile(store, 'test', true);
  const newest = addBinary(directory, 'v0.10.0');
  const registry = await serve(t, [VERSIONS]);

  const pulled = kpm.pullLatest('kioko-compiler', {
    store,
    registryHost: registry.host,
    token: 'token',
  });

  assert.equal(pulled, newest);
  assert.equal((await registry.requests()).length, 1);
});

test('pullVersion already here does not ask the registry', (t) => {
  const { store, directory } = tempStore(t);
  addProfile(store, 'test', true);
  const binary = addBinary(directory, 'v0.1.2');

  const pulled = kpm.pullVersion('kioko-compiler', 'v0.1.2', {
    store,
    registryHost: UNREACHABLE,
    token: 't',
  });

  assert.equal(pulled, binary);
});

test('a pull that cannot reach the registry leaves nothing behind', (t) => {
  const { store, directory } = tempStore(t);
  addProfile(store, 'test', true);

  assert.throws(
    () => kpm.pullVersion('kioko-compiler', 'v0.1.2', { store, registryHost: UNREACHABLE, token: 't' }),
    (error) => error instanceof kpm.RequestError && error.status === 5,
  );
  assert.ok(!fs.existsSync(path.join(directory, 'bin', 'kioko-compiler')));
});

test('a registry call needs a profile, and all of store, registryHost and token', (t) => {
  const { store } = tempStore(t);

  assert.throws(
    () => kpm.listRemotePackages({ store, registryHost: UNREACHABLE, token: 't' }),
    kpm.NotFoundError,
  );
  assert.throws(() => kpm.listRemotePackages({ store }), TypeError);
});
