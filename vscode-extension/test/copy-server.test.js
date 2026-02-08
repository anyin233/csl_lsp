const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const { copyServerBinary } = require('../lib/copy-server');

test('copyServerBinary copies release binary into server directory', async () => {
  const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-copy-'));
  const source = path.join(tempRoot, process.platform === 'win32' ? 'csl-lsp.exe' : 'csl-lsp');
  const destDir = path.join(tempRoot, 'bundle');
  fs.writeFileSync(source, 'binary');

  const copied = await copyServerBinary(source, destDir);

  assert.equal(fs.existsSync(copied), true);
  assert.equal(fs.readFileSync(copied, 'utf8'), 'binary');
});
