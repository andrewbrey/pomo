#!/bin/bash
INPUT=$(cat)
COMMAND=$(echo "$INPUT" | jq -r '.tool_input.command')

# Only check commands before the first pipe
CMD="${COMMAND%%|*}"

# grep/rg → Grep tool
if grep -qP '(^|&&|;)\s*(grep|rg|egrep|fgrep)\b' <<<"$CMD"; then
  echo "Blocked: use the built-in Grep tool instead" >&2
  exit 2
fi

# cat/head/tail → Read tool
if grep -qP '(^|&&|;)\s*(cat|head|tail)\b' <<<"$CMD"; then
  echo "Blocked: use the built-in Read tool instead" >&2
  exit 2
fi

# sed/awk → Edit tool
if grep -qP '(^|&&|;)\s*(sed|awk)\b' <<<"$CMD"; then
  echo "Blocked: use the built-in Edit/Write tool instead" >&2
  exit 2
fi

# find/fd → Glob tool
if grep -qP '(^|&&|;)\s*(find|fd)\b' <<<"$CMD"; then
  echo "Blocked: use the built-in Glob tool instead" >&2
  exit 2
fi

# ls → Glob tool
if grep -qP '(^|&&|;)\s*ls\b' <<<"$CMD"; then
  echo "Blocked: use the built-in Glob tool instead" >&2
  exit 2
fi

exit 0
