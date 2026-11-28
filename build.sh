#!/bin/sh -ex
cargo fmt
cargo build --release
strip target/release/written
