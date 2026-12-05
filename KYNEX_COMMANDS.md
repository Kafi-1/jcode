# Kynex CLI guide

Kynex is the Kafi-1 fork of jcode. The intended command is `kcode`. The project keeps the upstream-compatible `jcode` binary target while the Termux ARM32 build is being validated.

## Quick start

```sh
kcode --help
kcode --version
kcode
kcode "Inspect this project and explain its architecture"
kcode run "Fix the failing tests"
```

The interactive terminal UI is the default. `run` sends one prompt and exits, which is useful for scripts and mobile terminal sessions.

## Providers and API keys

List built-in provider integrations:

```sh
kcode provider list
kcode provider current
kcode auth status
```

Sign in to a built-in provider (OAuth/API-key support depends on provider):

```sh
kcode login
kcode login openrouter
kcode login gemini
kcode login openai-api
```

Add an OpenAI-compatible endpoint. Prefer stdin for API keys so the secret is not stored in shell history:

```sh
read -rsp "API key: " API_KEY; printf '\\n'
printf '%s' "$API_KEY" | kcode provider add my-api \\
  --base-url https://api.example.com/v1 \\
  --model your-model-id \\
  --api-key-stdin \\
  --model-catalog \\
  --set-default
unset API_KEY
```

For a local endpoint that needs no authentication, use `--no-api-key`. Provider profiles are stored in the Kynex/Jcode config directory; secret values are written to a private env file rather than the TOML profile.

List models available to the selected provider:

```sh
kcode model list
kcode model list --json
kcode --provider openrouter model list --verbose
kcode --provider-profile my-api --model your-model-id run "Hello"
```

Model availability depends on the provider account, API key, and provider's live catalog. A model name in a catalog is not a guarantee that the account can use it.

## API bridge

The binary includes the local harness API bridge for SDK clients:

```sh
kcode api-bridge
kcode api-bridge --stdio
```

The bridge is a local Unix-socket interface, not a public hosted API. Do not expose its socket to untrusted users.

## System instructions

Manage the effective base system prompt from the terminal:

```sh
kcode system show
kcode system path
kcode system init
kcode system init --project
```

`init` refuses to overwrite an existing prompt unless you pass `--force`. System prompt files are already supported:

- Project replacement prompt: `.jcode/system-prompt.md`
- Global replacement prompt: `~/.jcode/system-prompt.md`
- Project additive overlay: `.jcode/prompt-overlay.md`
- Global additive overlay: `~/.jcode/prompt-overlay.md`
- Project/global agent guidance: `AGENTS.md` files

The project prompt replaces the built-in base prompt. Project settings take precedence over global settings. Use a prompt overlay when you want to add guidance without replacing Kynex's built-in instructions.

Example project prompt:

```sh
mkdir -p .jcode
cat > .jcode/prompt-overlay.md <<'PROMPT'
# Project rules
- Prefer small, focused changes.
- Run relevant tests after editing.
- Explain any command that may delete or overwrite user data.
PROMPT
```

## Termux ARM32

The intended target for 32-bit Termux is Android ARMv7 (`armv7-linux-androideabi`), not Linux ARMHF and not Android ARM64. The build is still experimental until GitHub Actions succeeds and the binary is tested on a real Termux device.

See [KYNEX_TERMUX.md](KYNEX_TERMUX.md) for build and installation status.

## Important

Kynex runs locally as a CLI/agent harness. Model inference is performed by the configured remote provider API or compatible local model server; the phone does not need to run a large LLM itself. API usage may incur provider charges.
