# MCP client setup — Taiwan Gov Data MCP

41 tools over stdio JSON-RPC. Build first:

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
