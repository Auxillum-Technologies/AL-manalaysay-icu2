'use strict';
const { McpServer } = require('@modelcontextprotocol/sdk/server/mcp.js');
const { StreamableHTTPServerTransport } = require('@modelcontextprotocol/sdk/server/streamableHttp.js');
const { z } = require('zod');
const { searchReferences, fetchReference, calculateInfusion } = require('../lib/chatgpt-tools');
const annotations = { readOnlyHint: true, destructiveHint: false, openWorldHint: false, idempotentHint: true };
const result = data => ({ content: [{ type: 'text', text: JSON.stringify(data) }], structuredContent: data });

function createServer() {
  const server = new McpServer({ name: 'ICU Drip', version: '1.0.0' });
  server.registerTool('search', {
    title: 'Search ICU Drip references',
    description: 'Find ICU medication and calculation references by drug name, generic name, or category. Supply keywords only, without personal or patient information.',
    inputSchema: { query: z.string().trim().min(1).max(100) }, annotations,
  }, async ({ query }) => result(searchReferences(query)));
  server.registerTool('fetch', {
    title: 'Get ICU Drip reference links',
    description: 'Get a reference summary and direct calculator link using an ID returned by search. Returns source links, not a prescribing recommendation.',
    inputSchema: { id: z.string().min(1).max(50) }, annotations,
  }, async ({ id }) => {
    try { return result(fetchReference(id)); }
    catch (error) { return { isError: true, content: [{ type: 'text', text: error.message }] }; }
  });
  server.registerTool('calculate_infusion', {
    title: 'Calculate prescribed infusion arithmetic',
    description: 'Convert an already prescribed dose and confirmed final concentration to mL/hr. Never select a dose or assume missing inputs. Use matching mcg, mg, or units. Do not send identifiers or clinical history.',
    inputSchema: {
      dose: z.number().positive().finite(),
      doseUnit: z.enum(['mcg/kg/min', 'mcg/kg/hr', 'mg/kg/min', 'mg/kg/hr', 'units/kg/min', 'units/kg/hr', 'mcg/min', 'mcg/hr', 'mg/min', 'mg/hr', 'units/min', 'units/hr']),
      concentration: z.number().positive().finite(),
      concentrationUnit: z.enum(['mcg/mL', 'mg/mL', 'units/mL']),
      weightKg: z.number().positive().finite().optional(),
    }, annotations,
  }, async input => {
    try { return result(calculateInfusion(input)); }
    catch (error) { return { isError: true, content: [{ type: 'text', text: error.message }] }; }
  });
  return server;
}

module.exports = async function handler(req, res) {
  res.setHeader('Cache-Control', 'no-store');
  const origin = req.headers.origin;
  if (origin && !['https://chatgpt.com', 'https://icudrip.com'].includes(origin)) {
    res.writeHead(403); res.end('Origin not allowed'); return;
  }
  if (req.method !== 'POST') {
    res.setHeader('Allow', 'POST'); res.writeHead(405); res.end('Use MCP Streamable HTTP POST.'); return;
  }
  const server = createServer();
  const transport = new StreamableHTTPServerTransport({ sessionIdGenerator: undefined, enableJsonResponse: true });
  res.on('close', () => { transport.close(); server.close(); });
  try {
    await server.connect(transport);
    await transport.handleRequest(req, res, req.body);
  } catch {
    if (!res.headersSent) { res.writeHead(500); res.end('MCP request failed.'); }
  }
};
module.exports.createServer = createServer;
