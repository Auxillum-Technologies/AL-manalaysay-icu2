# ICU Drip Gemini integration

## Implemented connection

Gemini uses the same MCP endpoint as ChatGPT: `https://icudrip.com/api/mcp` after deployment.
The transport, the three read-only tools, and the limits of the arithmetic tool are described in [the ChatGPT guide](chatgpt-integration.md#implemented-connection).
The arithmetic tool does not select a medication dose or validate a clinical prescription.
Do not send patient identifiers, clinical histories, or other protected health information.

## Origin header

The endpoint rejects a request whose browser `Origin` header is not on its allow list.
A request without an `Origin` header is accepted.
Google's documentation for Antigravity, the Gemini CLI, the Gemini API, Gemini app custom apps, Gemini Enterprise, and Gemini Team does not state an `Origin` header.
Antigravity and the Gemini CLI run as local processes.
Gemini Enterprise routes requests to public MCP servers through the Google-managed network.
The Gemini API and Gemini app requests come from Google, but Google does not state their headers.
The Gemini CLI 0.67.0 sent no `Origin` header to a local copy of this endpoint on 2026-12-11.
The other products are assumed to send no `Origin` header, and this assumption is NOT VERIFIED.
For this reason, the allow list has no Gemini origin.
Add a Gemini origin only when Google documents one.

## Connect each Gemini product

Use the server name `icudrip`.
Gemini CLI server names must not contain underscores.
Gemini API server names should not contain hyphens.

### Antigravity

Use Antigravity with a personal Google Account, because the Gemini CLI no longer accepts that sign-in.
The Antigravity app, the Antigravity IDE, and the Antigravity CLI (`agy`) read MCP servers from `mcp_config.json`.
The global file is `~/.gemini/config/mcp_config.json`.
A workspace file is `.agents/mcp_config.json` in the workspace.
Add this entry:

```json
{
  "mcpServers": {
    "icudrip": { "serverUrl": "https://icudrip.com/api/mcp" }
  }
}
```

Use `serverUrl`.
Antigravity supports only Streamable HTTP for remote servers, and it does not accept `httpUrl` or `sseUrl`.
In the CLI, `agy mcp add --type http icudrip https://icudrip.com/api/mcp` adds the same server to the global file.
`agy mcp list` shows only the servers in the global file and their config status, not workspace servers or tools.
Run `/mcp` to see the connection status and the tools.
Then run the fictional test in Test example below.
For 0.1 mcg/kg/min, a fictional 70 kg, and 80 mcg/mL, the expected result is 5.25 mL/hr.
In the IDE, click the `...` menu at the top of the agent panel, then MCP Servers, then Manage MCP Servers, then View raw config.
In the app, click Customizations, then Installed, and find MCP Servers.
Click Copy Config File Path to find the file that the app uses.
Antigravity IDE 1.23.2 on Linux uses a different file and a stricter schema.
Open that file through View raw config.
Antigravity asks for approval before it runs an MCP tool, unless a permission rule allows the tool.
Keep this approval on for normal use.

### Gemini CLI

Trust the project folder first.
In an untrusted folder, the Gemini CLI 0.73.0 disables all MCP servers, and `gemini mcp add` fails.
Add the server to a project settings file, `.gemini/settings.json`:

```json
{
  "mcpServers": {
    "icudrip": { "httpUrl": "https://icudrip.com/api/mcp", "timeout": 30000 }
  }
}
```

Use `httpUrl`.
Google's CLI page lists a plain `url` as an SSE endpoint, and this endpoint does not provide SSE.
You can also run `gemini mcp add --transport http icudrip https://icudrip.com/api/mcp`.
Its default scope is the project.
The Gemini CLI 0.67.0 wrote `url` with `"type": "http"` for this command, which Google's page does not document.
Run `gemini mcp list` or `/mcp` to see the connection status and the tools.
Keep tool confirmation on.
Do not set `trust` to `true` for normal use.
Google's Gemini CLI page states that the Antigravity CLI replaced the Gemini CLI for unpaid tier and Google One users on June 18th, 2026.
On 2026-12-11, the Gemini CLI sign-in with a personal Google Account failed with "This client is no longer supported for Gemini Code Assist for individuals".

### Gemini API

The Interactions API accepts a remote MCP server as a tool:

```python
tools=[{"type": "mcp_server", "name": "icudrip", "url": "https://icudrip.com/api/mcp"}]
```

Use `allowed_tools` to limit the tools that the model can call.
The API supports only Streamable HTTP servers.
The Interactions API limitations state that Gemini 3 models do not support remote MCP yet.
This connection is NOT VERIFIED with a real API call.

### Gemini app custom apps

1. Open gemini.google.com on a computer.
2. Click Settings, then Connected Apps.
3. Under Custom apps, click Add a custom app.
4. Enter the MCP endpoint above, click Next, and follow the instructions.

The account owner must be 18 or over, be in the US, use a personal Google Account, use English, and have History on.
Work and school accounts cannot add custom apps.
Google's pages describe Dynamic Client Registration or manually entered OAuth client credentials.
The Gemini app OAuth guide states that the app currently requires a `registration_endpoint` in the discovery JSON.
This endpoint has no authentication and no OAuth discovery document.
Thus, the Gemini app probably cannot connect to this endpoint without OAuth.
A connection from the Gemini app to this endpoint is NOT VERIFIED.

### Gemini Enterprise and Gemini Team

An administrator adds the server.
In Gemini Enterprise, open the app in the Google Cloud console and add a Custom MCP Server data store.
Select No authentication and enter the endpoint.
Then enable the three tools, because no tools are enabled by default.
Gemini Enterprise skips the user confirmation for tools with the `readOnlyHint` annotation.
All three ICU Drip tools have this annotation.
Gemini Enterprise requires HTTPS with a certificate from a publicly trusted certificate authority.
In Gemini Team, open the Gemini admin console, click Library, then Connectors, then Add MCP Server.
Select None for authentication.
Gemini Team requires a public HTTPS endpoint.
A connection from Gemini Enterprise or Gemini Team to this endpoint is NOT VERIFIED.

## Test example

Use fictional values only.

Example: Find the ICU Drip norepinephrine calculator and reference.
The expected first search result ID is `levophed`.
Example: Calculate 0.1 mcg/kg/min for a fictional 70 kg example at 80 mcg/mL.
The expected arithmetic result is 5.25 mL/hr.

## Public listing and privacy

A custom connection does not create a public listing in any Gemini product.
The existing website privacy policy describes an offline application and needs a separate online integration disclosure before public submission.
Hosting services receive network metadata even though this handler does not deliberately store tool inputs.
Confirm hosting retention and support arrangements before publishing those disclosures.
The author's public identity and employment details must remain private.
Do not submit an unsupported clinical reliability claim.

## Sources

Google documentation read on 2026-12-11:

- https://antigravity.google/docs/mcp/
- https://antigravity.google/docs/cli/headless/
- https://geminicli.com/docs/tools/mcp-server/
- https://aistudio.google.com/docs/function-calling
- https://aistudio.google.com/docs/interactions-overview
- https://support.google.com/gemini/answer/17209137
- https://developers.google.com/connected-apps/mcp/server-optimization
- https://developers.google.com/connected-apps/mcp/oauth
- https://docs.cloud.google.com/gemini/enterprise/docs/connectors/custom-mcp-server/set-up-custom-mcp-server
- https://docs.cloud.google.com/gemini-enterprise/client/team/admin/custom-mcp-server

## Verification

Run `npm test` for the application tests and the MCP tests.
The Gemini MCP test sends approximate Gemini client requests.
It sends an `initialize` POST without an `Origin` header and a GET stream request that receives HTTP 405.
It also confirms that an undocumented browser origin stays rejected.
The Gemini CLI 0.67.0 connected to a local copy of this endpoint with `gemini mcp list`.
On 2026-12-11, the Antigravity CLI 1.5.29 used a workspace `.agents/mcp_config.json` entry for a vercel.app alias of this endpoint.
A free personal Google sign-in ran a headless `agy -p` prompt with the allow rule `mcp(icudrip/*)`.
The model called `search` and `calculate_infusion` with the fictional values in Test example.
It reported `levophed` and 5.25 mL/hr.
Connections from the Antigravity app and IDE, the Gemini app, the Gemini API, Gemini Enterprise, and Gemini Team remain separate checks.
