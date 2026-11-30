// The unit tests of the site check and of the anchors the link plugin checks: `npm test`
// (node --test). They read no file and build nothing.

import assert from 'node:assert/strict';
import {test} from 'node:test';
import {githubAnchors, headingSlug} from '../src/github-anchors.mts';
import {findMachinePath, machinePaths} from './site-check.mts';

// A repository path under no home directory, so that only the needle of the root can match it.
const ROOT = '/srv/ci/topospec';
const WINDOWS_ROOT = 'D:\\a\\topospec\\topospec';

test('each machine path is found in each of its forms', () => {
  const needles = machinePaths(ROOT).map(({needle}) => needle);
  for (const needle of [
    ROOT, '\\/srv\\/ci\\/topospec',
    '/home/', '\\/home\\/', '/Users/', '\\/Users\\/', '/root/', '\\/root\\/',
    'C:\\Users\\', 'C:\\\\Users\\\\', 'C:/Users/', 'C:\\/Users\\/',
  ]) {
    assert.ok(needles.includes(needle), `no needle ${JSON.stringify(needle)}`);
    assert.notEqual(findMachinePath(`<a href="${needle}x">`, ROOT), undefined, `not found: ${JSON.stringify(needle)}`);
  }
});

test('the Windows home directory is found as itself, raw and with its backslashes doubled', () => {
  for (const needle of ['C:\\Users\\', 'C:\\\\Users\\\\']) {
    assert.equal(findMachinePath(`"${needle}builder"`, ROOT)?.needle, needle);
  }
});

test('the path of the repository is found, and named as the root', () => {
  const found = findMachinePath(`{"source":"${ROOT}/docs/format.md"}`, ROOT);
  assert.deepEqual(found, {needle: ROOT, path: ROOT});
});

test('a Windows path in a JavaScript or JSON string, its backslashes doubled, is found', () => {
  const escaped = JSON.stringify('C:\\Users\\');
  assert.equal(escaped, '"C:\\\\Users\\\\"');
  assert.deepEqual(findMachinePath(escaped, ROOT), {needle: 'C:\\\\Users\\\\', path: 'C:\\Users\\'});
  const root = JSON.stringify(`${WINDOWS_ROOT}\\docs\\format.md`);
  assert.deepEqual(findMachinePath(root, WINDOWS_ROOT), {needle: 'D:\\\\a\\\\topospec\\\\topospec', path: WINDOWS_ROOT});
});

test('a text without a machine path passes', () => {
  assert.equal(findMachinePath('<a href="/topospec/docs/format">Format</a> https://github.com/beyond10x/topospec', ROOT), undefined);
});

test('heading slugs follow GitHub: lower case, punctuation dropped, spaces made hyphens', () => {
  assert.equal(headingSlug('Declared lifecycle'), 'declared-lifecycle');
  assert.equal(headingSlug('§ 22 Decisions (R1–R12)'), '-22-decisions-r1r12');
  assert.equal(headingSlug('snake_case and kebab-case'), 'snake_case-and-kebab-case');
  assert.equal(headingSlug('Über Größe'), 'über-größe');
});

test('the anchors of a Markdown file: headings, duplicates numbered, code and front matter skipped', () => {
  const anchors = githubAnchors([
    '---', 'title: Not a heading', '---',
    '# The `topospec` command',
    'Setext heading', '==============',
    '## A [linked](https://example.org) *heading* ##',
    '## Repeated', '## Repeated', '## Repeated-1',
    '```yaml', '# not a heading', '```',
    'A paragraph with <a id="explicit-anchor"></a>.',
    '- a list item', '---',
  ].join('\n'));
  assert.deepEqual([...anchors].sort(), [
    'a-linked-heading', 'explicit-anchor', 'repeated', 'repeated-1', 'repeated-1-1',
    'setext-heading', 'the-topospec-command',
  ]);
});
