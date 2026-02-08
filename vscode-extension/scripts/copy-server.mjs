import path from 'node:path';
import fs from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { copyServerBinary } from '../lib/copy-server.js';
import serverPathHelpers from '../lib/server-path.js';

const { targetKey } = serverPathHelpers;

const currentFile = fileURLToPath(import.meta.url);
const scriptDir = path.dirname(currentFile);
const extensionRoot = path.resolve(scriptDir, '..');
const repoRoot = path.resolve(extensionRoot, '..');

const binaryName = process.platform === 'win32' ? 'csl-lsp.exe' : 'csl-lsp';
const sourcePath = path.join(repoRoot, 'target', 'release', binaryName);
const serverRoot = path.join(extensionRoot, 'server');
const destinationDir = path.join(serverRoot, targetKey(process.platform, process.arch));

await fs.rm(serverRoot, { recursive: true, force: true });

const destinationPath = await copyServerBinary(sourcePath, destinationDir);
console.log(`Copied ${sourcePath} -> ${destinationPath}`);
