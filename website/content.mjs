export const content = {
  zh: {
    lang: 'zh-CN', locale: 'zh_CN', path: '/', alternate: '/en/', language: 'English',
    title: 'FontCrate — 免费开源的 Windows 字体管理软件 | 字体预览与临时启用',
    description: 'FontCrate 是一款免费开源的 Windows 字体管理工具。无需安装字体即可预览，并排比较三款字样，按项目批量启用、停用或导出字体。支持 TTF、OTF、TTC 和 OTC。',
    comparison: {
      title: '为什么我给自己做了一个 MainType 平替 | FontCrate 字体管理工具',
      description: '我是设计师，曾用 MainType 管理字体。为了让 Photoshop 和 Illustrator 启动时少加载一些字体，我借助 AI 做了 FontCrate，按项目预览、分组和临时启用字体。',
      heading: '为什么我给自己做了一个 MainType 平替？',
      lead: '我是个设计师。以前我把收集的字体全装进 Windows，每次打开 Photoshop 或 Illustrator，都得等软件把一长串字体过一遍。明明这次做海报只用得上两三款，光是打开软件就要等半天。',
      sections: [
        ['我平时用得上的，其实就这几步', '后来我用 MainType 管理字体。它的功能很全，但对我来说有点重，很多功能平时根本用不上。我只想拿手头的文案试几款字，把选中的几款一起启用，做完再关掉。于是我借助 AI，照着自己的工作习惯做了 FontCrate。'],
        ['先用一张海报试字', '添加一份常用字体目录，输入真实的海报标题。按住 Ctrl 选中三款候选字体，并排查看中文标点、英文字母和数字。这个过程无需把候选字体安装到 Windows。'],
        ['用一个标签管理整套用字', '给标题、正文和价格数字用的字体加上同一个标签。打开标签，点击“全部临时启用”，再到设计软件中核对字体。改稿结束后整组停用。需要交付文件时，可以导出整个标签的 ZIP，分享前请确认字体许可。'],
        ['客户又来改稿怎么办？', '重新打开项目标签，整组启用当时选好的字体，就不用再凭记忆去找了。如果你也在用 MainType，记得保留原来的分组和收藏。FontCrate 扫描的是字体文件，不会自动导入这些记录。']
      ],
      faqTitle: '切换前的常见问题',
      faqs: [
        ['可以直接沿用原来的字体文件夹吗？', '可以直接添加现有本地目录。先选一组文件，核对字体名称、样张和激活状态，再逐步加入其他目录。'],
        ['为什么启用一款字体后又出现了其他字形？', 'TTC 和 OTC 是字体集合。FontCrate 按文件启用或停用，集合内的其他字体也会一起变化。'],
        ['是否适合需要英文界面的用户？', '桌面程序目前使用简体中文。如果英文操作界面是必要条件，建议先查看官网截图再决定。']
      ]
    },
    comparisonLink: '为什么我给自己做了一个 MainType 平替？',
    homeLabel: 'Windows 字体管理工具',
    mapLabel: '网站地图',
    skip: '跳到主要内容', nav: ['功能', '使用流程', '常见问题'], download: '下载 Windows 版', github: '查看 GitHub', guide: '阅读使用说明',
    eyebrow: 'FontCrate 2.0.0  /  Windows 字体管理工具', hero: ['把字体整理好，', '需要时再启用。'],
    intro: '用海报标题试字，把候选字体放在一起比较。选好后，为项目加个标签，下次开工就能一键启用整组字体。',
    platform: 'Windows 10 1809+ / 11 x64', license: '免费开源 · GPL v3',
    gallery: '程序截图', zoom: '放大查看', close: '关闭预览',
    shots: [['字体库', 'FontCrate 的品牌设计标签、字体网格和右侧样张预览'], ['批量操作', '多选字体后通过右键菜单导出或管理标签'], ['深色模式', '深色主题下的字体列表和字符预览']],
    formats: '支持的字体格式',
    problemLabel: '01 / 项目字体', problemTitle: '一个项目，一个标签。\n改稿时，接着用。',
    problemText: '我是个设计师。以前把字体全装进系统，打开 Photoshop 和 Illustrator 时总要等很久。后来我用 MainType 管理字体，但很多功能我用不上。于是我借助 AI 做了 FontCrate，挑好字体，按项目启用，交稿后再整组停用。',
    problemAside: '标题 · 正文 · 数字',
    featureLabel: '02 / 主要功能', featureTitle: '字体管理软件能帮你做什么？',
    features: [
      ['01', '跨文件夹搜索', '添加本地目录，按来源、标签或收藏筛选。扫描只建立索引，字体无需先安装。'],
      ['02', '并排比较三款字体', '输入实际文案，调整字号。按住 Ctrl 多选，最多同时比较三款字体的字形和间距。'],
      ['03', '临时启用或长期安装', '临时启用本次需要的字体，完全退出时自动停用。常用字体可以安装到当前 Windows 用户。'],
      ['04', '导出项目字体', '右键导出选中的字体，或将标签下的全部字体打包为 ZIP。分享前请确认字体授权允许转交。']
    ],
    workflowLabel: '03 / 快速上手', workflowTitle: '建立你的第一个项目字体库',
    steps: [['添加目录', '选择存放字体的文件夹，等待扫描完成。'], ['预览文案', '按 Ctrl + K 搜索，输入样张文字，双击字体放大查看。'], ['按项目分组', '多选后右键添加标签，打开该标签，点击“全部临时启用”。'], ['结束工作', '点击“全部停用”，或从托盘完全退出。标签和收藏都会保留。']],
    workflowNote: '部分设计软件会缓存字体列表，启用后可能需要重新打开软件。',
    faqLabel: '04 / 常见问题', faqTitle: '下载之前',
    faqs: [
      ['支持哪些系统？', '适用于 Windows 10 1809（内部版本 17763）及以上和 Windows 11 x64。请在 GitHub Releases 下载 Windows x64 安装包。默认安装到当前用户，无需管理员权限。'],
      ['临时启用和安装有什么区别？', '隐藏到托盘时，临时字体仍可使用。完全退出时会停用临时字体，已安装的字体则继续可用。TTC 和 OTC 字体集合按整个文件启用或停用。'],
      ['批量启用会受搜索条件影响吗？', '不会。“全部临时启用”和“全部停用”针对当前标签里的所有适用字体。如果只想处理一部分，请先多选，再使用底部操作栏。'],
      ['移除目录或标签会删除字体吗？', '不会。原始字体文件留在磁盘上。字体卸载功能仅处理由 FontCrate 安装的字体。'],
      ['界面有哪些语言？', '官网提供中文和英文。当前桌面版使用简体中文界面。']
    ],
    openLabel: 'Hwangzhun · GPL-3.0-only', ctaTitle: '为下一个项目\n选好字体。', ctaText: '在 GitHub Releases 查看版本说明和 Windows x64 安装包。',
    footer: '把字体整理好，需要时再启用。', source: '源代码', releases: '发布说明',
    recording: 'Umami 可记录本站的浏览会话并生成点击热力图。',
    privacy: '本站使用以下服务统计网页访问和按钮点击',
  },
  en: {
    lang: 'en', locale: 'en_US', path: '/en/', alternate: '/', language: '简体中文',
    title: 'FontCrate — Free, Open-Source Font Manager for Windows',
    description: 'Preview local fonts without installing them. Compare three typefaces, organize project fonts with tags and activate them on demand with FontCrate for Windows.',
    comparison: {
      title: 'Why I Built My Own MainType Alternative | FontCrate',
      description: 'A designer’s story of moving from MainType to a simpler Windows font manager built with AI to preview fonts and activate only what each project needs.',
      heading: 'Why I built my own MainType alternative',
      lead: 'I’m a designer. I used to install every font I collected in Windows. Each time I opened Photoshop or Illustrator, I had to wait for it to work through that long list of fonts, even when I only needed two or three for a poster.',
      sections: [
        ['What I actually needed from MainType', 'I used MainType to manage my collection, but it felt too heavy for my workflow. Most days I just wanted to try a headline in a few fonts and activate the ones I picked. So I used AI to help me build a smaller tool around those steps. That’s how FontCrate started.'],
        ['Try one poster headline', 'Add a folder of familiar fonts and type your actual poster headline. Hold Ctrl to pick three candidates and compare the spacing, punctuation and numerals side by side. You can preview all three before installing any of them.'],
        ['Keep the project together with a tag', 'Tag the fonts for your headline, body copy and prices. Activate the tag and check the result in your design app. Deactivate the set after revisions. You can also export the tag as a ZIP if the font licenses allow sharing.'],
        ['When a client asks for changes', 'I open the project tag and reactivate the same fonts together. If you’re trying this with an existing MainType library, keep your groups and favorites. FontCrate indexes the files in your folders, but it won’t import those lists.']
      ],
      faqTitle: 'Before you switch',
      faqs: [
        ['Can I keep my existing font folders?', 'Yes. Add a local folder directly. Start with a small set and check the names, previews and activation states before adding more folders.'],
        ['Why did several faces activate at once?', 'TTC and OTC files contain collections. Activating or deactivating one of these files affects the other faces it contains.'],
        ['Does the desktop app have an English interface?', 'The desktop app currently uses Simplified Chinese. Check the screenshots on the home page if you need English controls.']
      ]
    },
    comparisonLink: 'Why I built my own MainType alternative',
    homeLabel: 'Windows font manager',
    mapLabel: 'Sitemap',
    skip: 'Skip to content', nav: ['Features', 'How it works', 'FAQ'], download: 'Download for Windows', github: 'View on GitHub', guide: 'Read the guide',
    eyebrow: 'FontCrate 2.0.0  /  Windows font manager', hero: ['Curate your fonts.', 'Activate by project.'],
    intro: 'Try a headline in three typefaces side by side. Tag your picks and activate the entire set in one click when the next revision comes in.',
    platform: 'Windows 10 1809+ / 11 x64', license: 'Free & open source · GPL v3',
    gallery: 'App screenshots', zoom: 'Enlarge', close: 'Close preview',
    shots: [['Library', 'FontCrate grid of fonts for a branding project with a type preview on the right'], ['Bulk actions', 'Context menu for exporting or tagging multiple selected fonts'], ['Dark mode', 'Font list and character preview in the dark theme']],
    formats: 'Supported formats',
    problemLabel: '01 / Project fonts', problemTitle: 'One tag per project.\nReady for revisions.',
    problemText: 'I’m a designer. Installing my whole font collection slowed Photoshop and Illustrator to a crawl on startup. I started using MainType, but many of its features went unused. With help from AI, I built FontCrate to pick fonts, activate them for a project and turn them off together after delivery.',
    problemAside: 'Headings · Body copy · Figures',
    featureLabel: '02 / Features', featureTitle: 'From first proof to handoff',
    features: [
      ['01', 'Search across folders', 'Index local folders and filter by source, tag or favorite. Browse the whole collection before installing a single font.'],
      ['02', 'Compare three fonts', 'Type your own copy and change the size. Hold Ctrl to select up to three fonts for a side-by-side comparison of letterforms and spacing.'],
      ['03', 'Choose how long to keep them', 'Activate fonts for the current session or install everyday choices for your Windows account. Quitting deactivates temporary fonts.'],
      ['04', 'Export a project ZIP', 'Right-click to export selected files or bundle a whole tag into a ZIP. Check that the font licenses allow sharing before handing it off.']
    ],
    workflowLabel: '03 / Quick start', workflowTitle: 'Build your first project library',
    steps: [['Add a folder', 'Choose a folder of font files and let the scan finish.'], ['Try your copy', 'Press Ctrl + K to search. Type a sample and double-click a font to enlarge it.'], ['Tag your picks', 'Right-click the selection to add a tag. Open the tag and activate the whole set.'], ['Wrap up', 'Deactivate the set or quit from the tray. Your tags and favorites stay in place.']],
    workflowNote: 'Some design apps cache their font lists. Reopen the app if a font does not appear.',
    faqLabel: '04 / FAQ', faqTitle: 'Before you download',
    faqs: [
      ['Which systems are supported?', 'FontCrate targets Windows 10 version 1809 (build 17763) or later and Windows 11 x64. Get the x64 installer from GitHub Releases. It installs for the current user without administrator privileges.'],
      ['How does activation differ from installation?', 'Temporary fonts stay active while the app is in the tray. Quitting deactivates them. Installed fonts remain available. TTC and OTC collections are activated or deactivated as a whole file.'],
      ['Does search limit bulk activation?', 'No. Activating or deactivating a tag affects every eligible font under it. To change just a few fonts, select them and use the bottom toolbar.'],
      ['Does removing a folder or tag delete my fonts?', 'Your original files stay on disk. The font uninstall action only handles fonts installed by FontCrate.'],
      ['Which languages are available?', 'The website is available in English and Chinese. The desktop app currently uses Simplified Chinese.']
    ],
    openLabel: 'Hwangzhun · GPL-3.0-only', ctaTitle: 'Pick the type for\nyour next project.', ctaText: 'Find release notes and the Windows x64 installer on GitHub Releases.',
    footer: 'Curate your fonts. Activate by project.', source: 'Source code', releases: 'Release notes',
    recording: 'Umami may record browsing sessions on this site and generate click heatmaps.',
    privacy: 'This site measures page visits and button clicks using',
  }
};

// Each translated page has a reciprocal alternate and a localized home.
export const pages = Object.values(content).flatMap(home => {
  const guide = home.comparison;
  const slug = 'maintype-alternative/';
  return [
    { ...home, home: home.path, related: home.path + slug },
    { ...home, ...guide, home: home.path, path: home.path + slug, alternate: home.alternate + slug }
  ];
});

export function alternates(page) {
  const [zh, en] = page.lang === 'zh-CN' ? [page.path, page.alternate] : [page.alternate, page.path];
  return [['zh-CN', zh], ['en', en], ['x-default', zh]];
}
