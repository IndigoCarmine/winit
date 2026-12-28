#!/usr/bin/env bash
# Sync this fork with upstream rust-windowing/winit (v0.30.x maintenance line).
#
# This fork = upstream v0.30.x + our own patches (e.g. native Wayland DnD).
# We rebase our patches on top of the latest upstream v0.30.x so history stays
# linear: "upstream release + our patches on top".
#
# NOTE: only the v0.30.x branch is compatible. Upstream `master` is the
# 0.31+ rearchitecture (winit-core / workspace split) and must NOT be merged.
set -euo pipefail

UPSTREAM_URL="https://github.com/rust-windowing/winit.git"
UPSTREAM_BRANCH="v0.30.x"
# Branch that carries our patches (override: FORK_BRANCH=... ./scripts/sync-upstream.sh)
FORK_BRANCH="${FORK_BRANCH:-$(git rev-parse --abbrev-ref HEAD)}"

# 1. Ensure the upstream remote exists and points at the right place.
if git remote get-url upstream >/dev/null 2>&1; then
  git remote set-url upstream "$UPSTREAM_URL"
else
  git remote add upstream "$UPSTREAM_URL"
fi

# 2. Fetch the maintenance branch.
git fetch upstream "$UPSTREAM_BRANCH"

# 3. Show what will be pulled in.
NEW=$(git rev-list --count "${FORK_BRANCH}..upstream/${UPSTREAM_BRANCH}")
echo "Upstream commits not yet in ${FORK_BRANCH}: ${NEW}"
if [ "$NEW" -eq 0 ]; then
  echo "Already up to date with upstream/${UPSTREAM_BRANCH}. Nothing to do."
  exit 0
fi
git log --oneline "${FORK_BRANCH}..upstream/${UPSTREAM_BRANCH}"

# 4. Rebase our patches onto the new upstream tip.
git checkout "$FORK_BRANCH"
git rebase "upstream/${UPSTREAM_BRANCH}"

echo
echo "Rebase done. Review, then publish with:"
echo "    git push --force-with-lease origin ${FORK_BRANCH}"
