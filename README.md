ESTIVATION_LOGO

# estivation

Local-first, privacy-first minimal agent harness, written in Rust. The CLI binary is `estiv`.

## Status

This is v0.1, an early development snapshot.

estivation is built in public as a learn-with-me project. This repository documents the beginning of my harness engineering work. The long-term vision is an always-on daemon with a local model tier, a privacy gate in front of cloud providers, and delegation to external coding agents. The current code covers a small part of that: a terminal UI that sends prompts to a configured model and runs tool calls behind an interactive permission prompt.

## What works in v0.1

- Inline terminal UI with a status line (model, thinking effort, gateway mode)
- Tool calls with an interactive permission dialog: `list_directory` and `read_file`
- Multi-turn sessions, held in memory for the running process
- TOML configuration for providers, models, and tools, with examples in `.estivation.example/`
- API keys via OS keychain or environment variable, referenced from `providers.toml` instead of stored in config files

## Known limitations

v0.1 is explicitly incomplete. These parts are missing or unfinished:

- Privacy gate: not implemented. Prompts go to the configured provider unchanged; the censoring pass in the gateway is a stub.
- Streaming: not implemented. Responses are printed once complete instead of token by token.
- Session logging: not finished. Sessions live in memory only, nothing is persisted to disk.
- Error handling: partial. Some failures surface as generic messages or abort the current turn.
- Slash commands are not supported, and "allow always" currently behaves like "allow once".

## Docs

- [Installation](docs/INSTALL.md): dev setup from git, no installer yet
- [AI usage](docs/AI_usage.md): models and tools used to build this project

## License

MIT OR Apache-2.0, as declared in `Cargo.toml`. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE); attribution notices live in [NOTICE](NOTICE).
