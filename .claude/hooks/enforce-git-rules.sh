#!/bin/bash
INPUT=$(cat)
COMMAND=$(echo "$INPUT" | jq -r '.tool_input.command')

# Only check git commit commands
if ! grep -qP '(^|&&|;)\s*git\s+commit' <<<"$COMMAND"; then
  exit 0
fi

# Block Claude/Anthropic as co-author (human co-authors are fine)
if grep -qiP 'co-authored-by:.*\b(claude|anthropic)\b' <<<"$COMMAND"; then
  echo "Blocked: git commits must not list Claude/Anthropic as co-author" >&2
  exit 2
fi

exit 0
