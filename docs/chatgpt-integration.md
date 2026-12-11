# ICU Drip ChatGPT integration

## Implemented connection

The MCP endpoint is `https://icudrip.com/api/mcp` after deployment.
It uses stateless Streamable HTTP and does not require authentication.
It provides three read-only tools:

- `search`: Find medication references and calculator pages.
- `fetch`: Return a reference summary and source links for a known reference ID.
- `calculate_infusion`: Convert an explicitly supplied prescribed dose and final concentration to mL/hr.

The arithmetic tool does not select a medication dose or validate a clinical prescription.
It requires matching mass or activity units.
It requires weight only for a weight-based dose.
Do not send patient identifiers, clinical histories, or other protected health information.

## Connect and test

1. Deploy the website with its Node dependencies.
2. Open ChatGPT settings and enable developer mode if available for your account or workspace.
3. Create a custom MCP connection with the endpoint above and no authentication.
4. Test medication lookup and an arithmetic example with fictional values.
5. Confirm the input values, result units, and source links in ChatGPT.

Example: Find the ICU Drip norepinephrine calculator and reference.
Example: Calculate 0.1 mcg/kg/min for a fictional 70 kg example at 80 mcg/mL.
The expected arithmetic result is 5.25 mL/hr.

## Public directory and search

A custom connection does not create a public directory listing or improve search ranking by itself.
Public distribution requires OpenAI review, developer verification, a support contact, and an accurate privacy policy.
The existing website privacy policy describes an offline application and needs a separate online integration disclosure before public submission.
Hosting services receive network metadata even though this handler does not deliberately store tool inputs.
Confirm hosting retention and support arrangements before publishing those disclosures.
The author's public identity and employment details must remain private.
Do not submit an unsupported clinical reliability claim.

Official documentation:

- https://developers.openai.com/plugins/build/mcp-server
- https://developers.openai.com/plugins/plugin-guidelines

## Verification

Run `npm test` for the application tests and the real MCP client integration test.
The MCP test covers initialization, tool discovery, reference lookup, arithmetic, input rejection, and origin rejection.
Connection in the actual ChatGPT interface and OpenAI directory approval remain separate checks.
