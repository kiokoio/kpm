'use strict';

const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');
const test = require('node:test');
const { addProfile, kpm, serveUploads, tempStore } = require('./support');

const LINUX = 'x86_64-unknown-linux-gnu';
// a Windows machine's own archives can be neither packed nor unpacked yet
const unix = { skip: process.platform === 'win32' };

/** Gives a store with a profile, its directory, and the options pointing at a new registry. */
async function setup(t) {
  const { store, directory } = tempStore(t);
  addProfile(store, 'test', true);
  const registry = await serveUploads(t);
  const options = { store, registryHost: registry.host, token: 'token' };
  return { directory, options, registry };
}

test('a pushed binary can be pulled', unix, async (t) => {
  const { directory, options } = await setup(t);
  const binary = path.join(directory, 'build-output');
  fs.writeFileSync(binary, 'the compiler');

  kpm.pushVersion('kioko-compiler', 'v0.1.2', binary, options);
  const pulled = kpm.pullVersion('kioko-compiler', 'v0.1.2', options);

  assert.equal(path.basename(pulled), 'kioko-compiler');
  assert.equal(fs.readFileSync(pulled, 'utf8'), 'the compiler');
});

test('a binary is pushed for the target named and only once', async (t) => {
  const { directory, options, registry } = await setup(t);
  const binary = path.join(directory, 'build-output');
  fs.writeFileSync(binary, 'the compiler');
  const push = (target) =>
    kpm.pushVersion('tools', 'v0.1.2', binary, { ...options, target });

  push(LINUX);

  assert.throws(() => push(LINUX), { name: 'AlreadyExistsError', status: 8 });
  assert.throws(() => push('nope'), kpm.InvalidArgumentError);
  assert.throws(() => kpm.pushVersion('tools', 'v0.1.2', undefined, options), TypeError);
  const archive = `tools:v0.1.2:tools-v0.1.2-${LINUX}.tar.gz`;
  assert.deepEqual(await registry.requests(), [`${archive}.sha256`, archive]);
});

test('a pushed directory can be pulled', async (t) => {
  const { directory, options } = await setup(t);
  const bundle = path.join(directory, 'to-push');
  fs.mkdirSync(path.join(bundle, 'docs'), { recursive: true });
  fs.writeFileSync(path.join(bundle, 'docs/notes.txt'), 'the notes');
  fs.writeFileSync(path.join(bundle, '.env'), 'SECRET=1');

  kpm.pushBundleVersion('tools', 'v0.1.2', bundle, options);
  const pulled = kpm.pullBundleVersion('tools', 'v0.1.2', options);

  assert.equal(fs.readFileSync(path.join(pulled, 'docs/notes.txt'), 'utf8'), 'the notes');
  assert.ok(!fs.existsSync(path.join(pulled, '.env')));
  assert.throws(
    () => kpm.pushBundleVersion('tools', 'v0.2.0', path.join(bundle, 'nope'), options),
    kpm.NotFoundError,
  );
});
