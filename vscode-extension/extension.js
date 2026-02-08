const { resolveServerCommand } = require('./lib/server-path');
const { ensureServerCommand } = require('./lib/bootstrap');

let client;

function registerShowInterfaceDocCommand(vscode, context) {
  const command = vscode.commands.registerCommand('csl.showInterfaceDoc', async () => {
    const editor = vscode.window.activeTextEditor;
    if (!editor || editor.document.languageId !== 'csl') {
      vscode.window.showInformationMessage('Open a CSL file and place the cursor on an interface.');
      return;
    }

    await vscode.commands.executeCommand('editor.action.showHover');
  });

  context.subscriptions.push(command);
  return command;
}

function buildClientOptions(vscode) {
  return {
    documentSelector: [{ scheme: 'file', language: 'csl' }],
    synchronize: {
      fileEvents: vscode.workspace.createFileSystemWatcher('**/*.csl')
    }
  };
}

function buildServerOptions(context, resolver = resolveServerCommand) {
  const command = resolver(context.extensionPath);
  if (!command) {
    return null;
  }

  return {
    command,
    args: []
  };
}

async function activate(context) {
  const vscode = require('vscode');
  const { LanguageClient } = require('vscode-languageclient/node');

  const resolution = await vscode.window.withProgress(
    {
      location: vscode.ProgressLocation.Window,
      title: 'Preparing CSL language server'
    },
    async () => ensureServerCommand(context.extensionPath)
  );

  const serverOptions = buildServerOptions(context, () => resolution.command);
  if (!serverOptions) {
    const reason = resolution?.reason ?? 'unknown';
    vscode.window.showErrorMessage(
      `CSL Language Server unavailable (${reason}). ` +
        'Install cargo and retry, or install csl-lsp in PATH.'
    );
    return;
  }

  const clientOptions = buildClientOptions(vscode);
  registerShowInterfaceDocCommand(vscode, context);

  client = new LanguageClient(
    'cslLsp',
    'CSL Language Server',
    serverOptions,
    clientOptions
  );

  context.subscriptions.push(client.start());
}

function deactivate() {
  if (!client) {
    return undefined;
  }

  const pending = client.stop().catch(() => undefined);
  client = undefined;
  return pending;
}

module.exports = {
  activate,
  deactivate,
  buildClientOptions,
  buildServerOptions,
  registerShowInterfaceDocCommand
};
