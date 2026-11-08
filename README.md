# provider-tui

Native Rust fullscreen TUI for testing OpenAI-compatible providers.

## Install

cargo install --path .

## Run

provider-tui

Use `--help` for all flags. Existing `~/.provider_tui.json` files are supported.

## Keys

- Up/Down: navigate
- Space: select provider
- Enter: run or open details
- PageUp/PageDown: scroll Details and Summary
- a/e/d: add, edit or delete provider
- Esc: back
- r: rerun results
- q or Ctrl+C: quit

## Security

API keys are masked in the UI. No key is embedded in the binary. Use `PROVIDER_API_KEY` for a direct CLI provider. HTTP 401 means the provider rejected the key; edit it in the provider screen.
