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

test('ensureServerCommand returns existing command immediately when already resolvable', async () => {
  const command = '/bin/csl-lsp';
  const result = await ensureServerCommand('/tmp/ext', {
    resolveServerCommand: () => command
  });

  assert.deepEqual(result, { command, reason: 'existing' });
});

test('ensureServerCommand returns cargo-not-found when cargo is unavailable', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const result = await ensureServerCommand(extensionPath, {
    resolveServerCommand: () => null,
    resolveCommandFromPath: () => null,
    pathEnv: ''
  });

  assert.equal(result.command, null);
  assert.equal(result.reason, 'cargo-not-found');
});

test('ensureServerCommand returns source-missing when bundled source is absent', async () => {
  const extensionPath = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-ext-'));
  const result = await ensureServerCommand(extensionPath, {
    resolveServerCommand: () => null,
    resolveCommandFromPath: () => '/usr/bin/cargo'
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
    resolveServerCommand: () => null,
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
