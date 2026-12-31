#!/usr/bin/env bash
# Writes what changed in one contract since its last release, for the people who use its package. It is made
# of the messages of the commits that changed the YAML of the contract.
#
#   .github/changelog.sh lib               up to now, to see it before a release
#   .github/changelog.sh lib lib-v0.0.2    up to this release
set -euo pipefail

contract="$1"
end="${2:-HEAD}"
cd "$(git rev-parse --show-toplevel)"

last="$(git describe --tags --abbrev=0 --match "$contract-v[0-9]*" "$end^" 2> /dev/null || true)"
commits="$(git log --reverse --format=%H "${last:+$last..}$end" -- "contracts/$contract")"

# GitHub ends a line where the text does, so each paragraph becomes one line.
text_of() {
  git log -1 --format=%b "$1" | awk '
    function flush() { if (text != "") print "  " text; text = "" }
    /^(Assisted By|Co-Authored-By)/ { next }
    /^ *$/ { flush(); print ""; next }
    /^- / { flush() }
    { sub(/^ +/, ""); text = text (text == "" ? "" : " ") $0 }
    END { flush() }'
}

section() {
  local heading="$1" kind="$2" commit subject text
  for commit in $commits; do
    subject="$(git log -1 --format=%s "$commit")"
    [[ "$subject" =~ $kind ]] || continue
    if [ -n "$heading" ]; then
      printf '### %s\n\n' "$heading"
      heading=
    fi
    subject="${subject#*: }"
    printf -- '- %s\n' "${subject^}"
    text="$(text_of "$commit")"
    [ -z "$text" ] || printf '\n%s\n' "$text"
    echo
  done
}

section New '^feat: '
section Fixed '^fix: '
section Documentation '^docs: '
