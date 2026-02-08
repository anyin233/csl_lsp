const fs = require('node:fs');
const fsp = require('node:fs/promises');
const path = require('node:path');
const { execFile: execFileCb } = require('node:child_process');
const { promisify } = require('node:util');

const {
  binaryNameForPlatform,
  targetKey,
  resolveServerCommand,
  resolveCommandFromPath
} = require('./server-path');

const execFile = promisify(execFileCb);

async function ensureServerCommand(
  extensionPath,
  {
    platform = process.platform,
    arch = process.arch,
    pathEnv = process.env.PATH || '',
    resolveServerCommand: resolveServer = resolveServerCommand,
    resolveCommandFromPath: resolveFromPath = resolveCommandFromPath,
    execFile: exec = execFile,
    sourceDir = path.join(extensionPath, 'lsp-source')
  } = {}
) {
  const existing = resolveServer(extensionPath, { platform, arch, pathEnv });
  if (existing) {
    return { command: existing, reason: 'existing' };
  }

  const cargoName = platform === 'win32' ? 'cargo.exe' : 'cargo';
  const cargoPath = resolveFromPath(cargoName, pathEnv, platform);
  if (!cargoPath) {
    return { command: null, reason: 'cargo-not-found' };
  }

  const manifestPath = path.join(sourceDir, 'Cargo.toml');
  if (!fs.existsSync(manifestPath)) {
    return { command: null, reason: 'source-missing' };
  }

  const buildDir = path.join(extensionPath, '.lsp-build', targetKey(platform, arch));
  await fsp.mkdir(buildDir, { recursive: true });

  await exec(
    cargoPath,
    ['build', '--release', '--locked', '--manifest-path', manifestPath, '--target-dir', buildDir],
    { cwd: sourceDir }
  );

  const binaryName = binaryNameForPlatform(platform);
  const builtBinary = path.join(buildDir, 'release', binaryName);
  if (!fs.existsSync(builtBinary)) {
    return { command: null, reason: 'build-output-missing' };
  }

  const destinationDir = path.join(extensionPath, 'server', targetKey(platform, arch));
  await fsp.mkdir(destinationDir, { recursive: true });

  const destinationBinary = path.join(destinationDir, binaryName);
  await fsp.copyFile(builtBinary, destinationBinary);

  if (platform !== 'win32') {
    try {
      await fsp.chmod(destinationBinary, 0o755);
    } catch {
      // best-effort executable bit
    }
  }

  return { command: destinationBinary, reason: 'built' };
}

module.exports = {
  ensureServerCommand
};
