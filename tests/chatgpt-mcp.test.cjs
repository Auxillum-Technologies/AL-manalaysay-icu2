const { test } = require('node:test');
const assert = require('node:assert/strict');
const http = require('node:http');
const { Client } = require('@modelcontextprotocol/sdk/client/index.js');
const { StreamableHTTPClientTransport } = require('@modelcontextprotocol/sdk/client/streamableHttp.js');
const handler = require('../api/mcp');
const { calculateInfusion } = require('../lib/chatgpt-tools');

test('infusion arithmetic handles time, weight, activity, and rejects ambiguous inputs', () => {
  const input = { dose: 0.1, doseUnit: 'mcg/kg/min', concentration: 80, concentrationUnit: 'mcg/mL', weightKg: 70 };
  assert.equal(calculateInfusion(input).rate, 5.25);
  assert.equal(calculateInfusion({ dose: 1000, doseUnit: 'units/hr', concentration: 100, concentrationUnit: 'units/mL' }).rate, 10);
  assert.equal(calculateInfusion({ dose: 2, doseUnit: 'mg/hr', concentration: 1, concentrationUnit: 'mg/mL' }).rate, 2);
  assert.throws(() => calculateInfusion({ ...input, weightKg: undefined }), /Weight/);
  assert.throws(() => calculateInfusion({ ...input, concentrationUnit: 'mg/mL' }), /matching/);
  assert.throws(() => calculateInfusion({ ...input, dose: -1 }), /positive/);
  assert.throws(() => calculateInfusion({ ...input, concentration: 0 }), /positive/);
  assert.throws(() => calculateInfusion({ ...input, doseUnit: 'mcg/min' }), /omitted/);
});

test('real MCP client initializes, discovers tools, searches, fetches, calculates, and rejects invalid calls', async t => {
  const server = http.createServer((req, res) => handler(req, res));
  await new Promise(resolve => server.listen(0, '127.0.0.1', resolve));
  t.after(() => new Promise(resolve => server.close(resolve)));
  const url = new URL(`http://127.0.0.1:${server.address().port}/api/mcp`);
  const client = new Client({ name: 'integration-test', version: '1.0.0' });
  t.after(() => client.close());
  await client.connect(new StreamableHTTPClientTransport(url));
  const { tools } = await client.listTools();
  assert.deepEqual(tools.map(tool => tool.name).sort(), ['calculate_infusion', 'fetch', 'search']);
  assert(tools.every(tool => tool.annotations.readOnlyHint));
  const found = await client.callTool({ name: 'search', arguments: { query: 'norepinephrine' } });
  assert.equal(found.structuredContent.results[0].id, 'levophed');
  const page = await client.callTool({ name: 'fetch', arguments: { id: 'levophed' } });
  assert.equal(page.structuredContent.url, 'https://icudrip.com/drugs/norepinephrine/');
  const result = await client.callTool({ name: 'calculate_infusion', arguments: { dose: 0.1, doseUnit: 'mcg/kg/min', concentration: 80, concentrationUnit: 'mcg/mL', weightKg: 70 } });
  assert.equal(result.structuredContent.rate, 5.25);
  const invalid = await client.callTool({ name: 'fetch', arguments: { id: '../../.env' } });
  assert.equal(invalid.isError, true);
  const mismatch = await client.callTool({ name: 'calculate_infusion', arguments: { dose: 1, doseUnit: 'mg/hr', concentration: 1, concentrationUnit: 'mcg/mL' } });
  assert.equal(mismatch.isError, true);
  const response = await fetch(url, { method: 'POST', headers: { Origin: 'https://untrusted.example' } });
  assert.equal(response.status, 403);
});
