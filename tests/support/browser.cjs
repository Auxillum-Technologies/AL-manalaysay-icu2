'use strict';
// Opens the real site in headless Chrome through the Chrome DevTools Protocol, with no extra
// dependency: Node's built-in WebSocket talks to Chrome. A small static server serves the
// site files. /api/chat is a stub that reports the AI path as off, so no test reaches a paid API.
const fs = require('node:fs');
const http = require('node:http');
const os = require('node:os');
const path = require('node:path');
const { spawn, spawnSync } = require('node:child_process');

const ROOT = path.join(__dirname, '..', '..');
const TYPES = {
  '.html': 'text/html; charset=utf-8', '.css': 'text/css; charset=utf-8', '.js': 'text/javascript; charset=utf-8',
  '.json': 'application/json', '.png': 'image/png', '.svg': 'image/svg+xml', '.woff2': 'font/woff2'
};

function findChrome() {
  const names = [process.env.CHROME_PATH, 'google-chrome', 'google-chrome-stable', 'chromium', 'chromium-browser'];
  for (const name of names.filter(Boolean)) {
    if (spawnSync(name, ['--version'], { stdio: 'ignore' }).status === 0) return name;
  }
  return null;
}

function startSite() {
  const server = http.createServer((req, res) => {
    const urlPath = decodeURIComponent(new URL(req.url, 'http://x').pathname);
    if (urlPath === '/api/chat') {
      res.setHeader('Content-Type', 'application/json');
      if (req.method === 'GET') return res.end(JSON.stringify({ ai: false }));
      res.statusCode = 503;
      return res.end(JSON.stringify({ error: 'AI assistant is not configured' }));
    }
    const file = path.join(ROOT, urlPath === '/' ? 'index.html' : urlPath);
    if (!file.startsWith(ROOT + path.sep) || !fs.existsSync(file) || !fs.statSync(file).isFile()) {
      res.statusCode = 404;
      return res.end('not found');
    }
    res.setHeader('Content-Type', TYPES[path.extname(file)] || 'application/octet-stream');
    res.end(fs.readFileSync(file));
  });
  return new Promise(resolve => server.listen(0, '127.0.0.1', () => resolve(server)));
}

function launchChrome(binary) {
  const profile = fs.mkdtempSync(path.join(os.tmpdir(), 'icu-chrome-'));
  const proc = spawn(binary, [
    '--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
    '--no-first-run', '--no-default-browser-check', '--disable-gpu', '--window-size=420,860', 'about:blank'
  ], { stdio: ['ignore', 'ignore', 'pipe'] });
  return new Promise((resolve, reject) => {
    let err = '';
    let started = false;
    const fail = message => {
      clearTimeout(timer);
      proc.kill();
      fs.rmSync(profile, { recursive: true, force: true });
      reject(new Error(message));
    };
    const timer = setTimeout(() => fail(`Chrome did not start: ${err}`), 20000);
    proc.on('error', e => fail(`Chrome could not run: ${e.message}`));
    proc.stderr.on('data', chunk => {
      err += chunk;
      const match = err.match(/DevTools listening on (ws:\/\/\S+)/);
      if (match && !started) {
        started = true;
        clearTimeout(timer);
        resolve({ proc, profile, wsUrl: match[1] });
      }
    });
    proc.on('exit', code => { if (!started) fail(`Chrome exited with ${code}: ${err}`); });
  });
}

function connect(wsUrl) {
  const ws = new WebSocket(wsUrl);
  let nextId = 1;
  const pending = new Map();
  const listeners = [];
  ws.onmessage = ({ data }) => {
    const msg = JSON.parse(data);
    if (msg.id && pending.has(msg.id)) {
      const { resolve, reject } = pending.get(msg.id);
      pending.delete(msg.id);
      if (msg.error) reject(new Error(msg.error.message));
      else resolve(msg.result);
    } else if (msg.method) {
      for (const fn of listeners) fn(msg);
    }
  };
  const send = (method, params = {}, sessionId) => new Promise((resolve, reject) => {
    const id = nextId++;
    pending.set(id, { resolve, reject });
    ws.send(JSON.stringify({ id, method, params, ...(sessionId ? { sessionId } : {}) }));
  });
  return new Promise((resolve, reject) => {
    ws.onopen = () => resolve({ send, on: fn => listeners.push(fn), close: () => ws.close() });
    ws.onerror = () => reject(new Error('DevTools connection failed'));
  });
}

// Loads the site home page and returns a page handle: evaluate(expression) runs in the page,
// and requests lists every URL the page asked for.
async function openSite() {
  const binary = findChrome();
  if (!binary) return null;
  const server = await startSite();
  let chrome;
  let cdp;
  const stop = async () => {
    if (cdp) cdp.close();
    if (chrome) {
      chrome.proc.kill();
      await new Promise(resolve => (chrome.proc.exitCode !== null || chrome.proc.signalCode !== null
        ? resolve() : chrome.proc.once('exit', resolve)));
      fs.rmSync(chrome.profile, { recursive: true, force: true });
    }
    await new Promise(resolve => server.close(resolve));
  };
  try {
    const origin = `http://127.0.0.1:${server.address().port}`;
    chrome = await launchChrome(binary);
    cdp = await connect(chrome.wsUrl);
    const { targetId } = await cdp.send('Target.createTarget', { url: 'about:blank' });
    const { sessionId } = await cdp.send('Target.attachToTarget', { targetId, flatten: true });
    const requests = [];
    let loaded;
    const loadedPromise = new Promise(resolve => { loaded = resolve; });
    cdp.on(msg => {
      if (msg.sessionId !== sessionId) return;
      if (msg.method === 'Network.requestWillBeSent') requests.push(msg.params.request.url);
      if (msg.method === 'Page.loadEventFired') loaded();
    });
    await cdp.send('Network.enable', {}, sessionId);
    await cdp.send('Page.enable', {}, sessionId);
    await cdp.send('Page.navigate', { url: `${origin}/` }, sessionId);
    await loadedPromise;

    const evaluate = async expression => {
      const { result, exceptionDetails } = await cdp.send('Runtime.evaluate',
        { expression, awaitPromise: true, returnByValue: true }, sessionId);
      if (exceptionDetails) throw new Error(exceptionDetails.exception?.description || exceptionDetails.text);
      return result.value;
    };
    return { origin, requests, evaluate, close: stop };
  } catch (err) {
    await stop();
    throw err;
  }
}

module.exports = { openSite };
