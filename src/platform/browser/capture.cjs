// Embedded at build time; executed with node -e (no npm, workspace code, or debugger socket).
'use strict';
const fs = require('node:fs');
const path = require('node:path');
const { spawn } = require('node:child_process');
const sleep = ms => new Promise(resolve => setTimeout(resolve, ms));
const usable = value => {
  try {
    const u = new URL(value);
    return value.length <= 4096 && ['http:', 'https:'].includes(u.protocol) && !u.username && !u.password;
  } catch { return false; }
};

// Evaluated only in our main-frame isolated world; no source text comes from a URL, caller or page.
function readDocument() {
  const cut = (s, n) => String(s || '').slice(0, n).replace(/[\uD800-\uDFFF]/gu, '\uFFFD');
  const shown = e => e && e.getClientRects().length &&
    (!e.checkVisibility || e.checkVisibility({ checkOpacity: true, checkVisibilityCSS: true }));
  const links = [];
  let budget = 32768;
  for (let i = 0; i < Math.min(4096, document.links.length) && links.length < 128; i++) {
    const a = document.links[i];
    if (!shown(a) || !['http:', 'https:'].includes(a.protocol) || a.username || a.password || a.href.length > 4096) continue;
    const label = cut(a.innerText || a.getAttribute('aria-label') || a.title || a.querySelector('img')?.alt, 160);
    const size = label.length + a.href.length;
    if (size > budget) continue;
    budget -= size;
    links.push([label, a.href]);
  }
  return { url: location.href, title: cut(document.title, 512),
    text: cut(shown(document.body) ? document.body.innerText : '', 65536), links };
}

async function capture() {
  if (Number(process.versions.node.split('.')[0]) < 18) throw Error('Chromium capture requires Node.js 18 or newer.');
  const url = fs.readFileSync('request', 'utf8');
  const probe = url === 'setup-probe';
  if (!probe && !usable(url)) throw Error('Chromium capture accepts only HTTP(S) navigation without URL credentials.');
  const chrome = spawn(process.argv[1], [
    '--headless=new', '--remote-debugging-pipe', '--user-data-dir=' + path.join(process.cwd(), 'profile'),
    '--disable-extensions', '--disable-component-extensions-with-background-pages', '--disable-sync',
    '--disable-default-apps', '--disable-background-networking', '--disable-component-update',
    '--disable-breakpad', '--disable-crashpad-for-testing', '--no-first-run', '--no-default-browser-check',
    '--password-store=basic', '--use-mock-keychain', '--deny-permission-prompts', '--enable-automation',
    '--disk-cache-size=8388608', '--media-cache-size=8388608', '--window-size=960,720', 'about:blank',
  ], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'], windowsHide: true });
  const [send, receive] = chrome.stdio.slice(3);
  const pending = new Map(), ready = new Set();
  let seq = 0, received = 0, session, failed;
  const fail = error => {
    if (failed) return;
    failed = error;
    for (const { reject } of pending.values()) reject(error);
    pending.clear();
  };
  const closed = Error('Chromium closed its private capture pipe. Check that an installed Chrome/Chromium can run headless with its sandbox enabled.');
  const exited = new Promise(resolve => chrome.once('close', () => { fail(closed); resolve(); }));
  chrome.on('error', () => fail(Error('Could not launch the configured Chrome/Chromium executable.')));
  send.on('error', () => fail(closed));
  receive.on('error', () => fail(closed));
  receive.on('end', () => fail(closed));
  function call(method, params = {}, sessionId) {
    if (failed) return Promise.reject(failed);
    return new Promise((resolve, reject) => {
      const id = ++seq;
      pending.set(id, { method, resolve, reject });
      send.write(JSON.stringify({ id, method, params, sessionId }) + '\0');
    });
  }
  function accept(frame) {
    if (failed) return;
    const m = JSON.parse(frame);
    if (m.id) {
      const p = pending.get(m.id);
      if (!p) return;
      pending.delete(m.id);
      // Do not forward arbitrary page-controlled protocol diagnostics to the terminal.
      if (m.error) p.reject(Error(`Chromium could not perform ${p.method}. A recent Chrome/Chromium is required.`));
      else p.resolve(m.result);
    } else if (m.sessionId === session && session) {
      const p = m.params;
      if (m.method === 'Network.dataReceived') {
        received += Math.max(p.dataLength, p.encodedDataLength);
        if (received > 32 * 1024 * 1024) return fail(Error('Page exceeded the 32 MiB resource limit.'));
      }
      if (m.method === 'Page.lifecycleEvent' && p.name === 'DOMContentLoaded' && ready.size < 128) ready.add(p.loaderId);
      if (m.method === 'Fetch.requestPaused') {
        const safe = usable(p.request.url);
        call(safe ? 'Fetch.continueRequest' : 'Fetch.failRequest', safe ? { requestId: p.requestId } :
          { requestId: p.requestId, errorReason: 'BlockedByClient' }, session).catch(fail);
      }
      if (m.method === 'Fetch.authRequired') call('Fetch.continueWithAuth', {
        requestId: p.requestId, authChallengeResponse: { response: 'CancelAuth' },
      }, session).catch(fail);
    }
  }
  let frameSize = 0, total = 0, parts = [];
  receive.on('data', chunk => {
    if (failed) return;
    total += chunk.length;
    if (total > 12 * 1024 * 1024) return fail(Error('Chromium exceeded the protocol traffic limit.'));
    let start = 0;
    while (start < chunk.length) {
      const end = chunk.indexOf(0, start);
      const part = chunk.subarray(start, end === -1 ? chunk.length : end);
      frameSize += part.length;
      if (frameSize > 1024 * 1024) return fail(Error('Chromium exceeded the protocol frame limit.'));
      parts.push(part);
      if (end === -1) break;
      try { accept(Buffer.concat(parts, frameSize).toString('utf8')); }
      catch { return fail(Error('Invalid Chromium pipe response.')); }
      frameSize = 0;
      parts = [];
      start = end + 1;
    }
  });
  // Independent of the outer worker deadline, also bound an orphaned helper's lifetime.
  const deadline = setTimeout(() => fail(Error('Chromium timed out while loading the page.')), 17500);
  try {
    await call('Browser.setDownloadBehavior', { behavior: 'deny' });
    const { targetId } = await call('Target.createTarget', { url: 'about:blank' });
    ({ sessionId: session } = await call('Target.attachToTarget', { targetId, flatten: true }));
    const page = (method, params) => call(method, params, session);
    await page('Page.enable');
    await page('Network.enable', { maxPostDataSize: 0 });
    await page('Page.setLifecycleEventsEnabled', { enabled: true });
    await page('Page.setInterceptFileChooserDialog', { enabled: true });
    await page('Fetch.enable', { patterns: [{ resourceType: 'Document', requestStage: 'Request' }], handleAuthRequests: true });
    await page('Emulation.setDeviceMetricsOverride', { width: 960, height: 720, deviceScaleFactor: 1, mobile: false });
    if (probe) {
      const shot = await page('Page.captureScreenshot', { format: 'png', clip: { x: 0, y: 0, width: 8, height: 8, scale: 1 } });
      if (!shot.data) throw Error('Chromium could not render its setup page.');
      return true;
    }
    const nav = await page('Page.navigate', { url });
    if (nav.errorText || nav.isDownload) throw Error('Chromium could not load the requested page' +
      (/^net::ERR_[A-Z0-9_]+$/.test(nav.errorText) ? ': ' + nav.errorText : '.'));
    // Do not block forever on analytics, HMR sockets, fonts, or another long-lived resource.
    const settle = Date.now() + 4000;
    while (!failed && !ready.has(nav.loaderId) && Date.now() < settle) await sleep(35);
    await sleep(450); // allow client-rendered documents to hydrate and paint
    const frame = (await page('Page.getFrameTree')).frameTree.frame;
    if (!usable(frame.url) || frame.unreachableUrl) throw Error('Chromium did not reach a readable HTTP(S) document.');
    const { executionContextId } = await page('Page.createIsolatedWorld', { frameId: frame.id, worldName: 'eevee-reader' });
    const dom = await page('Runtime.evaluate', { expression: '(' + readDocument.toString() + ')()', contextId: executionContextId, returnByValue: true });
    const doc = dom.result?.value;
    if (dom.exceptionDetails || !doc || !usable(doc.url)) throw Error('Could not read the current HTTP(S) document.');
    const { cssVisualViewport: viewport } = await page('Page.getLayoutMetrics');
    const shot = await page('Page.captureScreenshot', { format: 'png', fromSurface: true, captureBeyondViewport: true,
      clip: { x: viewport.pageX, y: viewport.pageY, width: 960, height: 720, scale: 0.1 } });
    const last = (await page('Page.getFrameTree')).frameTree.frame;
    if (last.loaderId !== frame.loaderId || last.url !== frame.url || last.unreachableUrl) throw Error('The page navigated during capture. Open it again.');
    if (!shot.data || shot.data.length > 128 * 1024) throw Error('Chromium did not return a bounded page thumbnail.');
    return { ...doc, png: shot.data };
  } finally {
    clearTimeout(deadline);
    await Promise.race([call('Browser.close').catch(() => {}), sleep(400)]);
    await Promise.race([exited, sleep(650)]);
    if (chrome.exitCode === null && chrome.signalCode === null) chrome.kill('SIGKILL');
    send.destroy();
    receive.destroy();
  }
}
capture().then(result => {
  const reply = JSON.stringify(result === true ? { ready: true } : { page: result });
  if (Buffer.byteLength(reply) > 768 * 1024) throw Error('Chromium response exceeded the capture limit.');
  process.stdout.write(reply);
}).catch(error => process.stdout.write(JSON.stringify({ error: String(error.message).slice(0, 512) })));
