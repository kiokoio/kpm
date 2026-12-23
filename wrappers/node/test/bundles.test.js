'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const { addBinary, addBundle, addProfile, kpm, serve, tempStore } = require('./support');

const VERSIONS = JSON.stringify({
  versions: [
    { name: 'projects/p/locations/l/repositories/r/packages/tools/versions/v0.9.0' },
    { name: 'projects/p/locations/l/repositories/r/packages/tools/versions/v0.10.0' },
  ],
});
// an address nothing is listening at
const UNREACHABLE = 'http://127.0.0.1:9';
// the file the run test runs is a shell script
const unix = { skip: process.platform === 'win32' };

test('bundles are kept apart from binaries', (t) => {
  const { store, directory } = tempStore(t);
  const binary = addBinary(directory, 'v9.9.9');

  const created = kpm.createBundle('kioko-compiler', 'v0.1.2', { store });

  assert.equal(created, path.join(directory, 'bundle', 'kioko-compiler', 'v0.1.2'));
  assert.deepEqual(kpm.listLocalBundles({ store }), ['kioko-compiler']);
  assert.deepEqual(kpm.listLocalBundleVersions('kioko-compiler', { store }), ['v0.1.2']);

  kpm.deleteBundle('kioko-compiler', 'v0.1.2', { store });

  assert.deepEqual(kpm.listLocalBundles({ store }), []);
  assert.ok(fs.existsSync(binary));
});

test('yieldBundlePath finds a file by its name or its path', (t) => {
  const { store, directory } = tempStore(t);
  const oldest = addBundle(directory, 'v0.9.0');
  const newest = addBundle(directory, 'v0.10.0');

  assert.equal(
    kpm.yieldBundlePath('tools', 'notes.txt', { store }),
    path.join(newest, 'docs/notes.txt'),
  );
  assert.equal(
    kpm.yieldBundlePath('tools', 'b/convert', { store, version: 'v0.9.0' }),
    path.join(oldest, 'b/convert'),
  );
  assert.throws(() => kpm.yieldBundlePath('tools', 'nope', { store }), kpm.NotFoundError);
  assert.throws(() => kpm.yieldBundlePath('tools', 'convert', { store }), {
    name: 'InvalidArgumentError',
    message: /a\/convert, b\/convert$/,
  });
  assert.throws(() => kpm.yieldBundlePath('tools', undefined, { store }), TypeError);
});

test('runBundleInheritedStdio runs the file named with its arguments', unix, (t) => {
  const { store, directory } = tempStore(t);
  const output = path.join(directory, 'output');
  const bundle = addBundle(
    directory,
    'v0.1.2',
    '#!/bin/sh\nprintf \'%s\\n\' "$0" "$2" > "$1"\nexit 7\n',
  );
  addBundle(directory, 'v0.2.0', '#!/bin/sh\nexit 3\n');

  const exitCode = kpm.runBundleInheritedStdio('tools', 'b/convert', [output, 'a b'], {
    store,
    version: 'v0.1.2',
  });

  assert.equal(exitCode, 7);
  assert.equal(fs.readFileSync(output, 'utf8'), `${path.join(bundle, 'b/convert')}\na b\n`);
  assert.equal(kpm.runBundleInheritedStdio('tools', 'b/convert', [], { store }), 3);
});

test('the pulls give the directory of the bundle', async (t) => {
  // both versions are already here, so the versions are the only request
  const { store, directory } = tempStore(t);
  addProfile(store, 'test', true);
  const oldest = addBundle(directory, 'v0.9.0');
  const newest = addBundle(directory, 'v0.10.0');
  const registry = await serve(t, [VERSIONS]);
  const unreachable = { store, registryHost: UNREACHABLE, token: 't' };

  const pulled = kpm.pullLatestBundle('tools', {
    store,
    registryHost: registry.host,
    token: 'token',
  });

  assert.equal(pulled, newest);
  assert.equal((await registry.requests()).length, 1);
  assert.equal(kpm.pullBundleVersion('tools', 'v0.9.0', unreachable), oldest);
  assert.throws(() => kpm.pullBundleVersion('tools', 'v0.1.0', unreachable), kpm.RequestError);
  assert.ok(!fs.existsSync(path.join(directory, 'bundle', 'tools', 'v0.1.0')));
});
