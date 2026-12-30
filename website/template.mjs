import { alternates } from './content.mjs';
export const repo = 'https://github.com/hwangzhun/FontCrate';
export const escape = value => String(value).replace(/[&<>"']/g, char => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;' }[char]));
const lines = value => escape(value).replace(/\n/g, '<br>');
const link = (href, text, event, position, lang, className = '') => `<a href="${escape(href)}" class="${className}" data-umami-event="${event}" data-umami-event-language="${lang}" data-umami-event-position="${position}">${escape(text)}</a>`;
export function render(c, { siteUrl, scriptUrl, websiteId, domains, ga4, gtm }) {
  const absolute = path => `${siteUrl}${path}`;
  const download = (position, secondary = false) => link(`${repo}/releases`, c.download, 'download', position, c.lang, `button ${secondary ? 'button-light' : 'button-primary'}`);
  const github = position => link(repo, c.github, 'github', position, c.lang, 'text-link');
  const guide = position => link(c.lang === 'en' ? repo + '#readme' : repo + '/blob/main/docs/USAGE.zh-CN.md', c.guide, 'guide', position, c.lang, 'text-link');
  const cover = c.lang === 'en' ? '/assets/social-cover-en.png' : '/assets/social-cover.png';
  const seo = siteUrl ? `
    <link rel="canonical" href="${escape(absolute(c.path))}">
    ${alternates(c).map(([lang, path]) => `<link rel="alternate" hreflang="${lang}" href="${escape(absolute(path))}">`).join('\n    ')}
    <link rel="sitemap" type="application/xml" href="${escape(absolute('/sitemap.xml'))}">
    <meta property="og:url" content="${escape(absolute(c.path))}">
    <meta property="og:image" content="${escape(absolute(cover))}">
    <meta property="og:image:width" content="1200">
    <meta property="og:image:height" content="630">
    <meta name="twitter:image" content="${escape(absolute(cover))}">` : '';
  const schema = c.sections ? {
    '@context': 'https://schema.org', '@type': 'Article', headline: c.heading,
    description: c.description, inLanguage: c.lang, author: { '@type': 'Person', name: 'Hwangzhun' },
    ...(siteUrl ? { url: absolute(c.path), image: absolute('/assets/library.png') } : {})
  } : {
    '@context': 'https://schema.org', '@type': 'SoftwareApplication', name: 'FontCrate',
    description: c.description, operatingSystem: 'Windows 10 1809+ / Windows 11 x64', applicationCategory: 'DesignApplication',
    softwareVersion: '2.0.0', isAccessibleForFree: true, offers: { '@type': 'Offer', price: '0', priceCurrency: 'USD' },
    inLanguage: 'zh-CN', license: `${repo}/blob/main/LICENSE`, author: { '@type': 'Person', name: 'Hwangzhun' },
    downloadUrl: `${repo}/releases`, ...(siteUrl ? { url: absolute(c.path), screenshot: absolute('/assets/library.png'), image: absolute(cover) } : {})
  };
  const services = [websiteId && 'Umami', gtm ? 'Google Tag Manager' : ga4 && 'Google Analytics 4'].filter(Boolean);
  const analytics = siteUrl && services.length ? `<script defer src="/assets/analytics.js" data-origin="${escape(siteUrl)}" data-ga4="${ga4}" data-gtm="${gtm}"${websiteId ? ` data-website="${websiteId}" data-script="${escape(scriptUrl)}" data-domains="${escape(domains)}"` : ''}></script>` : '';
  return `<!doctype html>
<html lang="${c.lang}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${escape(c.title)}</title>
  <meta name="description" content="${escape(c.description)}">
  <meta name="robots" content="index,follow,max-image-preview:large">
  <meta name="theme-color" content="#f6f5f0">
  <meta property="og:type" content="${c.sections ? 'article' : 'website'}">
  <meta property="og:site_name" content="FontCrate">
  <meta property="og:locale" content="${c.locale}">
  <meta property="og:locale:alternate" content="${c.lang === 'en' ? 'zh_CN' : 'en_US'}">
  <meta property="og:title" content="${escape(c.title)}">
  <meta property="og:description" content="${escape(c.description)}">
  <meta property="og:image:alt" content="${escape(c.title)}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="${escape(c.title)}">
  <meta name="twitter:description" content="${escape(c.description)}">${seo}
  <link rel="icon" type="image/png" href="/assets/favicon.png">
  <link rel="apple-touch-icon" href="/assets/apple-touch-icon.png">
  <link rel="stylesheet" href="/assets/style.css">
  <script type="application/ld+json">${JSON.stringify(schema).replace(/</g, '\\u003c')}</script>
  ${c.sections ? '' : '<script type="module" src="/assets/gallery.js"></script>'}
  <script type="application/ld+json">${JSON.stringify({
    '@context': 'https://schema.org', '@type': 'FAQPage', inLanguage: c.lang,
    mainEntity: c.faqs.map(([name, text]) => ({ '@type': 'Question', name, acceptedAnswer: { '@type': 'Answer', text } }))
  }).replace(/</g, '\\u003c')}</script>
  ${analytics}
</head>
<body>
  <a class="skip-link" href="#main">${c.skip}</a>
  <header class="site-header wrap">
    <a class="brand" href="${c.home}" aria-label="FontCrate"><img src="/assets/logo.webp" alt="" width="42" height="42"><span>FontCrate<span class="brand-dot">.</span></span></a>
    <nav aria-label="${c.lang === 'en' ? 'Main navigation' : '主导航'}">
      <a href="${c.home}#features">${c.nav[0]}</a><a href="${c.home}#workflow">${c.nav[1]}</a><a href="#faq">${c.nav[2]}</a>
    </nav>
    ${link(c.alternate, c.language, 'language-switch', 'header', c.lang, 'language-link')}
  </header>
  <main id="main">
    ${c.sections ? `<article class="wrap selection-guide">
      <p class="section-label"><a href="${c.home}">FontCrate</a> / ${c.homeLabel}</p>
      <h1>${escape(c.heading)}</h1>
      <p class="lead">${escape(c.lead)}</p>
      ${c.sections.map(([heading, body], i) => `<section>
        <h2>${escape(heading)}</h2><p>${escape(body)}</p>
        ${i === 0 ? `<a href="/assets/library.png"><img src="/assets/library.png" width="1370" height="860" alt="${escape(c.shots[0][1])}"></a>` : ''}
      </section>`).join('')}
      <a class="text-link" href="${c.home}#features">${c.homeLabel} →</a>
    </article>` : `
    <section class="hero wrap" aria-labelledby="hero-title">
      <div class="hero-copy">
        <p class="eyebrow"><span class="tiny-square"></span>${c.eyebrow}</p>
        <h1 id="hero-title">${escape(c.hero[0])}<br><span>${escape(c.hero[1])}</span></h1>
        <p class="hero-intro">${escape(c.intro)}</p>
        <div class="actions">${download('hero')}${github('hero')}</div>
        <p class="platform"><span class="windows-icon" aria-hidden="true">⊞</span>${c.platform}<span class="separator">/</span>${c.license}</p>
      </div>
      <figure class="gallery" aria-label="${c.gallery}">
        <div class="stage">
          ${['library', 'menu', 'dark'].map((id, i) => `<a class="shot" href="/assets/${id}.png" ${i ? 'hidden' : ''} aria-label="${c.zoom} · ${c.shots[i][0]}">
            <img src="/assets/${id}.png" width="1370" height="860" ${i ? 'loading="lazy"' : 'fetchpriority="high"'} alt="${escape(c.shots[i][1])}">
          </a>`).join('')}
        </div>
        <figcaption>
          <div class="views" hidden>${c.shots.map(([label], i) => `<button type="button" aria-pressed="${i === 0}">${label}</button>`).join('')}</div>
          <a class="enlarge" href="/assets/library.png">${c.zoom} <span aria-hidden="true">⤢</span></a>
        </figcaption>
        <dialog aria-label="${c.gallery}"><form method="dialog"><button autofocus aria-label="${c.close}">×</button></form><img alt=""></dialog>
      </figure>
    </section>
    <div class="format-strip wrap"><span>${c.formats}</span><div><span>TTF</span><span>OTF</span><span>TTC</span><span>OTC</span></div><span class="format-note">LOCAL FILES. YOUR COLLECTION.</span></div>
    <section class="section problem wrap" aria-labelledby="problem-title">
      <div><p class="section-label">${c.problemLabel}</p><h2 id="problem-title">${lines(c.problemTitle)}</h2><p class="body-copy">${c.problemText}</p><a class="text-link comparison-link" href="${c.related}">${c.comparisonLink} →</a></div>
      <div class="project-illustration"><div class="type-stack" aria-hidden="true"><span>Aa</span><span>字</span><span>Ag</span></div><p>${lines(c.problemAside)}</p><span class="diagram-mark" aria-hidden="true">COLLECT → CURATE → CREATE</span></div>
    </section>
    <section class="features section" id="features" aria-labelledby="features-title"><div class="wrap">
      <p class="section-label">${c.featureLabel}</p><div class="section-heading"><h2 id="features-title">${lines(c.featureTitle)}</h2><span class="decorative-type" aria-hidden="true">Aa Bb Cc</span></div>
      <div class="feature-grid">${c.features.map(([n, title, body]) => `<article><span class="feature-number">${n}</span><h3>${title}</h3><p>${body}</p></article>`).join('')}</div>
    </div></section>
    <section class="section workflow wrap" id="workflow" aria-labelledby="workflow-title">
      <p class="section-label">${c.workflowLabel}</p><h2 id="workflow-title">${lines(c.workflowTitle)}</h2>
      <ol class="steps">${c.steps.map(([title, body], i) => `<li><span class="step-number">0${i + 1}</span><h3>${title}</h3><p>${body}</p></li>`).join('')}</ol>
      <div class="workflow-bottom"><p>${c.workflowNote}</p>${guide('workflow')}</div>
    </section>
    `}
    <section class="section faq wrap" id="faq" aria-labelledby="faq-title"><div><p class="section-label">${c.faqLabel}</p><h2 id="faq-title">${c.faqTitle}</h2><p class="faq-mark" aria-hidden="true">?</p></div><div class="faq-list">${c.faqs.map(([q, a]) => `<details><summary>${q}<span aria-hidden="true">+</span></summary><p>${a}</p></details>`).join('')}</div></section>
    <section class="cta" aria-labelledby="cta-title"><div class="wrap cta-inner"><div><p class="section-label">${c.openLabel}</p><h2 id="cta-title">${lines(c.ctaTitle)}</h2><p>${c.ctaText}</p><div class="actions">${download('footer', true)}${github('footer')}</div></div><span class="cta-type" aria-hidden="true">F<span>c</span>.</span></div></section>
  </main>
  <footer class="wrap site-footer"><div><a class="footer-brand" href="${c.home}">FontCrate.</a><p>${c.footer}</p></div><div class="footer-links">${link(repo, c.source, 'github', 'footer-links', c.lang)}${link(`${repo}/releases`, c.releases, 'download', 'footer-links', c.lang)}${guide('footer-links')}${siteUrl ? `<a class="text-link" href="/sitemap.xml">${c.mapLabel}</a>` : ''}</div><div class="footer-bottom"><span>© ${new Date().getUTCFullYear()} Hwangzhun · GPL-3.0-only</span>${analytics ? `<p>${c.privacy} · ${services.join(' / ')}${websiteId ? `<br>${c.recording}` : ''}</p>` : ''}</div></footer>
</body>
</html>`;
}
