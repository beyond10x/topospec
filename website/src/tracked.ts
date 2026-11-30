// The files of the repository, as git tracks them. The site judges what exists by this list, not by
// the working tree: a page, a link target and an included transcript exist when git tracks them, so
// a file that is ignored or not yet added (a build output, a local note) is not linked from the
// published site, where it would not exist. The list is read once per build, with `git ls-files`
// run in the repository root.

import {execFileSync} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';

export interface Tracked {
  /** Every tracked file that the working tree holds, relative to the root, `/`-separated. */
  files: Set<string>;
  /** Every directory that holds a tracked file, relative to the root; `''` is the root. */
  directories: Set<string>;
}

const lists = new Map<string, Tracked>();

/** The tracked files and directories of the repository at `root`, read once per process. */
export function tracked(root: string): Tracked {
  const known = lists.get(root);
  if (known) return known;
  const output = execFileSync('git', ['ls-files', '-z'], {cwd: root, encoding: 'utf8', maxBuffer: 256 * 1024 * 1024});
  const files = new Set<string>();
  const directories = new Set<string>(['']);
  for (const file of output.split('\0')) {
    if (file === '' || !fs.existsSync(path.join(root, file))) continue;
    files.add(file);
    for (let at = file.indexOf('/'); at > 0; at = file.indexOf('/', at + 1)) directories.add(file.slice(0, at));
  }
  const list = {files, directories};
  lists.set(root, list);
  return list;
}
