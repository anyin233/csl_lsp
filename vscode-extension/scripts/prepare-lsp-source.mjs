import path from 'node:path';
import { fileURLToPath } from 'node:url';
import stageSourceHelpers from '../lib/stage-source.js';

const { stageLspSource } = stageSourceHelpers;

const currentFile = fileURLToPath(import.meta.url);
const scriptDir = path.dirname(currentFile);
const extensionRoot = path.resolve(scriptDir, '..');
const repoRoot = path.resolve(extensionRoot, '..');

const stagedDir = await stageLspSource(repoRoot, extensionRoot);
console.log(`Staged Rust source into ${stagedDir}`);
