#!/bin/sh
# 変更直後に、独立したコードの検査を最後まで実行して失敗をまとめる。
set -u
cd "$(dirname "$0")/.." || exit 1

. ./scripts/lib/checks.sh

check rustfmt cargo fmt --all --check
check clippy cargo clippy --workspace --all-targets --locked -- -D warnings
check engine cargo test --locked --no-fail-fast -p ruvo-engine \
	--test glass --test stacking --test disposal --test database --test dialog_limits --test reconnect
# 画面を開かず、スクロール時の再利用面と全面描画の画素も比較する。
check cpu cargo test --locked -p ruvo-render-cpu --lib
check scroll cargo test --locked -p ruvo-shell-headless --bin ruvo-shell-headless app::scroll_tests
check_compiler
check_scripts
check_sdk_and_web
check_cli
finish_checks
