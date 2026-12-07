0.6.0 - 7 Dec 2026
===================
- feat: `Ctrl+g` or the ✨ fills the request with AI through a command like `claude -p`, set in `[ai]`
- feat: `{{uuid}}`, `{{uuidv7}}`, `{{shortId}}` and `{{now}}` in a request are filled on every send
- feat: A start screen greets you when wireman opens
- fix: Invalid JSON errors say what is wrong

0.5.0 - 6 Dec 2026
===================
- feat: Emacs keybindings with `[keybindings] mode = "emacs"`
- feat: A throbber and the request time while waiting for a response
- feat: Server streams show every message and follow new ones as they arrive
- feat: `M` shows the response headers and trailers
- feat: `F2` shows the comments of a service or method and the fields of its request and response
- feat: gRPC errors read as `Unimplemented: unknown service ...`
- feat: Copying and saving are confirmed in the footer
- feat: The help is grouped and scrollable
- feat: The top bar shows the pages as steps (Methods, Headers, Call), with optional powerline arrows
- feat: Custom skins only need the settings they change
- feat: `Ctrl+n`/`Ctrl+p` navigate lists, `Esc` goes back a page and `u` undoes a reset
- fix: Reset is now `Ctrl+t` instead of `Ctrl+q`
- fix: Server reflection uses the TLS settings
- chore: wireman builds on [luna-grpc](https://github.com/preiter93/luna-grpc) instead of wireman-core

0.4.0 - 28 Nov 2026
===================
- feat: `wireman call` sends one request without the TUI and prints the response as JSON
- feat: `wireman mcp` lets AI agents like Claude Code list, describe and call your gRPC methods, also via server reflection
- feat: `Alt+y` copies the current request as a shareable `wireman call` command
- feat: Install with Nix: `nix profile install github:preiter93/wireman`
- feat: Custom proto options like `google.api.http` are kept, also over server reflection
- fix: Request templates fill map fields
- fix: The request history is only readable by the user and doesn't save the authentication header unless `unsafe_save_auth_header` is set
- chore: Update dependencies

0.3.9 - 22 Nov 2026
===================
- fix: A missing custom TLS certificate no longer crashes wireman, the error is shown in the response
- fix: Saving the config in the app applies the new TLS settings, and the reflection dialog can be closed again afterwards
- fix: History no longer saves an empty authentication as `""`
- fix: Errors in the middle of a stream are shown like all other call errors
- feat: Update edtui: Supports Ctrl-h to delete the previous character in insert mode
- chore: Update dependencies

0.3.8 - 18 Jul 2026
===================
- feat: Update edtui: Supports find/till and paste before

0.3.7 - 18 Jul 2026
===================
- feat: Support client-side and bidirectional streaming (send messages with `Enter`, finish with `Ctrl+d`)
- feat: Update edtui: Supports dot-repeat and more vim-like keybindings

0.3.5 - 14 Jan 2026
===================
- feat: Add mouse scrolling support

0.3.4 - 11 Jan 2026
===================
- fix: Fix split pane keymapping

0.3.3 - 11 Jan 2026
===================
- feat: Toggle main pane split with `alt-s`

0.3.2 - 11 Jan 2026
===================
- feat: Make border type configurable
- fix: Service selection panicked on mouse click in some cases
- feat: Make title boldness configurable

0.3.1 - 11 Jan 2026
===================
- fix: Escape key now correctly exits visual mode after mouse selection

0.3.0 - 11 Jan 2026
===================
- feat: Add mouse navigation support

0.2.14 - 10 Jan 2026
===================
- feat: Improve UI of `wireman init`

0.2.13 - 10 Jan 2026
===================
- feat: Open system editor with `ctrl+e` to edit e.g. with nvim

0.2.12 - 08 Jan 2026
===================
- feat: Show selected service and method in TUI
- feat: Show absolute line numbers in editor

0.2.11 - 27 Dec 2025
===================
- deps: Bump ratatui version to 0.30

0.2.10 - 08 Oct 2025
===================
- feat: Support v1alpha server reflection
- fix: Show correct wireman version with `--version`

0.2.9 - 04 Oct 2025
===================
- feat: Support bracketed paste (ctrl+y or cmd+y). See https://github.com/preiter93/wireman/issues/31

0.2.8 - 15 Aug 2025
===================
- feat: show history tabs on headers page
- ui: style help dialog with rounded borders

0.2.7 - 26 Mar 2025
===================
- feat: Wayland clipboard compatibility (@ChausseBenjamin)
- feat: Add keymapping to yank request/response

0.2.6 - 21 Jan 2025
===================
- feat: Add `--config` flag to allow user specifying a custom config. This is helpful if you have different projects. You could define a config value in each project.
- feat: Add `--local-protos` flag to use local protos instead of the values from the config map.

0.2.5 - 11 Jan 2025
===================
- fix: Do not allow unselect fully on headers page
- refac: Use once instead of once_cell for clibpboard
- chore: Update README
- chore: Update dependencies

0.2.4 - 01 Jan 2025
===================
- Complete UI rework

0.2.3 - 24 Dec 2024
===================
- Server side Streaming

0.2.2 - 23 Dec 2024
===================
- Switch auth headers with L/H
- Allow color parameters in skin configuration
- Support inline editing of config file
- Add a placeholder text if there are no proto services

0.2.1 - 23 Nov 2024
===================
- Add a setup cli

0.2.0 - 21 Okt 2024
===================
- Bump ratatui version (v0.29)

0.1.5 - 07 Sep 2024
===================
- Resize request and response windows with `+`/`-`

0.1.4 - 07 Sep 2024
===================
- Bump edtui to v0.8: Supports line wrapping
- Change default theme background color

0.1.3 - 15 Sep 2024
===================
- Support server reflection. Type ctrl+r on the selection page.
- Display search query in editor status line
