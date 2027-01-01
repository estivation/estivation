# Installation

v0.1 has no installer. The current way to get estivation is a development checkout directly from git.

## Prerequisites

- A recent Rust toolchain with Cargo (the crates use edition 2024)
- An API key for a provider, or a local OpenAI-compatible server

## Clone and build

```bash
git clone https://github.com/estivation/estivation.git
cd estivation
cargo build
```

## Configuration

`estiv` reads its configuration from `~/.estivation/config/`. The expected files are:

- `config.toml`
- `providers.toml`
- `models.toml`
- `tools.toml`
- `gateway.toml`

Example files for all of them live in `.estivation.example/config/`. Copy them to `~/.estivation/config/`, drop the `.example` suffix, and adjust providers and models to your setup.

API keys are not stored in config files. In `providers.toml`, reference a keychain entry (`key = "keyring:..."`) or an environment variable (`key = "env:..."`). The example files show both forms.

## Run

```bash
cargo run -p estiv
```
