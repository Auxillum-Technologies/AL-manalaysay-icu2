const http = require('http');
const fs = require('fs');
const path = require('path');

// Local dev: read OPENROUTER_API_KEY (and optional CHAT_MODEL) from .env when present.
try { process.loadEnvFile(path.join(__dirname, '.env')); } catch { /* no .env file */ }

const chatHandler = require('./api/chat');
const mcpHandler = require('./api/mcp');

const PORT = process.env.PORT || 3000;
const PUBLIC_DIR = __dirname;

const MIME_TYPES = {
  '.html': 'text/html; charset=utf-8',
  '.css': 'text/css; charset=utf-8',
  '.js': 'application/javascript; charset=utf-8',
  '.json': 'application/json; charset=utf-8',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
  '.svg': 'image/svg+xml',
  '.txt': 'text/plain; charset=utf-8',
  '.xml': 'application/xml; charset=utf-8',
  '.ico': 'image/x-icon',
  '.woff2': 'font/woff2',
  '.md': 'text/markdown; charset=utf-8'
};

const server = http.createServer((req, res) => {
  let reqUrl = req.url.split('?')[0].split('#')[0];
  if (reqUrl === '/api/mcp') {
    mcpHandler(req, res).catch(() => { if (!res.headersSent) res.writeHead(500); res.end(); });
    return;
  }
  if (reqUrl === '/api/chat') {
    chatHandler(req, res).catch(err => {
      console.error('[chat] handler crashed:', err);
      if (!res.headersSent) res.writeHead(500);
      res.end();
    });
    return;
  }
  if (reqUrl.endsWith('/')) reqUrl += 'index.html';
  if (path.basename(reqUrl).startsWith('.env')) {
    res.writeHead(403);
    res.end('Access Denied');
    return;
  }

  let filePath = path.join(PUBLIC_DIR, reqUrl);
  if (!filePath.startsWith(PUBLIC_DIR)) {
    res.writeHead(403);
    res.end('Access Denied');
    return;
  }

  fs.stat(filePath, (err, stats) => {
    if (err || !stats.isFile()) {
      res.writeHead(404, { 'Content-Type': 'text/html; charset=utf-8' });
      res.end('<h1>404 Not Found</h1>');
      return;
    }

    const ext = path.extname(filePath).toLowerCase();
    const contentType = MIME_TYPES[ext] || 'application/octet-stream';

    res.writeHead(200, {
      'Content-Type': contentType,
      'Cache-Control': 'no-cache',
      'Access-Control-Allow-Origin': '*'
    });

    fs.createReadStream(filePath).pipe(res);
  });
});

server.listen(PORT, '127.0.0.1', () => {
  console.log(`ABG Server running at http://127.0.0.1:${PORT}/`);
});
