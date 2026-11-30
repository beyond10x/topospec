// A remark plugin of the docs: a fenced code block whose meta names `file=<path>` and that holds
// nothing is filled with that file, read at build time relative to the page. The getting-started
// page shows the transcripts under website/getting-started/ this way, which a Rust test of the CLI
// compares with what the commands print (crates/topospec-cli/tests/getting_started.rs), so the
// page shows exactly the files the test holds. A missing file, a path that leaves the site
// directory or a block that holds text of its own fails the build.

import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

// The site directory, found from this file (website/src/).
const siteDir = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..');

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
    const page = path.relative(siteDir, file.path).split(path.sep).join('/');
    visit(tree, (node) => {
      if (node.type !== 'code' || !node.meta) return;
      const match = FILE.exec(node.meta);
      if (!match) return;
      const included = path.resolve(path.dirname(file.path!), match[1]);
      const relative = path.relative(siteDir, included);
      if (relative.startsWith('..') || path.isAbsolute(relative)) {
        throw new Error(`${page}: file=${match[1]} leaves the site directory`);
      }
      if (node.value) throw new Error(`${page}: the block with file=${match[1]} holds text of its own`);
      if (!fs.existsSync(included)) throw new Error(`${page}: file=${match[1]} does not exist`);
      node.value = fs.readFileSync(included, 'utf8').replace(/\n$/, '');
      node.meta = node.meta.replace(FILE, '').trim() || null;
    });
  };
}
