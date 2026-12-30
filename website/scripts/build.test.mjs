import test from 'node:test';
import assert from 'node:assert/strict';
import { mkdtemp, readFile, access, rm } from 'node:fs/promises';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { build, configuration } from './build.mjs';
const configured = {
  SITE_URL: 'https://fontcrate.example/',
  UMAMI_SCRIPT_URL: 'https://analytics.example/script.js',
  UMAMI_WEBSITE_ID: '94db1cb1-74f4-4a40-ad6c-962362670409',
  UMAMI_DOMAINS: 'fontcrate.example'
};
async function fixture(env, run) {
  const outDir = await mkdtemp(join(tmpdir(), 'fontcrate-site-'));
  try { await build({ env, outDir, quiet: true }); await run(outDir); }
  finally { await rm(outDir, { recursive: true, force: true }); }
}
test('unconfigured build is bilingual, readable without JS, and does not invent an origin', async () => {
  await fixture({}, async dir => {
    for (const [path, lang, alternate] of [['index.html', 'zh-CN', '/en/'], ['en/index.html', 'en', '/']]) {
      const html = await readFile(join(dir, path), 'utf8');
      assert.ok(html.includes(`<html lang="${lang}">`));
      assert.match(html, /<h1[^>]*>.+<br>/);
      assert.match(html, /github\.com\/hwangzhun\/FontCrate\/releases/);
      assert.match(html, new RegExp(`href="${alternate}" class="language-link"`));
      assert.doesNotMatch(html, /rel="canonical"|hreflang=|<script defer|property="og:url"|property="og:image"/);
      assert.match(html, /<details><summary>/);
      const schema = JSON.parse(html.match(/<script type="application\/ld\+json">(.*?)<\/script>/s)[1]);
      assert.equal(schema.operatingSystem, 'Windows 10 1809+ / Windows 11 x64');
      assert.equal(schema.url, undefined);
      assert.equal(schema.inLanguage, 'zh-CN');
      assert.equal(schema.softwareVersion, '2.0.0');
      const faq = JSON.parse([...html.matchAll(/<script type="application\/ld\+json">(.*?)<\/script>/gs)][1][1]);
      assert.equal(faq.inLanguage, lang);
      assert.equal(faq.mainEntity.length, 5);
      assert.equal((html.match(/class="shot"/g) || []).length, 3);
      for (const match of html.matchAll(/(?:href|src)="(\/[^"#]*)"/g)) {
        const target = match[1].endsWith('/') ? `${match[1]}index.html` : match[1];
        await access(join(dir, target));
      }
      for (const match of html.matchAll(/href="#([^"]+)"/g)) assert.ok(html.includes(`id="${match[1]}"`));
    }
    await assert.rejects(access(join(dir, 'sitemap.xml')));
    assert.doesNotMatch(await readFile(join(dir, 'robots.txt'), 'utf8'), /Sitemap:/);
  });
});
test('production build has matching SEO URLs, social assets and Umami event attributes', async () => {
  await fixture(configured, async dir => {
    for (const [path, page] of [['index.html', '/'], ['en/index.html', '/en/']]) {
      const html = await readFile(join(dir, path), 'utf8');
      assert.ok(html.includes(`rel="canonical" href="https://fontcrate.example${page}"`));
      assert.match(html, /hreflang="zh-CN" href="https:\/\/fontcrate\.example\/"/);
      assert.match(html, /hreflang="en" href="https:\/\/fontcrate\.example\/en\/"/);
      assert.match(html, /hreflang="x-default"/);
      const cover = page === '/' ? 'social-cover.png' : 'social-cover-en.png';
      assert.ok(html.includes(`og:image" content="https://fontcrate.example/assets/${cover}`));
      await access(join(dir, 'assets', cover));
      assert.match(html, /data-origin="https:\/\/fontcrate.example"/);
      assert.ok(html.includes(`data-website="${configured.UMAMI_WEBSITE_ID}" data-script="${configured.UMAMI_SCRIPT_URL}" data-domains="fontcrate.example"`));
      for (const event of ['download', 'github', 'guide', 'language-switch']) assert.ok(html.includes(`data-umami-event="${event}"`));
      for (const match of html.matchAll(/<a[^>]*data-umami-event=[^>]*>/g)) {
        assert.match(match[0], /data-umami-event-language=/);
        assert.match(match[0], /data-umami-event-position=/);
      }
    }
    const sitemap = await readFile(join(dir, 'sitemap.xml'), 'utf8');
    assert.match(sitemap, /<loc>https:\/\/fontcrate.example\/<\/loc>/);
    assert.match(sitemap, /<loc>https:\/\/fontcrate.example\/en\/<\/loc>/);
    assert.match(await readFile(join(dir, 'robots.txt'), 'utf8'), /Sitemap: https:\/\/fontcrate.example\/sitemap.xml/);
    await access(join(dir, 'assets/social-cover.png'));
  });
});
test('partial analytics configuration never inserts a tracking script', async () => {
  for (const env of [{ UMAMI_SCRIPT_URL: configured.UMAMI_SCRIPT_URL }, { UMAMI_WEBSITE_ID: configured.UMAMI_WEBSITE_ID }]) {
    await fixture(env, async dir => assert.doesNotMatch(await readFile(join(dir, 'index.html'), 'utf8'), /<script defer/));
  }
});
test('configuration rejects invalid URLs or UUIDs and escapes domain attributes', async () => {
  for (const env of [{ SITE_URL: 'https://example.com/en/' }, { SITE_URL: 'http://example.com' }, { SITE_URL: 'https://user:password@example.com' }, { SITE_URL: 'invalid' }, { UMAMI_SCRIPT_URL: 'javascript:alert(1)' }, { UMAMI_WEBSITE_ID: 'not-a-uuid' }]) assert.throws(() => configuration(env));
  await fixture({ ...configured, UMAMI_DOMAINS: 'example.com" onload="bad' }, async dir => {
    const html = await readFile(join(dir, 'index.html'), 'utf8');
    assert.match(html, /data-domains="example.com&quot; onload=&quot;bad"/);
  });
});

test('production analytics uses environment IDs only and rejects invalid Google IDs', async () => {
  for (const key of ['GA4_MEASUREMENT_ID', 'GTM_CONTAINER_ID']) {
    assert.throws(() => configuration({ [key]: 'G-"><script>' }), new RegExp(key));
  }
  await fixture({ SITE_URL: configured.SITE_URL, UMAMI_WEBSITE_ID: configured.UMAMI_WEBSITE_ID,
    GA4_MEASUREMENT_ID: ' G-ABC123 ', GTM_CONTAINER_ID: 'GTM-ABC123' }, async dir => {
    for (const path of ['index.html', 'en/index.html']) {
      const html = await readFile(join(dir, path), 'utf8');
      assert.ok(html.includes('data-ga4="G-ABC123" data-gtm="GTM-ABC123"'));
      assert.ok(html.includes('data-script="https://umami.hwangzhun.com/script.js"'));
    }
  });
});

test('production origin, privacy signals, GA4 standalone and GTM ownership', async () => {
  const { runInNewContext } = await import('node:vm');
  const code = await readFile(new URL('../assets/analytics.js', import.meta.url), 'utf8');
  const origin = 'https://fontcrate.example';
  function run(options = {}, navigator = {}, host = origin) {
    const tags = [], window = {};
    let click;
    const document = {
      currentScript: { dataset: { origin, ga4: 'G-TEST', ...options } },
      createElement: () => ({ dataset: {} }), head: { append: tag => tags.push(tag) },
      addEventListener: (_, listener) => { click = listener; }
    };
    runInNewContext(code, { document, window, navigator, URL, location: { origin: host, hostname: new URL(host).hostname } });
    click?.({ target: { closest: () => ({ dataset: { umamiEvent: 'language-switch', umamiEventLanguage: 'en', umamiEventPosition: 'header' } }) } });
    return { tags, urls: tags.map(tag => tag.src), events: window.dataLayer };
  }
  const umami = { website: configured.UMAMI_WEBSITE_ID, script: configured.UMAMI_SCRIPT_URL };
  for (const blocked of [run(umami, {}, 'http://localhost'), run(umami, { doNotTrack: '1' }), run(umami, { globalPrivacyControl: true })]) {
    assert.equal(blocked.urls.length, 0);
  }
  const domains = 'other.example, fontcrate.example';
  const pair = run({ ...umami, ga4: '', domains, script: 'https://analytics.example/stats/script.js' });
  assert.deepEqual(pair.urls, ['https://analytics.example/stats/script.js', 'https://analytics.example/stats/recorder.js']);
  for (const tag of pair.tags) {
    assert.equal(tag.dataset.websiteId, configured.UMAMI_WEBSITE_ID);
    assert.equal(tag.dataset.domains, domains);
  }
  const direct = run();
  assert.deepEqual(run({ ...umami, domains: 'other.example' }).urls, direct.urls);
  assert.deepEqual(direct.urls, ['https://www.googletagmanager.com/gtag/js?id=G-TEST']);
  assert.equal(direct.events[2][1], 'fc_language_switch');
  const container = run({ gtm: 'GTM-TEST', website: configured.UMAMI_WEBSITE_ID, script: configured.UMAMI_SCRIPT_URL });
  assert.deepEqual(container.urls, [configured.UMAMI_SCRIPT_URL, 'https://analytics.example/recorder.js', 'https://www.googletagmanager.com/gtm.js?id=GTM-TEST']);
  assert.equal(container.events[0].ga4_measurement_id, 'G-TEST');
  assert.equal(container.events[2].event, 'fc_language_switch');
  assert.equal(container.events[2].language, 'en');
  assert.equal(run({ ga4: '', gtm: 'GTM-TEST' }).events[0].event, 'gtm.js');
});

test('localized MainType guides, canonical URLs and sitemap stay in sync', async () => {
  await fixture(configured, async dir => {
    const xml = await readFile(join(dir, 'sitemap.xml'), 'utf8');
    const entries = [...xml.matchAll(/<url>([\s\S]*?)<\/url>/g)].map(match => match[1]);
    assert.equal(entries.length, 4);
    const origin = new URL(configured.SITE_URL).origin;
    for (const slug of ['', 'maintype-alternative/']) {
      for (const prefix of ['/', '/en/']) {
        const path = prefix + slug;
        const html = await readFile(join(dir, path, 'index.html'), 'utf8');
        const entry = entries.find(item => item.includes(`<loc>${origin}${path}</loc>`));
        assert.ok(entry);
        assert.ok(html.includes(`rel="canonical" href="${origin}${path}"`));
        assert.ok(html.includes('href="/sitemap.xml"'));
        for (const [lang, base] of [['zh-CN', '/'], ['en', '/en/'], ['x-default', '/']]) {
          const pair = `hreflang="${lang}" href="${origin}${base}${slug}"`;
          assert.ok(html.includes(pair) && entry.includes(pair));
        }
        assert.equal((entry.match(/<image:loc>/g) || []).length, slug ? 1 : 3);
        assert.equal((html.match(/<h1\b/g) || []).length, 1);
        if (slug) {
          assert.match(html, /<h1>.*MainType/);
          assert.match(html, /"@type":"Article"/);
          assert.doesNotMatch(html, /gallery\.js/);
        } else {
          assert.ok(html.includes(`href="${prefix}maintype-alternative/"`));
          if (prefix === '/') for (const phrase of ['字体管理工具', '字体管理软件', 'MainType 平替']) assert.ok(html.includes(phrase));
        }
      }
    }
  });
});
