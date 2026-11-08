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

## Summary

Summary groups every tested model under its provider. Provider headers show the total model count, completed and failed checks, average TPS, and the best model with its TPS. Model rows show status, TTFT, generation time, token and reasoning counts, TPS, and relative speed. Successful models are ordered by descending TPS; colors distinguish provider groups and result statuses.

Use Up/Down to select a model and PageUp/PageDown to scroll through all provider groups. Enter opens the selected result, including error details.

## Reduced motion

Running rows use a spinner driven by the existing 100 ms UI tick. Set the `PROVIDER_TUI_REDUCED_MOTION` environment variable to `1` before starting `provider-tui` to replace the spinner with a static `●`. Summary rows and keyboard navigation remain static.

## Security

API keys are masked in the UI. No key is embedded in the binary. Use `PROVIDER_API_KEY` for a direct CLI provider. HTTP 401 means the provider rejected the key; edit it in the provider screen.
