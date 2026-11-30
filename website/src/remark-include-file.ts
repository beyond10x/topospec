// A remark plugin of the docs: a fenced code block whose meta names `file=<path>` and that holds
// nothing is filled with that file, read at build time relative to the page. It includes only the
// transcripts: a `.txt` file directly in website/getting-started/ that git tracks
// (src/tracked.ts). A Rust test of the CLI runs the command of each transcript and compares it
// with what the command prints, and asserts that the `file=` blocks of website/getting-started.md
// are those transcripts, each once (crates/topospec-cli/tests/getting_started.rs), so the page
// shows exactly the files the test holds. Any other file, or a block that holds text of its own,
// fails the build.

import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {tracked} from './tracked';

// The site directory, found from this file (website/src/).
const siteDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');
const root = path.resolve(siteDir, '..');

/** The directory of the transcripts, relative to the site directory. */
const TRANSCRIPTS = 'getting-started';

interface Node {
  type: string;
  meta?: string | null;
  value?: string;
  children?: Node[];
}

const FILE = /(?:^|\s)file=(\S+)/;

function visit(node: Node, each: (node: Node) => void): void {
  each(node);
  for (const child of node.children ?? []) visit(child, each);
}

export default function remarkIncludeFile() {
  return (tree: Node, file: {path?: string}): void => {
    if (!file.path) return;
    const page = path.relative(root, file.path).split(path.sep).join('/');
    visit(tree, (node) => {
      if (node.type !== 'code' || !node.meta) return;
      const match = FILE.exec(node.meta);
      if (!match) return;
      const included = path.resolve(path.dirname(file.path!), match[1]);
      const relative = path.relative(siteDir, included).split(path.sep).join('/');
      if (path.posix.dirname(relative) !== TRANSCRIPTS || !relative.endsWith('.txt')) {
        throw new Error(`${page}: file=${match[1]} is not a transcript: a .txt file directly in website/${TRANSCRIPTS}/`);
      }
      if (node.value) throw new Error(`${page}: the block with file=${match[1]} holds text of its own`);
      if (!tracked(root).files.has(`website/${relative}`)) {
        throw new Error(`${page}: file=${match[1]} is not a file git tracks`);
      }
      node.value = fs.readFileSync(included, 'utf8').replace(/\n$/, '');
      node.meta = node.meta.replace(FILE, '').trim() || null;
    });
  };
}
