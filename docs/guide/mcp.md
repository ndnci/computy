# AI agents (MCP)

`computy-cli mcp` exposes the engine to AI agents over the
[Model Context Protocol](https://modelcontextprotocol.io). Both transports use the same Rust
engine. **Read-only by default**: agents receive no arbitrary shell, raw device writes or reboot
commands.

## Local stdio

```json
{
  "mcpServers": {
    "computy": {
      "command": "/absolute/path/to/computy-cli",
      "args": ["mcp"]
    }
  }
}
```

Add `--allow-diagnostics` to allow starting and cancelling bounded checks. Separately add
`--allow-history-write` for renaming, deletion, preferences and Windows result imports.
Unauthorized tools are omitted from discovery and rejected on direct invocation.

## Temporary HTTP access and an optional tunnel

```sh
computy-cli mcp --http --port 8765 --ttl 900 --token-file /private/path/computy.token

# Explicitly publish a temporary endpoint if cloudflared is already installed
computy-cli mcp --http --ttl 900 --cloudflare-tunnel
```

The server listens exclusively on **127.0.0.1**, generates a 256-bit token, writes it to a private
file (`0600` on Unix), validates each `Authorization: Bearer …` header, and expires after the
selected duration (60–3600 seconds). Tokens never appear in URLs. Browser origins are denied by
default; only exact HTTPS origins can be allowed with `--allow-origin`.

The tunnel forwards only the MCP port and sets the expected local Host header. It stops with the
server on normal shutdown or expiration. **Opening Computy never opens a tunnel automatically.**
The remote client uses the HTTPS URL printed by `cloudflared`, followed by `/mcp`, and sends the
token in its headers.

This mode targets MCP clients that support an explicit Bearer token. It does not provide an OAuth
server or universal compatibility with clients requiring OAuth.
[Cloudflare Quick Tunnels](https://developers.cloudflare.com/tunnel/get-started/quick-tunnels/)
are intended for development and temporary access; persistent deployments need a managed
configuration with access controls.

See [Security and agent access](../reference/security) for limits, permissions and revocation.
