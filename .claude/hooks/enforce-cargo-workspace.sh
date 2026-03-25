#!/bin/bash
INPUT=$(cat)
COMMAND=$(echo "$INPUT" | jq -r '.tool_input.command')

# cargo lint / cargo clippy
if grep -qP 'cargo\s+(\+\S+\s+)?(lint|clippy)\b' <<<"$COMMAND"; then
  if grep -qP 'cargo\s+(\+\S+\s+)?(lint|clippy)\b.*\s-p\b' <<<"$COMMAND"; then
    echo "Blocked: cargo lint must run on whole workspace, not a single crate (-p)" >&2
    exit 2
  fi
fi

# cargo fmt
if grep -qP 'cargo\s+(\+\S+\s+)?fmt\b' <<<"$COMMAND"; then
  # Block plain "cargo fmt" without nightly — the correct command is:
  # cargo +nightly fmt -- --config imports_granularity='Item' && cargo fmt
  if ! grep -qP 'cargo\s+\+nightly\s+fmt' <<<"$COMMAND"; then
    echo "Blocked: use 'cargo +nightly fmt -- --config imports_granularity=Item && cargo fmt' for import sorting" >&2
    exit 2
  fi
fi

exit 0
