'use strict';

/** What the tests share: a store on a temporary directory, and a stand-in registry. */

const { spawn } = require('node:child_process');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');
const kpm = require('..');

/** The ending of a binary's file name on the machine the tests run on. */
const EXE_SUFFIX = process.platform === 'win32' ? '.exe' : '';

/**
 * Opens a store on a temporary directory of its own, removed when the test ends.
 *
 * @param {import('node:test').TestContext} t the test
 * @returns {{ store: kpm.Store, directory: string }} the store and its directory
 */
function tempStore(t) {
  const directory = fs.realpathSync(fs.mkdtempSync(path.join(os.tmpdir(), 'kpm-node-test-')));
  const store = new kpm.Store(directory);
  t.after(() => {
    store.close();
    fs.rmSync(directory, { recursive: true, force: true });
  });
  return { store, directory };
}

/** Saves a Google profile in a store. */
function addProfile(store, name = 'test', selected = false) {
  kpm.createGoogleProfile(
    name,
    { project: 'something-123456', location: 'europe-west2', repository: 'test' },
    { store },
  );
  if (selected) kpm.selectProfile(name, { store });
}

/** Puts a binary for a version of `kioko-compiler` in a store's directory. */
function addBinary(directory, version, contents = version) {
  const versionDirectory = path.join(directory, 'bin', 'kioko-compiler', version);
  fs.mkdirSync(versionDirectory, { recursive: true });
  const binary = path.join(versionDirectory, `kioko-compiler${EXE_SUFFIX}`);
  fs.writeFileSync(binary, contents, { mode: 0o755 });
  return binary;
}

/**
 * Puts a version of the bundle `tools` in a store's directory. Two of its files have the name
 * `convert`.
 */
function addBundle(directory, version, contents = version) {
  const bundle = path.join(directory, 'bundle', 'tools', version);
  const files = ['a/convert', 'b/convert', 'docs/notes.txt'];
  for (const file of files) {
    fs.mkdirSync(path.join(bundle, path.dirname(file)), { recursive: true });
    fs.writeFileSync(path.join(bundle, file), contents, { mode: 0o755 });
  }
  const manifest = { files: files.map((file) => ({ name: path.basename(file), path: file })) };
  fs.writeFileSync(path.join(bundle, 'manifest.json'), JSON.stringify(manifest));
  return bundle;
}

// the stand-in registry: answers each request with the next body, and prints what it was
// asked. It runs in a process of its own because the calls under test hold up this one.
const SERVER = `
const http = require('node:http');
const bodies = JSON.parse(process.argv[1]);
const server = http.createServer((request, response) => {
  console.log(JSON.stringify({ url: request.url, authorization: request.headers.authorization }));
  response.writeHead(200, { 'content-type': 'application/json' });
  response.end(bodies.shift());
});
server.listen(0, '127.0.0.1', () => console.log(server.address().port));
`;

// a stand-in registry that keeps what is pushed to it, so it can be pulled again. It prints the
// name of each file it takes.
const UPLOAD_SERVER = `
const http = require('node:http');
const files = new Map();
const sessions = [];
const server = http.createServer(async (request, response) => {
  const chunks = [];
  for await (const chunk of request) chunks.push(chunk);
  const body = Buffer.concat(chunks);
  if (request.method === 'POST') {
    // says which file is coming, and is told where to send it
    const { packageId, versionId, filename } = JSON.parse(body);
    sessions.push([packageId, versionId, filename].join(':'));
    const location = 'http://' + request.headers.host + '/session/' + (sessions.length - 1);
    response.writeHead(200, { location }).end();
  } else if (request.method === 'PUT') {
    const name = sessions[Number(request.url.split('/').pop())];
    const operation = { name: 'operations/1', done: true };
    if (files.has(name)) operation.error = { code: 6, message: 'the file already exists' };
    else {
      files.set(name, body);
      console.log(JSON.stringify(name));
    }
    response.end(JSON.stringify({ operation }));
  } else {
    const name = request.url.split('/files/')[1].split(':download')[0];
    if (files.has(name)) response.end(files.get(name));
    else response.writeHead(404).end();
  }
});
server.listen(0, '127.0.0.1', () => console.log(server.address().port));
`;

/**
 * Starts a stand-in registry that keeps what is pushed to it.
 *
 * @param {import('node:test').TestContext} t the test
 * @returns {Promise<{ host: string, requests: () => Promise<string[]> }>} as for serve, but with
 *   the names of the files it took, `<package>:<version>:<file name>`, in place of requests
 */
function serveUploads(t) {
  return start(t, UPLOAD_SERVER, []);
}

/**
 * Starts a stand-in registry that answers one request per body given, in order.
 *
 * @param {import('node:test').TestContext} t the test
 * @param {string[]} bodies the body of each answer
 * @returns {Promise<{ host: string, requests: () => Promise<object[]> }>} the URL of the
 *   stand-in, and a way to stop it and read the requests it was sent
 */
function serve(t, bodies) {
  return start(t, SERVER, [JSON.stringify(bodies)]);
}

/** Starts a server in a process of its own, which prints its port and then a line of JSON for
 * each thing it wants known. */
function start(t, script, args) {
  const child = spawn(process.execPath, ['-e', script, ...args], {
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  t.after(() => child.kill());
  let output = '';
  return new Promise((resolve, reject) => {
    child.once('error', reject);
    child.stdout.on('data', (chunk) => {
      const first = output === '';
      output += chunk;
      if (!first || !output.includes('\n')) return;
      const port = output.slice(0, output.indexOf('\n'));
      resolve({
        host: `http://127.0.0.1:${port}`,
        requests: () =>
          new Promise((done) => {
            child.once('close', () =>
              done(output.trim().split('\n').slice(1).map((line) => JSON.parse(line))),
            );
            child.kill();
          }),
      });
    });
  });
}

module.exports = { EXE_SUFFIX, addBinary, addBundle, addProfile, kpm, serve, serveUploads, tempStore };
