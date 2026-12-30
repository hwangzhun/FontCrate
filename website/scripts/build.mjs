import { mkdir, rm, cp, writeFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';
import { resolve } from 'node:path';
import { pages, alternates } from '../content.mjs';
import { render, escape } from '../template.mjs';

const root = fileURLToPath(new URL('../', import.meta.url));
export function configuration(env = process.env) {
  const httpsUrl = (value, name, originOnly = false) => {
    if (!value?.trim()) return '';
    let url;
    try { url = new URL(value.trim()); } catch { throw new Error(`${name} must be a valid HTTPS URL.`); }
    if (url.protocol !== 'https:' || url.username || url.password || (originOnly && (url.pathname !== '/' || url.search || url.hash))) {
      throw new Error(`${name} must be an HTTPS URL${originOnly ? ' with no path, query or fragment' : ' without credentials'}.`);
    }
    return originOnly ? url.origin : url.href;
  };
  const siteUrl = httpsUrl(env.SITE_URL, 'SITE_URL', true);
  const scriptUrl = httpsUrl(env.UMAMI_SCRIPT_URL, 'UMAMI_SCRIPT_URL') || 'https://umami.hwangzhun.com/script.js';
  const websiteId = env.UMAMI_WEBSITE_ID?.trim() || '';
  const domains = env.UMAMI_DOMAINS?.trim() || '';
  if (websiteId && !/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(websiteId)) throw new Error('UMAMI_WEBSITE_ID must be a website UUID.');
  const ga4 = env.GA4_MEASUREMENT_ID?.trim() || '';
  const gtm = env.GTM_CONTAINER_ID?.trim() || '';
  if (ga4 && !/^G-[A-Z0-9]+$/.test(ga4)) throw new Error('Invalid GA4_MEASUREMENT_ID');
  if (gtm && !/^GTM-[A-Z0-9]+$/.test(gtm)) throw new Error('Invalid GTM_CONTAINER_ID');
  return { siteUrl, scriptUrl, websiteId, domains, ga4, gtm };
}
export async function build({ env = process.env, outDir = resolve(root, 'dist'), quiet = false } = {}) {
  const config = configuration(env);
  if (!quiet && !config.siteUrl) console.warn('SITE_URL is unset: canonical URLs, hreflang, absolute social images and sitemap are omitted. Set your final HTTPS origin and rebuild before indexing.');
  if (!quiet && !config.siteUrl && (config.websiteId || config.ga4 || config.gtm)) console.warn('Set SITE_URL to allow analytics on the production origin.');
  await rm(outDir, { recursive: true, force: true });
  await cp(resolve(root, 'assets'), resolve(outDir, 'assets'), { recursive: true });
  for (const page of pages) {
    const directory = resolve(outDir, '.' + page.path);
    await mkdir(directory, { recursive: true });
    await writeFile(resolve(directory, 'index.html'), render(page, config));
  }
  await writeFile(resolve(outDir, 'robots.txt'), `User-agent: *\nAllow: /\n${config.siteUrl ? `\nSitemap: ${config.siteUrl}/sitemap.xml\n` : ''}`);
  if (config.siteUrl) {
    const urls = pages.map(page => {
      const links = alternates(page).map(([lang, path]) =>
        `    <xhtml:link rel="alternate" hreflang="${lang}" href="${escape(config.siteUrl + path)}"/>`);
      const images = (page.sections ? ['library'] : ['library', 'menu', 'dark']).map(name =>
        `    <image:image><image:loc>${escape(config.siteUrl)}/assets/${name}.png</image:loc></image:image>`);
      return ['  <url>', `    <loc>${escape(config.siteUrl + page.path)}</loc>`, ...links, ...images, '  </url>'].join('\n');
    }).join('\n');
    await writeFile(resolve(outDir, 'sitemap.xml'), `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml" xmlns:image="http://www.google.com/schemas/sitemap-image/1.1">\n${urls}\n</urlset>\n`);
  }
  await writeFile(resolve(outDir, '404.html'), '<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1"><meta name="robots" content="noindex"><title>404 — FontCrate</title><link rel="stylesheet" href="/assets/style.css"><main class="wrap section"><p class="section-label">FONTCRATE / 404</p><h1>Page not found.<br>页面不存在。</h1><p class="body-copy"><a href="/">返回首页 →</a> · <a href="/en/">English home →</a></p></main></html>');
  if (!quiet) console.log(`Built static website: dist/ (${pages.length} pages)`);
}
if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  build().catch(error => { console.error(error.message); process.exitCode = 1; });
}
