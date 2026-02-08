const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const os = require('node:os');
const path = require('node:path');

const { stageLspSource } = require('../lib/stage-source');

function writeFile(filePath, content = '') {
  fs.mkdirSync(path.dirname(filePath), { recursive: true });
  fs.writeFileSync(filePath, content);
}

test('stageLspSource copies Cargo files and src tree', async () => {
  const tempRoot = fs.mkdtempSync(path.join(os.tmpdir(), 'csl-stage-'));
  const repoRoot = path.join(tempRoot, 'repo');
  const extensionRoot = path.join(tempRoot, 'ext');

  writeFile(path.join(repoRoot, 'Cargo.toml'), '[package]\nname="csl-lsp"\n');
  writeFile(path.join(repoRoot, 'Cargo.lock'), '# lock\n');
  writeFile(path.join(repoRoot, 'src', 'main.rs'), 'fn main() {}\n');

  const stagedDir = await stageLspSource(repoRoot, extensionRoot);

  assert.equal(stagedDir, path.join(extensionRoot, 'lsp-source'));
  assert.equal(fs.existsSync(path.join(stagedDir, 'Cargo.toml')), true);
  assert.equal(fs.existsSync(path.join(stagedDir, 'Cargo.lock')), true);
  assert.equal(fs.existsSync(path.join(stagedDir, 'src', 'main.rs')), true);
});
