const { test } = require('node:test');
const assert = require('node:assert/strict');
const http = require('node:http');
const handler = require('../api/mcp');

// Approximate request shapes, from Google's documentation and from Gemini CLI 0.67.0 requests observed on 2026-12-11:
// - The Gemini CLI sent no Origin header, User-Agent "node", and a GET stream request after initialize (observed).
//   No Google page states an Origin header for any Gemini product; other products are assumed to send none (not verified).
// - https://developers.google.com/connected-apps/mcp/server-optimization: requests send "Accept: application/json, text/event-stream",
//   and a stateless server may answer the GET stream request with HTTP 405.
async function startServer(t) {
  const server = http.createServer((req, res) => handler(req, res));
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => new Promise(resolve => server.close(resolve)));
  return `http://127.0.0.1:${server.address().port}/api/mcp`;
}

const initialize = {
  jsonrpc: '2.0', id: 1, method: 'initialize',
  params: { protocolVersion: '2025-11-25', capabilities: {}, clientInfo: { name: 'gemini-cli-mcp-client', version: '0.0.1' } },
};

test('a Gemini CLI style request without an Origin header initializes the server', async t => {
  const url = await startServer(t);
  const response = await fetch(url, {
    method: 'POST',
    headers: { 'Content-Type': 'application/json', Accept: 'application/json, text/event-stream', 'User-Agent': 'node' },
    body: JSON.stringify(initialize),
  });
  assert.equal(response.status, 200);
  const body = await response.json();
  assert.equal(body.result.serverInfo.name, 'ICU Drip');
  assert.equal(body.result.protocolVersion, '2025-11-25');
});

test('the GET stream request from a Gemini client gets 405 from the stateless server', async t => {
  const url = await startServer(t);
  const response = await fetch(url, { headers: { Accept: 'text/event-stream', 'User-Agent': 'node' } });
  assert.equal(response.status, 405);
  assert.equal(response.headers.get('allow'), 'POST');
});

test('a browser Origin from gemini.google.com stays rejected because Google documents no browser origin', async t => {
  const url = await startServer(t);
  const response = await fetch(url, {
    method: 'POST',
    headers: { Origin: 'https://gemini.google.com', 'Content-Type': 'application/json', Accept: 'application/json, text/event-stream' },
    body: JSON.stringify(initialize),
  });
  assert.equal(response.status, 403);
});
