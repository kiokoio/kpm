'use strict';

const assert = require('node:assert/strict');
const test = require('node:test');
const { addProfile, kpm, tempStore } = require('./support');

const GOOGLE = { project: 'something-123456', location: 'europe-west2', repository: 'test' };

test('create then get by name', (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'releases');

  assert.deepEqual(kpm.getGoogleProfile('releases', { store }), GOOGLE);
});

test('get without a name gives the selected profile', (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'releases', true);

  assert.deepEqual(kpm.getGoogleProfile(null, { store }), GOOGLE);
});

test('get with nothing selected is not found', (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'releases');

  assert.throws(
    () => kpm.getGoogleProfile(null, { store }),
    (error) =>
      error instanceof kpm.NotFoundError &&
      error instanceof kpm.KpmError &&
      error.status === 2 &&
      error.message === 'no google profile is selected',
  );
});

test('list gives the names in order', (t) => {
  const { store } = tempStore(t);
  assert.deepEqual(kpm.listProfiles({ store }), []);
  addProfile(store, 'test');
  addProfile(store, 'releases');

  assert.deepEqual(kpm.listProfiles({ store }), ['releases', 'test']);
});

test('select is read back by readMeta', (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'releases');
  assert.deepEqual(kpm.readMeta({ store }), { selected: null });

  kpm.selectProfile('releases', { store });

  assert.deepEqual(kpm.readMeta({ store }), { selected: 'releases' });
});

test('select of a profile that is not there is not found', (t) => {
  const { store } = tempStore(t);

  assert.throws(() => kpm.selectProfile('releases', { store }), kpm.NotFoundError);
});

test('edit replaces what the profile points at', (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'releases');
  const other = { project: 'p', location: 'l', repository: 'other' };

  kpm.editGoogleProfile('releases', other, { store });

  assert.deepEqual(kpm.getGoogleProfile('releases', { store }), other);
});

test('edit of a profile that is not there is not found', (t) => {
  const { store } = tempStore(t);

  assert.throws(() => kpm.editGoogleProfile('releases', GOOGLE, { store }), kpm.NotFoundError);
});

test('delete removes the profile and its selection', (t) => {
  const { store } = tempStore(t);
  addProfile(store, 'releases', true);

  kpm.deleteProfile('releases', { store });

  assert.deepEqual(kpm.listProfiles({ store }), []);
  assert.equal(kpm.readMeta({ store }).selected, null);
});

test('a name that is a path is an invalid argument', (t) => {
  const { store } = tempStore(t);

  assert.throws(
    () => kpm.createGoogleProfile('../escape', GOOGLE, { store }),
    kpm.InvalidArgumentError,
  );
});

test('arguments of the wrong type are type errors', (t) => {
  const { store } = tempStore(t);

  assert.throws(() => kpm.selectProfile(7, { store }), TypeError);
  assert.throws(() => kpm.createGoogleProfile('releases', { project: 'p' }, { store }), TypeError);
  assert.throws(() => kpm.listProfiles({ store: '/tmp/somewhere' }), TypeError);
});

test('the store knows its directory, and cannot be used once closed', (t) => {
  const { store, directory } = tempStore(t);
  assert.equal(store.path, directory);

  store.close();
  store.close();

  assert.throws(() => kpm.listProfiles({ store }), /the store is closed/);
});
