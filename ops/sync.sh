#!/usr/bin/env bash
# Sync a project to its GitHub remote and the Intel bare mirror.
#
# The canonical sync path is:
#   local working copy  --push-->  GitHub (private)  --mirror pull-->  Intel (~/mirrors)
#
# Usage:
#   ops/sync.sh                 push current branch to origin (main), then refresh Intel mirror
#   ops/sync.sh mirror          only refresh the Intel bare mirror for this project
#   ops/sync.sh dry-run         show what would be pushed without doing it
#
# Requirements:
#   - Project has a GitHub remote named `origin` (private, janestreetshiller/<project>)
#   - ssh intel-mac is reachable and has gh auth to github.com
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

PROJECT="$(basename "$ROOT")"
INTEL_DIR="mirrors"
MODE="${1:-push}"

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

case "$MODE" in
  dry-run)
    echo "[$PROJECT] would push '$BRANCH' to origin (repo: $REPO_NAME)"
    git status --porcelain
    ;;
  mirror)
    echo "[$PROJECT] refreshing Intel mirror..."
    ssh intel-mac "cd ~/$INTEL_DIR/$REPO_NAME.git && git remote update --prune"
    ;;
  *)
    echo "[$PROJECT] pushing '$BRANCH' to origin ($REPO_NAME)..."
    git push origin "$BRANCH"
    echo "[$PROJECT] refreshing Intel mirror..."
    ssh intel-mac "cd ~/$INTEL_DIR/$REPO_NAME.git && git remote update --prune"
    echo "[$PROJECT] sync complete."
    ;;
esac
