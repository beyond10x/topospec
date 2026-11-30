// A remark plugin of the docs, run before Docusaurus resolves Markdown links. The pages are read in
// place from the repository (docs/*.md, the design document, website/getting-started.md), and they
// link to repository files that are not pages of the site: the fixtures, spec/, ci/, kpis/ and the
// records beside the pages. Such a link is rewritten to the file or directory on the default branch
// of the repository on GitHub. A relative link whose target does not exist in the repository, or
// lies outside it, fails the build: a rewritten link would otherwise hide a broken one. A link to a
// page is left to Docusaurus, which fails the build when it does not resolve
// (`onBrokenMarkdownLinks: 'throw'`).

import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

// The repository root, found from this file (website/src/) and not passed as an option: an
// absolute path in an option can reach the client bundle, and it is a path of the build machine.
const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '..', '..');

interface Node {
  type: string;
  url?: string;
  children?: Node[];
}

export interface Options {
  /** The repository on GitHub, `https://github.com/<owner>/<name>`. */
  repository: string;
  /** The default branch the rewritten links point to. */
  branch: string;
  /** The files that are pages of the site, relative to the repository root, `/`-separated. */
  pages: string[];
}

/** A link that names a scheme (`https:`, `mailto:`), a site route (`/docs/...`) or an anchor. */
function isExternalOrRoute(url: string): boolean {
  return /^[a-zA-Z][a-zA-Z0-9+.-]*:/.test(url) || url.startsWith('/') || url.startsWith('#');
}

function visit(node: Node, each: (node: Node) => void): void {
  each(node);
  for (const child of node.children ?? []) visit(child, each);
}

export default function remarkRepositoryLinks(options: Options) {
  const pages = new Set(options.pages);
  return (tree: Node, file: {path?: string}): void => {
    if (!file.path) return;
    const source = path.relative(root, file.path).split(path.sep).join('/');
    visit(tree, (node) => {
      if ((node.type !== 'link' && node.type !== 'definition') || !node.url) return;
      if (isExternalOrRoute(node.url)) return;
      const [target, anchor] = node.url.split(/(?=#)/, 2) as [string, string | undefined];
      const absolute = path.resolve(path.dirname(file.path!), decodeURIComponent(target));
      const relative = path.relative(root, absolute).split(path.sep).join('/');
      if (relative.startsWith('..') || path.isAbsolute(relative)) {
        throw new Error(`${source}: the link ${node.url} leaves the repository`);
      }
      if (pages.has(relative)) return;
      if (!fs.existsSync(absolute)) {
        throw new Error(`${source}: broken link ${node.url}: ${relative || '.'} does not exist in the repository`);
      }
      const kind = fs.statSync(absolute).isDirectory() ? 'tree' : 'blob';
      const where = relative === '' ? '' : `/${relative}`;
      node.url = `${options.repository}/${kind}/${options.branch}${where}${anchor ?? ''}`;
    });
  };
}
