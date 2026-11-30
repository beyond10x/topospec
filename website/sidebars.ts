import type {SidebarsConfig} from '@docusaurus/plugin-content-docs';

const sidebars: SidebarsConfig = {
  docsSidebar: [
    'website/getting-started',
    {
      type: 'category', label: 'Declaring a topology', collapsed: false,
      items: ['docs/format', 'docs/graph', 'docs/policy', 'docs/change'],
    },
    {
      type: 'category', label: 'Evidence and conformance', collapsed: false,
      items: ['docs/observations', 'docs/cargo-evidence', 'docs/conformance', 'docs/kpis'],
    },
    {
      type: 'category', label: 'MetaSpec', collapsed: false,
      items: ['docs/projection', 'docs/metaspec-pack'],
    },
    {type: 'doc', id: 'docs/design/topospec-v0.1', label: 'Design v0.1'},
  ],
};

export default sidebars;
