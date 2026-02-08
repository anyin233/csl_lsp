const test = require('node:test');
const assert = require('node:assert/strict');

const extension = require('../extension');

test('extension exports activate and deactivate', () => {
  assert.equal(typeof extension.activate, 'function');
  assert.equal(typeof extension.deactivate, 'function');
  assert.equal(typeof extension.registerShowInterfaceDocCommand, 'function');
});

test('buildServerOptions returns null when no server command is available', () => {
  const options = extension.buildServerOptions({ extensionPath: '/tmp' }, () => null);
  assert.equal(options, null);
});

test('buildServerOptions returns command args object when command is available', () => {
  const options = extension.buildServerOptions({ extensionPath: '/tmp' }, () => '/tmp/server/csl-lsp');
  assert.deepEqual(options, {
    command: '/tmp/server/csl-lsp',
    args: []
  });
});
