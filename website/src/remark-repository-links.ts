// A remark plugin of the docs, run before Docusaurus resolves Markdown links. The pages are read in
// place from the repository (docs/*.md, the design document, website/getting-started.md), and they
// link to repository files that are not pages of the site: the fixtures, spec/, ci/, kpis/ and the
// records beside the pages. Such a link is rewritten to the file or directory on the default branch
// of the repository on GitHub. The build fails on such a link when
//
// - its target lies outside the repository;
// - git does not track its target (src/tracked.ts): a path that does not exist, and one the working
//   tree holds but git ignores or was never added, which the published site would link to nothing;
// - it has an anchor its target does not have on GitHub: for a Markdown file, an anchor of a heading
//   by GitHub's heading-slug rule or of an HTML `id` (src/github-anchors.mts); for any other file, a
//   line anchor `#L<n>` or `#L<n>-L<m>` within its lines; a directory takes none.
//
// A link to a page is left to Docusaurus, which fails the build when it or its anchor does not
// resolve (`onBrokenMarkdownLinks` and `onBrokenAnchors: 'throw'`).

import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import {githubAnchors} from './github-anchors.mts';
import {tracked} from './tracked';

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

/** Why the anchor `id` does not lead anywhere in the tracked file `relative`, or undefined. */
function missingAnchor(relative: string, id: string): string | undefined {
  const text = fs.readFileSync(path.join(root, relative), 'utf8');
  if (/\.(?:md|markdown)$/i.test(relative)) {
    return githubAnchors(text).has(id) ? undefined : `${relative} has no heading or element with the anchor #${id}`;
  }
  const line = /^L([1-9][0-9]*)(?:-L([1-9][0-9]*))?$/.exec(id);
  const count = text.split('\n').length - (text.endsWith('\n') ? 1 : 0);
  if (line && Number(line[1]) <= count && (line[2] === undefined || (Number(line[1]) <= Number(line[2]) && Number(line[2]) <= count))) {
    return undefined;
  }
  return `${relative} is not Markdown, and #${id} is not a line anchor #L<n> or #L<n>-L<m> within its ${count} lines`;
}

export default function remarkRepositoryLinks(options: Options) {
  const pages = new Set(options.pages);
  return (tree: Node, file: {path?: string}): void => {
    if (!file.path) return;
    const source = path.relative(root, file.path).split(path.sep).join('/');
    const {files, directories} = tracked(root);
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
      const broken = (why: string): Error => new Error(`${source}: broken link ${node.url}: ${why}`);
      const isFile = files.has(relative);
      if (!isFile && !directories.has(relative)) {
        throw broken(fs.existsSync(absolute)
          ? `${relative || '.'} is not tracked by git (ignored or never added)`
          : `${relative || '.'} does not exist in the repository`);
      }
      if (anchor !== undefined) {
        const id = decodeURIComponent(anchor.slice(1));
        const why = isFile ? missingAnchor(relative, id) : `${relative || '.'} is a directory, which takes no anchor`;
        if (why !== undefined) throw broken(why);
      }
      const where = relative === '' ? '' : `/${relative}`;
      node.url = `${options.repository}/${isFile ? 'blob' : 'tree'}/${options.branch}${where}${anchor ?? ''}`;
    });
  };
}
