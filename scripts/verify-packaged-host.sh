#!/bin/sh
# iOS または Linux の最小配布構成で、開発用の import や不要な mut も警告で止める。
# 例: sh scripts/verify-packaged-host.sh aarch64-apple-ios
#     sh scripts/verify-packaged-host.sh x86_64-unknown-linux-gnu
set -eu
cd "$(dirname "$0")/.."

target="${1:-}"
case "$target" in
	*-apple-ios) host=ruvo-shell-ios ;;
	*-unknown-linux-*) host=ruvo-shell-linux ;;
	*) echo "iOS または Linux の Rust ターゲットを指定してください" >&2; exit 2 ;;
esac

RUSTFLAGS="${RUSTFLAGS:-} -D warnings" cargo check --locked --target "$target" \
	--package "$host" --no-default-features --features packaged
