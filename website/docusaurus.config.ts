import type {Config} from '@docusaurus/types';
import type * as Preset from '@docusaurus/preset-classic';
import {withProductSite} from '@beyond10x/docs-system/product-site';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
import remarkIncludeFile from './src/remark-include-file';
import remarkRepositoryLinks from './src/remark-repository-links';
import {tracked} from './src/tracked';

const siteDir = path.dirname(fileURLToPath(import.meta.url));
const root = path.resolve(siteDir, '..');
const repository = 'https://github.com/beyond10x/topospec';
const branch = 'main';

// The pages, read in place and relative to the repository root: every Markdown file of docs/ that
// git tracks (src/tracked.ts), the design document and the getting-started page of the site. The
// other files under docs/ (the records, the reviews of docs/design/) are linked on GitHub
// (src/remark-repository-links.ts).
const pages = [
  'website/getting-started.md',
  ...[...tracked(root).files].filter((file) => /^docs\/[^/]+\.md$/.test(file)).sort(),
  'docs/design/topospec-v0.1.md',
];

// The route of a page below /docs: its path without docs/ or website/ and without .md.
const slug = (page: string): string => '/' + page.replace(/^(docs|website)\//, '').replace(/\.md$/, '');

const config: Config = {
  title: 'TopoSpec',
  tagline: 'System compositions you can check.',
  future: {v4: true},
  url: 'https://beyond10x.github.io',
  baseUrl: '/topospec/',
  organizationName: 'beyond10x',
  projectName: 'topospec',
  deploymentBranch: 'gh-pages',
  trailingSlash: false,
  onBrokenLinks: 'throw',
  onBrokenAnchors: 'throw',
  markdown: {
    format: 'detect',
    hooks: {onBrokenMarkdownLinks: 'throw'},
    parseFrontMatter: async (params) => {
      const result = await params.defaultParseFrontMatter(params);
      const source = path.relative(root, params.filePath).split(path.sep).join('/');
      if (!pages.includes(source)) return result;
      return {...result, frontMatter: {slug: slug(source), ...result.frontMatter}};
    },
  },
  i18n: {defaultLocale: 'en', locales: ['en']},
  presets: [
    ['classic', {
      docs: {
        path: '..',
        include: pages,
        numberPrefixParser: false,
        sidebarPath: './sidebars.ts',
        routeBasePath: 'docs',
        editUrl: ({docPath}) => `${repository}/blob/${branch}/${docPath}`,
        beforeDefaultRemarkPlugins: [
          remarkIncludeFile,
          [remarkRepositoryLinks, {repository, branch, pages}],
        ],
      },
      blog: false,
    } satisfies Preset.Options],
  ],
  themeConfig: {
    navbar: {
      title: 'TopoSpec',
      items: [
        {to: '/docs/getting-started', label: 'Getting started', position: 'left'},
        {to: '/docs/format', label: 'Format', position: 'left'},
        {to: '/docs/conformance', label: 'Conformance', position: 'left'},
        {to: '/docs/design/topospec-v0.1', label: 'Design', position: 'left'},
        {href: repository, label: 'GitHub', position: 'right'},
      ],
    },
    footer: {
      links: [
        {title: 'Documentation', items: [
          {label: 'Getting started', to: '/docs/getting-started'},
          {label: 'Declaration format', to: '/docs/format'},
          {label: 'Policies', to: '/docs/policy'},
          {label: 'Conformance', to: '/docs/conformance'},
        ]},
        {title: 'Reference', items: [
          {label: 'Design', to: '/docs/design/topospec-v0.1'},
          {label: 'Projection for MetaSpec', to: '/docs/projection'},
          {label: 'KPIs', to: '/docs/kpis'},
        ]},
        {title: 'Project', items: [
          {label: 'Source', href: repository},
        ]},
      ],
      copyright: 'TopoSpec · a beyond10x project · Apache-2.0',
    },
  } satisfies Preset.ThemeConfig,
};

const site = withProductSite(config, {mark: 'T'});
export default {
  ...site,
  staticDirectories: site.staticDirectories?.map((directory) =>
    directory && path.isAbsolute(directory) ? path.relative(siteDir, directory) : directory),
} satisfies Config;
