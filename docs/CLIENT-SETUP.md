# MCP client setup — Taiwan Gov Data MCP

42 tools over stdio JSON-RPC. Build first:

```bash
git clone https://github.com/thorughbred78ai-svg/taiwan-gov-data-mcp
cd taiwan-gov-data-mcp && cargo build --release
# binary: ./target/release/taiwan-gov-data-mcp
```

Replace `/absolute/path/to/taiwan-gov-data-mcp` below with your clone path.
Read-only tools run directly; **write tools require explicit confirmation**
in the client. Some tools need your own API keys or local companion
packages; missing data returns `cannot_judge`, never fabricated values.
Tool list and examples: [TOOL-EXAMPLES.md](TOOL-EXAMPLES.md).

## Claude Desktop

`claude_desktop_config.json`:

```json
{
  "mcpServers": {
    "taiwan-gov-data-mcp": {
      "command": "/absolute/path/to/taiwan-gov-data-mcp/target/release/taiwan-gov-data-mcp",
      "args": []
    }
  }
}
```

## Cursor

`~/.cursor/mcp.json` (or project `.cursor/mcp.json`):

```json
{
  "mcpServers": {
    "taiwan-gov-data-mcp": {
      "command": "/absolute/path/to/taiwan-gov-data-mcp/target/release/taiwan-gov-data-mcp",
      "args": []
    }
  }
}
```

## VS Code

`.vscode/mcp.json`:

```json
{
  "servers": {
    "taiwan-gov-data-mcp": {
      "type": "stdio",
      "command": "/absolute/path/to/taiwan-gov-data-mcp/target/release/taiwan-gov-data-mcp",
      "args": []
    }
  }
}
```

Also listed in the MCP Registry as
`io.github.thorughbred78ai-svg/taiwan-gov-data-mcp` and on crates.io as
`taiwan-gov-data-mcp`.

## Langflow (MCP client)

Langflow connects as an MCP client via its **MCP Tools** component.
Register this server first: **Settings -> MCP Servers -> Add MCP Server**,
choose **STDIO**, set **Name** `taiwan-gov-data`, **Command**
`taiwan-gov-data-mcp` (absolute path if Langflow cannot find it on PATH),
no arguments; add environment variables only if you use key-gated tools
(e.g. `CWA_API_KEY` with your own key — never share it). Save, then drag
the server from the **MCP** sidebar onto the canvas and enable **Tool
mode** to use it from an Agent. Leave the **Tool** field blank for all
42 tools, or pick one tool. Write tools still require explicit
confirmation. JSON alternative: paste
`{"mcpServers":{"taiwan-gov-data":{"command":"taiwan-gov-data-mcp"}}}`.
Custom Python components are in `../langflow/`.

## taiwan_procurement_check
Example: `{"category":"goods","amount_twd":6000000,"method":"open","gpa_annex":1,"gpa_subject_covered":true}` → tier + GPA verdict (screening aid, not legal advice; cannot_judge never means compliant).
