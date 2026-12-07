#!/bin/sh
# Install the repository's git hooks into .git/hooks.
#
# The hooks are committed under scripts/ so a fresh checkout can install them;
# .git/hooks itself is not versioned and would otherwise be lost on clone.
#
# Usage: scripts/install-hooks.sh

set -eu

REPO_ROOT=$(git rev-parse --show-toplevel)
HOOKS_DIR="$REPO_ROOT/.git/hooks"

install_hook() {
    name="$1"
    src="$REPO_ROOT/scripts/$name"
    dst="$HOOKS_DIR/$name"
    if [ ! -f "$src" ]; then
        echo "install-hooks: missing scripts/$name" >&2
        exit 1
    fi
    cp "$src" "$dst"
    chmod +x "$dst"
    echo "installed $name"
}

install_hook prepare-commit-msg

echo "done. hooks are now active for this clone."