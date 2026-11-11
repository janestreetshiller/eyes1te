#!/usr/bin/env bash
# Sync a project to its GitHub remote.
#
# The canonical sync path is:
#   local working copy  --push-->  GitHub (private)
#
# The optional bare mirror on the Omarchy host (intel-mac, reached over
# Tailscale SSH) is refreshed only when explicitly requested. That host
# needs interactive authentication, so a push to GitHub must not depend on
# it and a mirror failure must not undo a successful push.
#
# Usage:
#   ops/sync.sh                 push current branch to origin (main)
#   ops/sync.sh --mirror        push to origin, then refresh the Omarchy mirror
#   ops/sync.sh mirror          only refresh the Omarchy bare mirror
#   ops/sync.sh dry-run         show what would be pushed without doing it
#
# Requirements:
#   - Project has a GitHub remote named `origin` (private, janestreetshiller/<project>)
#   - `mirror` modes also need ssh access to intel-mac
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROJECT="$(basename "$ROOT")"
INTEL_DIR="mirrors"
MODE="${1:-push}"
WITH_MIRROR=0
if [[ "$MODE" == "--mirror" ]]; then
  MODE="push"
  WITH_MIRROR=1
fi

# Derive GitHub repo name from the remote, tolerate URL forms:
#   https://github.com/USER/REPO.git
#   git@github.com:USER/REPO.git
REMOTE_URL="$(git remote get-url origin 2>/dev/null || true)"
if [[ -z "$REMOTE_URL" ]]; then
  echo "[$PROJECT] no 'origin' remote — run: gh repo create $PROJECT --private --source . --remote origin --push"
  exit 1
fi
REPO_NAME="$(echo "$REMOTE_URL" | sed -E 's#(https://github.com/|git@github.com:)[^/]+/([^/.]+)(\.git)?#\2#')"
BRANCH="$(git rev-parse --abbrev-ref HEAD)"

refresh_mirror() {
  echo "[$PROJECT] refreshing Omarchy mirror on intel-mac..."
  if ! ssh intel-mac "cd ~/$INTEL_DIR/$REPO_NAME.git && git remote update --prune"; then
    echo "[$PROJECT] error: mirror refresh failed on intel-mac" >&2
    return 1
  fi
}

case "$MODE" in
  dry-run)
    echo "[$PROJECT] would push '$BRANCH' to origin (repo: $REPO_NAME)"
    git status --porcelain
    ;;
  mirror)
    refresh_mirror
    ;;
  *)
    echo "[$PROJECT] pushing '$BRANCH' to origin ($REPO_NAME)..."
    git push origin "$BRANCH"
    if [[ "$WITH_MIRROR" -eq 1 ]]; then
      refresh_mirror ||
        echo "[$PROJECT] warning: mirror refresh failed; the GitHub push is unaffected" >&2
    fi
    echo "[$PROJECT] sync complete."
    ;;
esac
