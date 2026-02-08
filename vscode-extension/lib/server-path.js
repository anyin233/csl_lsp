const fs = require('node:fs');
const path = require('node:path');

function binaryNameForPlatform(platform = process.platform) {
  return platform === 'win32' ? 'csl-lsp.exe' : 'csl-lsp';
}

function targetKey(platform = process.platform, arch = process.arch) {
  return `${platform}-${arch}`;
}

function resolveBundledServerPath(
  extensionPath,
  platform = process.platform,
  arch = process.arch
) {
  const binaryName = binaryNameForPlatform(platform);
  const bundled = path.join(extensionPath, 'server', targetKey(platform, arch), binaryName);

  if (fs.existsSync(bundled)) {
    return bundled;
  }

  return null;
}

function resolveCommandFromPath(
  binaryName,
  pathEnv = process.env.PATH || '',
  platform = process.platform
) {
  if (!pathEnv) {
    return null;
  }

  const delimiter = platform === 'win32' ? ';' : ':';
  const searchPaths = pathEnv.split(delimiter).filter(Boolean);

  for (const dir of searchPaths) {
    const candidate = path.join(dir, binaryName);
    if (fs.existsSync(candidate)) {
      return candidate;
    }
  }

  return null;
}

function resolveServerCommand(
  extensionPath,
  {
    platform = process.platform,
    arch = process.arch,
    pathEnv = process.env.PATH || ''
  } = {}
) {
  const bundled = resolveBundledServerPath(extensionPath, platform, arch);
  if (bundled) {
    return bundled;
  }

  const binaryName = binaryNameForPlatform(platform);
  return resolveCommandFromPath(binaryName, pathEnv, platform);
}

module.exports = {
  binaryNameForPlatform,
  targetKey,
  resolveBundledServerPath,
  resolveCommandFromPath,
  resolveServerCommand
};
