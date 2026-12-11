import { defineConfig } from 'vitepress'

const guide = [
  {
    text: 'Introduction',
    items: [
      { text: 'What is Computy?', link: '/guide/introduction' },
      { text: 'Getting started', link: '/guide/getting-started' },
      { text: 'Installation and updates', link: '/guide/installation' },
    ],
  },
  {
    text: 'Using Computy',
    items: [
      { text: 'Desktop application', link: '/guide/desktop' },
      { text: 'Diagnostics', link: '/guide/diagnostics' },
      { text: 'Preboot memory test', link: '/guide/preboot' },
      { text: 'System tray monitoring', link: '/guide/monitoring' },
      { text: 'Cleanup, applications and fans', link: '/guide/maintenance' },
      { text: 'Languages and themes', link: '/guide/languages' },
    ],
  },
  {
    text: 'Terminal and agents',
    items: [
      { text: 'Command line', link: '/guide/cli' },
      { text: 'AI agents (MCP)', link: '/guide/mcp' },
    ],
  },
]

const reference = [
  {
    text: 'Reference',
    items: [
      { text: 'Command line', link: '/guide/cli' },
      { text: 'Security and agent access', link: '/reference/security' },
    ],
  },
]

const project = [
  {
    text: 'Project',
    items: [
      { text: 'Validation', link: '/project/validation' },
      { text: 'Resource benchmark', link: '/project/benchmark' },
      { text: 'Red → Green → Refactor journal', link: '/project/rgr' },
      { text: 'Brand', link: '/project/brand' },
      { text: 'Changelog', link: '/changelog' },
    ],
  },
  {
    text: 'Contributing',
    items: [{ text: 'Developer guide', link: '/contributing/development' }],
  },
]

export default defineConfig({
  title: 'Computy',
  description: 'Understand your hardware: a native desktop app, CLI and MCP server to inspect, test and track your computer.',
  lang: 'en',
  base: '/computy/',
  cleanUrls: true,
  lastUpdated: true,
  srcExclude: ['README.md'],
  head: [
    ['link', { rel: 'icon', type: 'image/png', href: '/computy/logo.png' }],
    ['meta', { name: 'theme-color', content: '#234D3C' }],
  ],
  themeConfig: {
    logo: { src: '/logo.png', alt: 'Computy' },
    nav: [
      { text: 'Guide', link: '/guide/introduction', activeMatch: '/guide/' },
      { text: 'Reference', link: '/reference/security', activeMatch: '/reference/' },
      { text: 'Project', link: '/project/validation', activeMatch: '/(project|changelog)' },
      { text: 'Contributing', link: '/contributing/development', activeMatch: '/contributing/' },
      { text: 'Download', link: 'https://github.com/ndnci/computy/releases/latest' },
    ],
    sidebar: {
      '/guide/': guide,
      '/reference/': reference,
      '/project/': project,
      '/changelog': project,
      '/contributing/': project,
    },
    socialLinks: [{ icon: 'github', link: 'https://github.com/ndnci/computy' }],
    search: { provider: 'local' },
    editLink: {
      pattern: 'https://github.com/ndnci/computy/edit/main/docs/:path',
      text: 'Edit this page on GitHub',
    },
    footer: {
      message: 'Released under the GNU GPLv3. Created by <a href="https://www.ndnci.com">NDNCI</a>.',
      copyright: 'Computy contributors',
    },
    outline: { level: [2, 3] },
  },
})
