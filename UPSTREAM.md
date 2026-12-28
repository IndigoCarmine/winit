# Upstream sync

This repository is a fork of [`rust-windowing/winit`](https://github.com/rust-windowing/winit).
It is **not** a GitHub-recognized fork (it was created by pushing code, not via
the Fork button), so there is no "Sync fork" button — sync is done manually with
git, as described here.

## Relationship

- **Upstream:** `rust-windowing/winit`, branch `v0.30.x` (the 0.30 maintenance line).
- **This fork:** upstream `v0.30.13` **plus** local patches on top
  (native Wayland drag-and-drop / file drop).
- **Base of the fork:** commit tagged `Winit version 0.30.13`.

Our patches sit as ordinary commits on top of the upstream release, so history
stays linear and it is obvious what the fork adds.

> **Do not merge upstream `master`.** `master` is the 0.31+ rearchitecture
> (workspace split into `winit-core`, `winit-x11`, …) and is incompatible with
> this 0.30.13-based fork. Only `v0.30.x` may be synced.

## How to sync

```bash
./scripts/sync-upstream.sh
```

By default it rebases the branch you currently have checked out. To target a
specific branch (e.g. the fork's default `wayland-native-dnd`):

```bash
FORK_BRANCH=wayland-native-dnd ./scripts/sync-upstream.sh
```

The script:

1. adds/updates the `upstream` remote (`rust-windowing/winit`),
2. fetches `upstream/v0.30.x`,
3. prints the upstream commits you don't yet have (and exits early if none),
4. rebases your patches onto the new upstream tip.

After it finishes and you've reviewed the result:

```bash
git push --force-with-lease origin <branch>
```

## Manual equivalent

```bash
git remote add upstream https://github.com/rust-windowing/winit.git   # first time only
git fetch upstream v0.30.x
git checkout wayland-native-dnd
git rebase upstream/v0.30.x
git push --force-with-lease origin wayland-native-dnd
```

Prefer `merge` over `rebase` if you'd rather not force-push:

```bash
git merge upstream/v0.30.x
git push origin wayland-native-dnd
```
