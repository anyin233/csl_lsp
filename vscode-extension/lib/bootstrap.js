const fs = require('node:fs');
const fsp = require('node:fs/promises');
const path = require('node:path');
const { execFile: execFileCb } = require('node:child_process');
const { promisify } = require('node:util');

const {
  binaryNameForPlatform,
  targetKey,
  resolveBundledServerPath,
  resolveCommandFromPath
} = require('./server-path');

const execFile = promisify(execFileCb);

async function ensureServerCommand(
  extensionPath,
  {
    platform = process.platform,
    arch = process.arch,
    pathEnv = process.env.PATH || '',
    resolveBundledServerPath: resolveBundled = resolveBundledServerPath,
    resolveCommandFromPath: resolveFromPath = resolveCommandFromPath,
    execFile: exec = execFile,
    sourceDir = path.join(extensionPath, 'lsp-source')
  } = {}
) {
  const bundled = resolveBundled(extensionPath, platform, arch);
  if (bundled) {
    return { command: bundled, reason: 'existing' };
  }

  const manifestPath = path.join(sourceDir, 'Cargo.toml');
  const hasBundledSource = fs.existsSync(manifestPath);
  const cargoBinary = platform === 'win32' ? 'cargo.exe' : 'cargo';
  const cargoPath = resolveFromPath(cargoBinary, pathEnv, platform);

  if (hasBundledSource && cargoPath) {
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

  const serverBinary = binaryNameForPlatform(platform);
  const pathFallback = resolveFromPath(serverBinary, pathEnv, platform);
  if (pathFallback) {
    return { command: pathFallback, reason: 'path-fallback' };
  }

  if (!cargoPath) {
    return { command: null, reason: 'cargo-not-found' };
  }

  if (!hasBundledSource) {
    return { command: null, reason: 'source-missing' };
  }

  return { command: null, reason: 'build-skipped' };
}

module.exports = {
  ensureServerCommand
};
