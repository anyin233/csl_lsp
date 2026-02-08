const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const fsp = require('node:fs/promises');
const os = require('node:os');
const path = require('node:path');

const { ensureServerCommand } = require('../lib/bootstrap');

function writeFile(filePath, contents = '') {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, contents);
}

function writeExecutable(filePath, contents = '#!/bin/sh\necho ok\n') {
  writeFile(filePath, contents);
  try {
    fs.chmodSync(filePath, 0o755);
  } catch {
    // chmod may fail on some filesystems; path-based checks are still valid.
  }
}

test('ensureServerCommand returns bundled command immediately when available', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const bundledPath = path.join(extensionPath, 'server', 'linux-x64', 'csl-lsp');
  writeExecutable(bundledPath);

  const result = await ensureServerCommand(extensionPath, {
    platform: 'linux',
    arch: 'x64',
    pathEnv: ''
  });

  assert.deepEqual(result, { command: bundledPath, reason: 'existing' });
});

test('ensureServerCommand returns cargo-not-found when cargo is unavailable', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const result = await ensureServerCommand(extensionPath, {
    resolveCommandFromPath: () => null,
    pathEnv: ''
  });

  assert.equal(result.command, null);
  assert.equal(result.reason, 'cargo-not-found');
});

test('ensureServerCommand returns source-missing when bundled source is absent', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const result = await ensureServerCommand(extensionPath, {
    resolveCommandFromPath: (binaryName) => {
      if (binaryName === 'cargo') {
        return '/usr/bin/cargo';
      }

      return null;
    }
  });

  assert.equal(result.command, null);
  assert.equal(result.reason, 'source-missing');
});

test('ensureServerCommand builds and installs binary when source and cargo are available', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const sourceDir = path.join(extensionPath, 'lsp-source');
  writeFile(path.join(sourceDir, 'Cargo.toml'), '[package]\nname = "csl-lsp"\nversion = "0.1.0"\n');

  const log = [];
  const result = await ensureServerCommand(extensionPath, {
    platform: 'linux',
    arch: 'x64',
    resolveCommandFromPath: () => '/usr/bin/cargo',
    execFile: async (command, args, options) => {
      log.push({ command, args, cwd: options.cwd });
      const targetDirIndex = args.indexOf('--target-dir');
      const buildDir = args[targetDirIndex + 1];
      await fsp.mkdir(path.join(buildDir, 'release'), { recursive: true });
      await fsp.writeFile(path.join(buildDir, 'release', 'csl-lsp'), 'binary');
      return { stdout: '', stderr: '' };
    }
  });

  assert.equal(result.reason, 'built');
  assert.ok(result.command.endsWith(path.join('server', 'linux-x64', 'csl-lsp')));
  assert.equal(fs.existsSync(result.command), true);
  assert.equal(log.length, 1);
});

test('ensureServerCommand prefers building bundled source over PATH csl-lsp', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const sourceDir = path.join(extensionPath, 'lsp-source');
  writeFile(path.join(sourceDir, 'Cargo.toml'), '[package]\nname = "csl-lsp"\nversion = "0.1.0"\n');

  const binDir = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-bin-'));
  writeExecutable(path.join(binDir, 'csl-lsp'));
  writeExecutable(path.join(binDir, 'cargo'));

  const result = await ensureServerCommand(extensionPath, {
    platform: 'linux',
    arch: 'x64',
    pathEnv: binDir,
    execFile: async (_command, args) => {
      const targetDirIndex = args.indexOf('--target-dir');
      const buildDir = args[targetDirIndex + 1];
      await fsp.mkdir(path.join(buildDir, 'release'), { recursive: true });
      await fsp.writeFile(path.join(buildDir, 'release', 'csl-lsp'), 'new-binary');
      return { stdout: '', stderr: '' };
    }
  });

  assert.equal(result.reason, 'built');
  assert.notEqual(result.command, path.join(binDir, 'csl-lsp'));
  assert.ok(result.command.endsWith(path.join('server', 'linux-x64', 'csl-lsp')));
});

test('ensureServerCommand falls back to PATH csl-lsp when source is unavailable', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const binDir = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-bin-'));
  const pathServer = path.join(binDir, 'csl-lsp');
  writeExecutable(pathServer);

  const result = await ensureServerCommand(extensionPath, {
    platform: 'linux',
    arch: 'x64',
    pathEnv: binDir
  });

  assert.equal(result.command, pathServer);
  assert.equal(result.reason, 'path-fallback');
});
