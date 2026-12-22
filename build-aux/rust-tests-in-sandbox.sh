#!/bin/sh
# The app module's build commands in build-aux/run-rust-tests.sh: compiles
# the GResources the tests load (src/utils/tests.rs), runs cargo test
# with a headless GTK display (broadway) and its own D-Bus session, then
# clippy with the lints of Cargo.toml and clippy.toml as errors.
set -eu

meson setup _tests --prefix=/app
ninja -C _tests data/resources/resources.gresource src/ui-resources.gresource

# Meson's cargo environment (meson.build, cargo_env); the vendored crates
# come from .cargo/config.toml.
export CARGO_HOME="$PWD/_tests/cargo-home"
export CARGO_TARGET_DIR="$PWD/_tests/target"

XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_RUNTIME_DIR
export GDK_BACKEND=broadway BROADWAY_DISPLAY=:5 GSETTINGS_BACKEND=memory

gtk4-broadwayd :5 &
broadwayd=$!
trap 'kill "$broadwayd"' EXIT

dbus-run-session -- cargo test --offline --locked

# assert_is_empty (new in clippy 1.100) flags upstream's test in
# src/login/local_server.rs; upstream files stay untouched (docs/flatpak.md).
cargo clippy --offline --locked --all-targets -- -D warnings \
    -A clippy::assert_is_empty
