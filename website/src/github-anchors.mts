// The anchors GitHub gives a Markdown file it renders: one per heading, by GitHub's heading-slug
// rule, and the `id` or `name` of an HTML element in the file. A link from a page to a repository
// Markdown file that is not a page is rewritten to the file on GitHub
// (src/remark-repository-links.ts); its anchor is checked against this set.
//
// The heading-slug rule (the one of `github-slugger`): the heading's text, lower-cased; every
// character that is not a letter, a mark, a digit, a connector (`_`), a space or `-` dropped; each
// space made `-`. A slug already given gets `-1`, `-2` and so on, in the order of the file.
//
// The heading's text is its inline Markdown as GitHub renders it: link and image syntax reduced to
// the text, HTML tags, backslash escapes and emphasis markers dropped. Headings are ATX (`# `) and
// setext (a line underlined by `===` or `---`); fenced code blocks and front matter hold none.

/** The slug of the heading text `text`, before duplicates are numbered. */
export function headingSlug(text: string): string {
  return text.toLowerCase().replace(/[^\p{L}\p{M}\p{N}\p{Pc} -]/gu, '').replace(/ /g, '-');
}

/** The text GitHub renders from the inline Markdown `inline` of a heading. */
export function headingText(inline: string): string {
  return inline
    .replace(/!\[([^\]]*)\]\([^)]*\)/g, '$1')
    .replace(/\[([^\]]*)\](?:\([^)]*\)|\[[^\]]*\])/g, '$1')
    .replace(/<[^>]*>/g, '')
    .replace(/\\([!-/:-@[-`{-~])/g, '$1')
    .replace(/(^|[^\p{L}\p{N}_])(_{1,3})(?=\S)(.+?)(?<=\S)\2(?![\p{L}\p{N}_])/gu, '$1$3')
    .trim();
}

const FENCE = /^ {0,3}(`{3,}|~{3,})/;
const ATX = /^ {0,3}#{1,6}(?:[ \t]+(.*?))?(?:[ \t]+#+)?[ \t]*$/;
const SETEXT = /^ {0,3}(?:=+|-+)[ \t]*$/;
const NOT_PARAGRAPH = /^\s*$|^ {0,3}(?:[-*+>|]|\d+[.)]|#{1,6}(?:\s|$))|^(?: {4}|\t)/;
const HTML_ID = /<[a-zA-Z][^>]*?\s(?:id|name)\s*=\s*["']([^"']+)["']/g;

/** Every anchor of the Markdown file `markdown` that GitHub renders. */
export function githubAnchors(markdown: string): Set<string> {
  const lines = markdown.split(/\r?\n/);
  const anchors = new Set<string>();
  const occurrences = new Map<string, number>();
  const add = (text: string): void => {
    const original = headingSlug(headingText(text));
    let slug = original;
    while (occurrences.has(slug)) {
      const count = occurrences.get(original)! + 1;
      occurrences.set(original, count);
      slug = `${original}-${count}`;
    }
    occurrences.set(slug, 0);
    anchors.add(slug);
  };
  let at = 0;
  if (lines[0] === '---') {
    const end = lines.indexOf('---', 1);
    if (end > 0) at = end + 1;
  }
  let fence: string | undefined;
  for (; at < lines.length; at += 1) {
    const line = lines[at];
    const opening = FENCE.exec(line);
    if (fence !== undefined) {
      if (opening && opening[1][0] === fence[0] && opening[1].length >= fence.length && line.trim() === opening[1]) fence = undefined;
      continue;
    }
    if (opening) {
      fence = opening[1];
      continue;
    }
    for (const match of line.matchAll(HTML_ID)) anchors.add(match[1]);
    const atx = ATX.exec(line);
    if (atx) {
      add(atx[1] ?? '');
      continue;
    }
    const next = lines[at + 1];
    if (next !== undefined && SETEXT.test(next) && !NOT_PARAGRAPH.test(line)) {
      add(line);
      at += 1;
    }
  }
  return anchors;
}
