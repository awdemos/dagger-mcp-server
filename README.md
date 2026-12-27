# Dagger MCP Server

<!-- product-intro-video -->
<a href="https://github.com/awdemos/dagger-mcp-server/releases/download/intro-video/awdemos-dagger-mcp-server-intro.mp4?v=3"><img src="https://github.com/awdemos/dagger-mcp-server/releases/download/intro-video/awdemos-dagger-mcp-server-preview.gif?v=3" alt="Dagger MCP Server intro video preview (click for full video with sound)" width="100%"></a>

<p align="center"><a href="https://github.com/awdemos/dagger-mcp-server/releases/download/intro-video/awdemos-dagger-mcp-server-intro.mp4?v=3">Watch or download the intro video with sound (MP4)</a> | <a href="https://github.com/awdemos/dagger-mcp-server/releases/download/intro-video/awdemos-dagger-mcp-server-poster.jpg?v=3">Poster image</a></p>
<!-- /product-intro-video -->


A small Rust program that acts as an MCP (Model Context Protocol) server, so AI coding assistants can call Dagger CI/CD operations as tools. It is a single binary built on the `rmcp` library and talks to MCP clients over stdin/stdout.

The crate is at version 0.1.0 and is early-stage.

## What it does

MCP is a protocol that lets an AI client discover and call "tools" exposed by a separate program. This server bridges that protocol to Dagger, a container-based CI/CD engine driven from code. In Dagger terms, a module is a directory of pipeline functions that you call by name.

You do not need to write any extra code to use it: build the binary, point your MCP client's command field at it, and the tools below become available to the assistant.

## Tools Provided

| Tool | Description |
|------|-------------|
| `dagger_version` | Get the installed Dagger version |
| `dagger_call` | Run a Dagger function from a module |
| `dagger_functions` | List all functions in a Dagger module |
| `dagger_build` | Build a container image using Dagger |
| `dagger_query` | Execute a Dagger GraphQL query |
| `dagger_shell` | Run dagger shell with a command |
| `dagger_init` | Initialize a new Dagger module |
| `dagger_go` | Run Dagger with a Go module |

For the exact arguments each tool accepts, read `src/main.rs`, which is the only source file in the crate and the authoritative reference.

## Prerequisites

- [Dagger CLI](https://docs.dagger.io/install) installed, with the `dagger` executable reachable on `PATH`. Confirm with `dagger version` before configuring any MCP client.
- A Rust toolchain. The crate uses edition 2021, so a recent stable release is expected.

## Installation

```bash
git clone https://github.com/awdemos/dagger-mcp-server.git
cd dagger-mcp-server
cargo install --path .
```

`cargo install` places the `dagger-mcp-server` binary in your cargo bin directory (usually `~/.cargo/bin`). If that directory is not on the `PATH` used by your MCP client, reference the absolute path to the binary in the client config instead.

Note: the `repository` field in `Cargo.toml` still points at a placeholder URL. It does not affect building or running locally.

## Usage with MCP Clients

### OpenCode

Add to `~/.config/opencode/opencode.json`:

```json
{
  "mcpServers": {
    "dagger": {
      "type": "local",
      "command": ["dagger-mcp-server"],
      "enabled": true
    }
  }
}
```

### Claude Desktop

Add to the Claude Desktop config:

```json
{
  "mcpServers": {
    "dagger": {
      "command": "dagger-mcp-server"
    }
  }
}
```

### Cursor

Add to the Cursor MCP settings:

```json
{
  "mcpServers": {
    "dagger": {
      "command": "dagger-mcp-server"
    }
  }
}
```

## Example Usage

Sample prompts, once the server is registered:

```
"What version of Dagger is installed?"

"Show me the available functions in ./my-dagger-module"

"Run the 'build' function in the ./ci module"

"Build using the 'container' function and push to ghcr.io/myorg/myapp:v1"
```

What the assistant can actually do depends on the tools registered in `src/main.rs`.

## Development

```bash
# Build
cargo build

# Run locally (stdio mode: reads requests on stdin, writes responses on stdout)
cargo run

# Check that Dagger itself works
dagger version
```

## License

MIT. See `LICENSE`.
