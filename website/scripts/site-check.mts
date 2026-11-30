// The check of the built documentation site, run by the job `Build documentation` after the build.
//
//   node scripts/site-check.mts [--site <site directory>]
//     Checks the built site under <site directory>/build (default: this site): the landing page
//     opens with the first paragraph of README.md of the repository above the site directory, and
//     no file of the build holds a machine path. Exit 1 with one line per failure.
//
//   node scripts/site-check.mts --fixtures
//     Copies the repository under .site-check/ once per fixture, plants one defect in each copy,
//     builds each copy and checks it, and expects each to fail with its own message: a broken link
//     in each of its three forms (a relative link to a file the repository does not hold, a link to
//     a route the site does not have, a link to an anchor its page does not have), on which the
//     build fails; a machine path in the output; a landing page that does not open with the first
//     paragraph of README.md. Exit 1 when a copy passes or fails for another reason.
//
// Machine paths: the absolute path of the repository being checked, and the home directories of
// Linux, macOS and Windows.

import {spawn} from 'node:child_process';
import fs from 'node:fs';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const script = fileURLToPath(import.meta.url);
const thisSite = path.resolve(path.dirname(script), '..');

/** Whitespace collapsed to single spaces, trimmed. */
function normalize(text: string): string {
  return text.replace(/\s+/g, ' ').trim();
}

/** The first paragraph of the Markdown `text` after its title: code spans and link targets dropped. */
export function firstParagraph(text: string): string {
  const lines = text.split('\n');
  let at = lines.findIndex((line) => line.startsWith('# ')) + 1;
  while (at < lines.length && lines[at].trim() === '') at += 1;
  const paragraph: string[] = [];
  while (at < lines.length && lines[at].trim() !== '') paragraph.push(lines[at++]);
  return normalize(paragraph.join(' ').replace(/`([^`]*)`/g, '$1').replace(/\[([^\]]*)\]\([^)]*\)/g, '$1'));
}

const ENTITIES: Record<string, string> = {amp: '&', lt: '<', gt: '>', quot: '"', apos: "'", nbsp: ' '};

/** The text of the HTML fragment `html`: tags dropped, entities decoded. */
function htmlText(html: string): string {
  return normalize(html.replace(/<[^>]*>/g, '').replace(/&(#x[0-9a-fA-F]+|#[0-9]+|[a-z]+);/g, (whole, name: string) => {
    if (name.startsWith('#x')) return String.fromCodePoint(parseInt(name.slice(2), 16));
    if (name.startsWith('#')) return String.fromCodePoint(parseInt(name.slice(1), 10));
    return ENTITIES[name] ?? whole;
  }));
}

// Where a paragraph ends: its end tag, or, as the minified build omits that tag, the start of a
// block element or the end of its parent.
const PARAGRAPH_END = /<\/p>|<(?:address|article|aside|blockquote|details|div|dl|fieldset|figure|footer|form|h[1-6]|header|hr|main|nav|ol|p|pre|section|table|ul)\b|<\/(?:article|aside|div|main|section)>/;

/** The text of the first paragraph of the main content of the page `html`, or undefined. */
export function landingParagraph(html: string): string | undefined {
  const main = html.search(/<main\b/);
  if (main < 0) return undefined;
  const paragraph = new RegExp(`<p\\b[^>]*>([\\s\\S]*?)(?=${PARAGRAPH_END.source})`).exec(html.slice(main));
  return paragraph ? htmlText(paragraph[1]) : undefined;
}

/** Every file under `dir`, recursively. */
function files(dir: string): string[] {
  return fs.readdirSync(dir, {withFileTypes: true}).flatMap((entry) => {
    const full = path.join(dir, entry.name);
    return entry.isDirectory() ? files(full) : [full];
  });
}

/** The machine paths a built site under the repository `root` must not hold. */
function machinePaths(root: string): string[] {
  return [root, '/home/', '/Users/', '/root/', 'C:\\Users\\', 'C:/Users/'];
}

/** The failures of the built site of the site directory `site`, one line each. */
export function check(site: string): string[] {
  const root = path.resolve(site, '..');
  const build = path.join(site, 'build');
  const failures: string[] = [];
  const index = path.join(build, 'index.html');
  if (!fs.existsSync(index)) return [`site-check: no built site: ${path.relative(site, index)} does not exist`];
  const readme = firstParagraph(fs.readFileSync(path.join(root, 'README.md'), 'utf8'));
  const landing = landingParagraph(fs.readFileSync(index, 'utf8'));
  if (landing !== readme) {
    failures.push('site-check: the landing page does not open with the first paragraph of README.md');
    failures.push(`  landing page: ${JSON.stringify(landing ?? null)}`);
    failures.push(`  README.md:    ${JSON.stringify(readme)}`);
  }
  const forbidden = machinePaths(root);
  for (const file of files(build)) {
    const text = fs.readFileSync(file, 'utf8');
    const found = forbidden.find((needle) => text.includes(needle));
    if (found !== undefined) {
      const shown = found === root ? 'the path of the repository on this machine' : JSON.stringify(found);
      failures.push(`site-check: a machine path in the built site: ${path.relative(site, file)} holds ${shown}`);
    }
  }
  return failures;
}

interface Run {
  code: number | null;
  output: string;
}

/** Runs `node <args>` in `cwd` and collects its stdout and stderr. */
function node(args: string[], cwd: string): Promise<Run> {
  return new Promise((resolve, reject) => {
    const child = spawn(process.execPath, args, {cwd, stdio: ['ignore', 'pipe', 'pipe']});
    let output = '';
    child.stdout.on('data', (chunk: Buffer) => { output += chunk.toString(); });
    child.stderr.on('data', (chunk: Buffer) => { output += chunk.toString(); });
    child.on('error', reject);
    child.on('close', (code) => resolve({code, output}));
  });
}

/** Strips ANSI colour codes. */
function plain(text: string): string {
  return text.replace(/\x1b\[[0-9;]*m/g, '');
}

interface Fixture {
  name: string;
  /** Plants the defect into the copy of the repository at `root`. */
  plant: (root: string) => void;
  /** The line of the output that shows the copy failed for its defect. */
  expect: RegExp;
}

function append(file: string, text: string): void {
  fs.appendFileSync(file, text);
}

const FIXTURES: Fixture[] = [
  {
    name: 'broken-link-file',
    plant: (root) => append(path.join(root, 'docs/format.md'), '\nSee [a file that does not exist](no-such-page.md).\n'),
    expect: /docs\/format\.md: broken link no-such-page\.md: docs\/no-such-page\.md does not exist in the repository$/,
  },
  {
    name: 'broken-link-route',
    plant: (root) => append(path.join(root, 'docs/format.md'), '\nSee [a route that does not exist](/docs/no-such-page).\n'),
    expect: /linking to \/topospec\/docs\/no-such-page$/,
  },
  {
    name: 'broken-link-anchor',
    plant: (root) => append(path.join(root, 'docs/graph.md'), '\nSee [an anchor that does not exist](format.md#no-such-heading).\n'),
    expect: /linking to \/topospec\/docs\/format#no-such-heading$/,
  },
  {
    name: 'machine-path',
    plant: (root) => append(path.join(root, 'docs/format.md'), `\nThis page was written at ${root}.\n`),
    expect: /^site-check: a machine path in the built site: build\/docs\/format\S*\.html holds /,
  },
  {
    name: 'landing-paragraph',
    plant: (root) => {
      const readme = path.join(root, 'README.md');
      const text = fs.readFileSync(readme, 'utf8');
      fs.writeFileSync(readme, text.replace('TopoSpec is a specification', 'TopoSpec was a specification'));
    },
    expect: /^site-check: the landing page does not open with the first paragraph of README\.md$/,
  },
  {
    // Adversarial fixture of story docs-site: an anchor its target does not have, where the target
    // is a repository Markdown file that is not a page (a record beside the design document). The
    // link is rewritten to GitHub, where the anchor leads nowhere.
    name: 'broken-link-anchor-repository-file',
    plant: (root) => append(path.join(root, 'docs/format.md'), '\nSee [a heading that does not exist](design/m0-foundation-review.md#no-such-heading).\n'),
    expect: /broken link design\/m0-foundation-review\.md#no-such-heading/,
  },
];

/** The paths a copy of the repository leaves out: version control, build outputs and dependencies. */
function copied(root: string, source: string): boolean {
  const relative = path.relative(root, source).split(path.sep).join('/');
  return !['.git', 'node_modules', '.docusaurus'].includes(path.basename(source)) &&
    !['target', 'website/build', 'website/.site-check'].includes(relative);
}

/** Copies the repository `root` to `copy`, which lies inside it, leaving out what `copied` refuses. */
function copyRepository(root: string, from: string, copy: string): void {
  fs.mkdirSync(copy, {recursive: true});
  for (const entry of fs.readdirSync(from, {withFileTypes: true})) {
    const source = path.join(from, entry.name);
    if (!copied(root, source)) continue;
    if (entry.isDirectory()) copyRepository(root, source, path.join(copy, entry.name));
    else if (entry.isFile()) fs.copyFileSync(source, path.join(copy, entry.name));
  }
}

/** Builds and checks the copy `fixture` under `work`; the failure line it found, or an error. */
async function runFixture(root: string, work: string, fixture: Fixture): Promise<{ok: boolean; line: string}> {
  const copy = path.join(work, fixture.name);
  copyRepository(root, root, copy);
  fixture.plant(copy);
  const site = path.join(copy, 'website');
  const docusaurus = path.join(thisSite, 'node_modules/@docusaurus/core/bin/docusaurus.mjs');
  const build = await node([docusaurus, 'build', site], site);
  const run = build.code === 0 ? await node([script, '--site', site], site) : build;
  const lines = plain(run.output).split('\n');
  const line = lines.find((l) => fixture.expect.test(l.trim()));
  if (run.code === 0) return {ok: false, line: `${fixture.name}: passed; a failure was expected`};
  if (line === undefined) {
    return {ok: false, line: `${fixture.name}: failed without the expected line ${fixture.expect}:\n${lines.slice(-30).join('\n')}`};
  }
  return {ok: true, line: `${fixture.name}: ${build.code === 0 ? 'check' : 'build'} failed: ${line.replace(/^[│\s]+/, '')}`};
}

async function fixtures(): Promise<number> {
  const root = path.resolve(thisSite, '..');
  const work = path.join(thisSite, '.site-check');
  fs.rmSync(work, {recursive: true, force: true});
  fs.mkdirSync(work);
  const results = await Promise.all(FIXTURES.map((fixture) => runFixture(root, work, fixture)));
  for (const {ok, line} of results) console.log(`site-check: fixture ${ok ? 'ok' : 'FAILED'}: ${line}`);
  return results.every(({ok}) => ok) ? 0 : 1;
}

async function main(args: string[]): Promise<number> {
  if (args.length === 1 && args[0] === '--fixtures') return fixtures();
  let site = thisSite;
  if (args.length === 2 && args[0] === '--site') site = path.resolve(args[1]);
  else if (args.length !== 0) {
    console.error('usage: node scripts/site-check.mts [--site <site directory> | --fixtures]');
    return 2;
  }
  const failures = check(site);
  for (const line of failures) console.error(line);
  if (failures.length === 0) {
    console.log('site-check: the landing page opens with the first paragraph of README.md, and the built site holds no machine path');
  }
  return failures.length === 0 ? 0 : 1;
}

process.exitCode = await main(process.argv.slice(2));
