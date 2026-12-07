<h1 align="center">WireMan</h1>

<div align="center">
    
[![Crate IO](https://img.shields.io/crates/v/wireman?logo=rust&style=flat-square&logoColor=E05D44&color=E05D44)](https://crates.io/crates/wireman) [![Continuous Integration](https://github.com/preiter93/wireman/actions/workflows/ci.yml/badge.svg)](https://github.com/preiter93/wireman/actions/workflows/ci.yml) [![Deps Status](https://deps.rs/repo/github/preiter93/wireman/status.svg?path=wireman&style=flat-square)](https://deps.rs/repo/github/preiter93/wireman?path=wireman) ![Crates.io MSRV](https://img.shields.io/crates/msrv/wireman)
 [![License](https://img.shields.io/crates/l/wireman?style=flat-square&color=09bd66)](./LICENSE)

</div>

## What is WireMan?

WireMan is a terminal-based gRPC client with a user-friendly interface. It reads `.proto` files from a config file and keeps a history of requests.
WireMan is an ideal choice for developers testing gRPC endpoints directly from the terminal.

## Table of Contents

- [Demo](#demo)
- [Quick Start](#quick-start)
- [Usage](#usage)
- [Navigation & Controls](#navigation--controls)
- [Advanced Features](#advanced-features)
- [Neovim Integration](#neovim-integration)
- [AI Integration](#ai-integration)
- [Troubleshooting](#troubleshooting)
- [Features](#features)

## Demo

![](https://raw.githubusercontent.com/preiter93/wireman/main/example/tape/demo.gif?raw=true)

## Quick Start

If you prefer a quick overview, you can check out the official [website](https://preiter93.github.io/wireman).

Or follow the guide below.

### Prerequisites

- Rust: [Minimum required Rust version is 1.70] ([Installation Guide](https://www.rust-lang.org/tools/install))

### Installation

#### Install with cargo

```
cargo install wireman
```

#### Install with brew

```
brew install preiter93/wireman/wireman
```

#### Install with Nix

```
nix profile install github:preiter93/wireman
```

Or do: `nix run github:preiter93/wireman`.

#### Install with X-CMD

```
x install wireman
```

#### Download Binary

You can download the latest wireman binary from the [releases page](https://github.com/preiter93/wireman/releases).

#### Install manually

1. Clone the repository:

    ```bash
    git clone https://github.com/preiter93/wireman.git
    ```

2. Build in release mode:

    ```bash
    cd wireman
    cargo build --release
    ```

3. Copy the binary to your PATH, e.g.:

    ```bash
    cp target/release/wireman /usr/local/bin
    ```
    
    Alternatively, you can create an alias to the binary in your `.bashrc` or `.zshrc` file:

    ```bash
    echo "alias wireman='CURRENT_DIRECTORY/target/release/wireman'" >> ~/.zshrc
    ```

### Setup & Configuration

1. Set the `WIREMAN_CONFIG_DIR` environment variable to specify the directory where your configuration file will be located:

    ```bash
    export WIREMAN_CONFIG_DIR=~/.config/wireman
    ```

    This step is **optional**. By default, wireman will be installed to `~/.config/wireman`.

2. Follow the setup steps:

    ```bash
    wireman init
    ```

3. The previous step creates a `wireman.toml` file in your configuration directory. Here's an example configuration:

    ```toml
    includes = [
        '$HOME/my-project/services',
        '$HOME/my-project/protos'
    ]

    files = [
        'order/api.proto',
        'price/api.proto'
    ]

    [server]
    default_address = "http://localhost:50051"
    default_auth_header = "Bearer $(getToken.sh)"

    [history]
    directory = "$WIREMAN_CONFIG_DIR/history"  # Optional. Defaults to $WIREMAN_CONFIG_DIR/history.
    autosave = true                            # Optional. Autosaves history on request. Defaults to true.
    disabled = false                           # Optional. History is enabled by default.
    unsafe_save_auth_header = false            # Optional. Saves pasted tokens to the history. Defaults to false.

    [logging]
    directory = "$WIREMAN_CONFIG_DIR"          # Optional. Defaults to $WIREMAN_CONFIG_DIR.
    level = "Debug"                            # Optional. Defaults to Debug.

    # [ui]
    # skin = "$WIREMAN_CONFIG_DIR/skins/dracula.toml"  # Optional. Set a UI theme.

    [keybindings]
    mode = "vim"                               # Optional. "vim" or "emacs". Defaults to vim.

    # [ai]
    # command = "claude -p"                    # Optional. Fills requests with AI, see AI Integration.
    # instructions = "Use UUIDv7 for ids."     # Optional. Sent with every prompt.
    # timeout = 30                             # Optional. Seconds to wait for the AI. Defaults to 30.
    ```

    Replace with the appropriate values for your project.

4. At last, you can now verify the setup configuration:

    ```bash
    wireman check 
    ```

## Usage

1. After adding the protos in the config, start `wireman`. Key mappings are shown in the footer, press `?` for extended help and `Ctrl+c` to quit.

2. The first page lists your grpc services and their methods. Navigate with `j`/`k` or `Ctrl+n`/`Ctrl+p`, select with `Enter`, then click `Tab`. Press `F2` on any page to see the comments of a service or method from the `.proto`, and the fields of its request and response.

3. The second page is the message screen. Edit your request message and format it with `Ctrl+f`. The editor is vim-inspired, see [edtui](https://github.com/preiter93/edtui).

4. The third page is the config screen where you can edit the address or metadata. The bearer token can come from a script in your PATH, for example `$(getToken.sh)` (without the word 'Bearer', it is added automatically). Add headers with `Ctrl+a` and delete them with `Ctrl+d`.

5. Back on the request page, click Enter to send the request and Esc to cancel it. Otherwise Esc goes back a page. Save it with `Ctrl+s` in one of the spots 1 to 5, and restore the default with `Ctrl+t`. Copy the request or response with `Y`, as a gRPCurl command with `Ctrl+y`, or as a shareable `wireman call` command with `Alt+y`. On the response, `M` switches to its headers and trailers.

### Command Line Flags

#### Commands
- **`check`**  
  Runs a health check and displays configuration details.
  
- **`init`**  
  Sets up wireman by creating a default configuration file.

- **`call <METHOD>`**  
  Sends one request without opening the TUI. It uses the protos, default address, authentication header and TLS settings from the configuration.
  ```
  wireman call proto.Greeter.SayHello -a 'http://localhost:50051' -d '{"name": "wireman"}'
  ```
- **`mcp`**  
  Runs an MCP server on stdin and stdout, so AI agents can list, describe and call your gRPC methods. See [AI Integration](#ai-integration).

#### Options
- **`-c, --config <CONFIG>`**  
  Specifies an optional path to a configuration file. If not provided, wireman uses the default configuration path.

- **`-l, --local-protos`**  
  Uses local protobuf files instead of the files and includes from the configuration file.

## Navigation & Controls

- **Vim-style navigation**: Navigate with vim-style keybindings, the arrow keys, or `Ctrl+n`/`Ctrl+p` in lists. Hit `?` to see what's available.
- **Emacs keybindings**: Set `mode = "emacs"` in the `[keybindings]` section to edit with emacs keys. Shortcuts then move to keys like `Alt+Enter` to send, `Ctrl+x` to save and `F1` for help.
- **Mouse & system editor**: Wireman can also be operated with the mouse. And you can open your system editor with `Ctrl+e`.

## Advanced Features

### Server Reflection

To activate reflection mode, press `Ctrl+r` on the selection tab, enter the host and optinally the authentication headers and press `Enter`. To switch back press `Ctrl+r` again.

[See it in action](https://raw.githubusercontent.com/preiter93/wireman/main/example/tape/reflection.gif?raw=true)

### Streaming

Wireman supports all four gRPC method types and detects the type automatically from the `.proto` definition. For server-side streaming, each response message is rendered as it arrives.

For client-side and bidirectional streaming, edit the request message and press `Enter` to send it, then edit and press `Enter` again for the next one. Press `Ctrl+d` to finish sending or `Esc` to cancel. Bidirectional responses are rendered live as they arrive, the client-side response once you finish with `Ctrl+d`.

### Placeholders

Use `{{uuid}}`, `{{uuidv7}}`, `{{shortId}}` or `{{now}}` in a request, like `{"id": "{{uuidv7}}"}`. They are replaced with fresh values on every send, also in `wireman call` and when copying as gRPCurl.

### External System Editor

To edito text you can use your system's default editor (e.g., `export EDITOR=nvim`). When you're in normal mode on any input field, press `Ctrl+e` to open it in an external editor.

This feature was introduced in v0.2.13.

### Edit Configuration In-App

You can manage your configuration directly within the app. On the services page, press `Ctrl+e` to edit the configuration and save your changes with `Ctrl+s`or exit with `Esc`.

### Custom Skins

In the `wireman.toml` file config define you custom skin config:

```toml
[ui]
skin = "path_to_file/custom_skin.toml"
```
    
A custom skin only needs the settings it changes, everything else comes from the default skin. For example, to use powerline arrows in the top bar (needs a Nerd Font):

```toml
[navbar]
powerline = true
```

For a collection of pre-made themes, check out the [Wireman themes repository](https://github.com/preiter93/wireman/tree/main/wireman-theme/assets).

### Request History

Requests are saved as JSON files in the history directory. With `autosave` on (default), every send request is saved automatically.

The authentication header is only saved when it is a command like `Bearer $(getToken.sh)`. It is not saved automatically to not by accident store secrets. To save everything anyway, set `unsafe_save_auth_header = true` in the `[history]` section of the config.

## Neovim Integration

Use Wireman in nvim with a floating terminal via [wireman.nvim](https://github.com/preiter93/wireman.nvim).

## AI Integration

### Fill Requests with AI

Configure AI:

```toml
[ai]
command = "claude -p"   # or "ollama run llama3"
instructions = "Use UUIDv7 for ids."
```
and press `Ctrl+g` (emacs: `Alt+g`) on the request page to let AI generate your request.

It gets the request's schema and your prompt (not your auth headers). Add the [wireman MCP](#mcp) to let the AI look up real data, e.g. `claude -p --allowedTools mcp__wireman__call_method`.

### MCP

`wireman mcp` lets AI agents like Claude Code list, describe and call your gRPC methods through the [Model Context Protocol](https://modelcontextprotocol.io):
```
claude mcp add --scope user wireman -- wireman mcp
```

## Troubleshooting

Wireman logs important information and errors to assist in troubleshooting. By default, logs are stored in `$WIREMAN_CONFIG_DIR/wireman.log`.Make sure to check this log file if you encounter any unexpected behavior or errors while using the application.

If you are unable to resolve the issue on your own or need further assistance, please don't hesitate to [open an issue](https://github.com/preiter93/wireman/issues).

[Deps.rs Badge]: https://deps.rs/repo/github/preiter93/wireman/status.svg?path=wireman&style=flat-square
