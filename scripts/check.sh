#!/bin/sh
set -eu
cd "$(dirname "$0")/.."

step() {
    printf '==> %s\n' "$1"
}

report() {
    status=$?
    trap - EXIT
    if [ "$status" -eq 0 ]; then
        step 'all checks passed'
    else
        printf '==> check failed with exit %s\n' "$status" >&2
    fi
    exit "$status"
}

trap report EXIT

step "workspace: $PWD"
step 'cargo fmt --all -- --check'
cargo fmt --all -- --check

step 'cargo clippy --workspace --all-targets -- -D warnings'
cargo clippy --workspace --all-targets -- -D warnings

step 'cargo test --workspace'
cargo test --workspace