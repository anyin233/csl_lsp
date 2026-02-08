const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const { resolveServerCommand, targetKey } = require('../lib/server-path');

function writeExecutable(filePath) {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, '#!/bin/sh\necho ok\n');
  try {
    fs.chmodSync(filePath, 0o755);
  } catch {
    // chmod may fail on some filesystems; test remains valid for path resolution.
  }
}

test('resolveServerCommand uses bundled binary only for matching platform and arch', () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const binaryName = process.platform === 'win32' ? 'csl-lsp.exe' : 'csl-lsp';

  const darwinBundle = path.join(extensionPath, 'server', 'darwin-arm64', binaryName);
  writeExecutable(darwinBundle);

  const linuxCommand = resolveServerCommand(extensionPath, {
    platform: 'linux',
    arch: 'x64',
    pathEnv: ''
  });
  assert.equal(linuxCommand, null);

  const darwinCommand = resolveServerCommand(extensionPath, {
    platform: 'darwin',
    arch: 'arm64',
    pathEnv: ''
  });
  assert.equal(darwinCommand, darwinBundle);
});

test('resolveServerCommand falls back to PATH binary when bundle is absent', () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const binaryName = process.platform === 'win32' ? 'csl-lsp.exe' : 'csl-lsp';

  const binDir = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-bin-'));
  const fakeBinary = path.join(binDir, binaryName);
  writeExecutable(fakeBinary);

  const command = resolveServerCommand(extensionPath, {
    platform: process.platform,
    arch: process.arch,
    pathEnv: binDir
  });
  assert.equal(command, fakeBinary);
});

test('resolveServerCommand returns null when no compatible bundle and no PATH command exist', () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));

  const command = resolveServerCommand(extensionPath, {
    platform: process.platform,
    arch: process.arch,
    pathEnv: ''
  });
  assert.equal(command, null);
});

test('targetKey formats platform and arch', () => {
  assert.equal(targetKey('linux', 'x64'), 'linux-x64');
});
