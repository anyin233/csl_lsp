const test = require('node:test');
const assert = require('node:assert/strict');
const fs = require('node:fs');
const path = require('node:path');

function readManifest() {
  const manifestPath = path.join(__dirname, '..', 'package.json');
  return JSON.parse(fs.readFileSync(manifestPath, 'utf8'));
}

test('manifest activates on CSL language', () => {
  const manifest = readManifest();
  assert.ok(Array.isArray(manifest.activationEvents));
  assert.ok(manifest.activationEvents.includes('onLanguage:csl'));
});

test('manifest contributes CSL language and grammar', () => {
  const manifest = readManifest();
  const languages = manifest.contributes?.languages ?? [];
  const grammars = manifest.contributes?.grammars ?? [];

  assert.ok(languages.some((entry) => entry.id === 'csl'));
  assert.ok(languages.some((entry) => (entry.extensions || []).includes('.csl')));
  assert.ok(grammars.some((entry) => entry.language === 'csl'));
});

test('manifest contributes command for interface documentation', () => {
  const manifest = readManifest();
  const commands = manifest.contributes?.commands ?? [];
  assert.ok(commands.some((entry) => entry.command === 'csl.showInterfaceDoc'));
});

test('manifest entrypoint uses bundled runtime', () => {
  const manifest = readManifest();
  assert.equal(manifest.main, './dist/extension.js');
});

test('package script for local packaging bundles extension and skips dependency scan', () => {
  const manifest = readManifest();
  const packageScript = manifest.scripts?.['package:vsix:local'] ?? '';

  assert.ok(packageScript.includes('bundle:extension'));
  assert.ok(packageScript.includes('--no-dependencies'));
});
