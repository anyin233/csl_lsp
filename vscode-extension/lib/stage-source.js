const fsp = require('node:fs/promises');
const path = require('node:path');

async function copyTree(source, destination) {
  const stat = await fsp.stat(source);
  if (stat.isDirectory()) {
    await fsp.mkdir(destination, { recursive: true });
    const entries = await fsp.readdir(source, { withFileTypes: true });
    for (const entry of entries) {
      await copyTree(path.join(source, entry.name), path.join(destination, entry.name));
    }
    return;
  }

  await fsp.mkdir(path.dirname(destination), { recursive: true });
  await fsp.copyFile(source, destination);
}

async function stageLspSource(repoRoot, extensionRoot) {
  const destination = path.join(extensionRoot, 'lsp-source');
  await fsp.rm(destination, { recursive: true, force: true });
  await fsp.mkdir(destination, { recursive: true });

  await copyTree(path.join(repoRoot, 'Cargo.toml'), path.join(destination, 'Cargo.toml'));
  await copyTree(path.join(repoRoot, 'Cargo.lock'), path.join(destination, 'Cargo.lock'));
  await copyTree(path.join(repoRoot, 'src'), path.join(destination, 'src'));

  return destination;
}

module.exports = {
  stageLspSource
};
