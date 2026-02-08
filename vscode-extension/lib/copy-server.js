const fs = require('node:fs/promises');
const path = require('node:path');

async function copyServerBinary(sourcePath, destinationDir) {
  const fileName = path.basename(sourcePath);
  await fs.mkdir(destinationDir, { recursive: true });

  const destinationPath = path.join(destinationDir, fileName);
  await fs.copyFile(sourcePath, destinationPath);

  if (process.platform !== 'win32') {
    await fs.chmod(destinationPath, 0o755);
  }

  return destinationPath;
}

module.exports = {
  copyServerBinary
};
