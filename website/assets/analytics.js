(() => {
  const { origin, ga4, gtm, website, script, domains } = document.currentScript.dataset;
  if (location.origin !== origin || navigator.doNotTrack === '1' || navigator.globalPrivacyControl) return;
  function load(src, data = {}) {
    const tag = document.createElement('script');
    tag.async = true;
    Object.assign(tag.dataset, data);
    tag.src = src;
    document.head.append(tag);
  }

  // Gate both scripts here even if the recorder ignores data-domains.
  if (website && (!domains || domains.split(',').some(host => host.trim().toLowerCase() === location.hostname))) {
    const data = { websiteId: website, ...(domains && { domains }) };
    load(script, data);
    load(new URL('recorder.js', script).href, data);
  }
  if (!gtm && !ga4) return;
  const layer = window.dataLayer = window.dataLayer || [];
  if (gtm) {
    // The container owns the Google tag and sends the only page view.
    if (ga4) layer.push({ ga4_measurement_id: ga4 });
    layer.push({ 'gtm.start': Date.now(), event: 'gtm.js' });
    load('https://www.googletagmanager.com/gtm.js?id=' + encodeURIComponent(gtm));
  } else {
    window.gtag = function () { layer.push(arguments); };
    window.gtag('js', new Date());
    window.gtag('config', ga4);
    load('https://www.googletagmanager.com/gtag/js?id=' + encodeURIComponent(ga4));
  }
  document.addEventListener('click', event => {
    const link = event.target.closest('a[data-umami-event]');
    if (!link) return;
    const name = 'fc_' + link.dataset.umamiEvent.replaceAll('-', '_');
    const data = { language: link.dataset.umamiEventLanguage, position: link.dataset.umamiEventPosition };
    if (gtm) layer.push({ event: name, ...data });
    else window.gtag('event', name, data);
  });
})();
