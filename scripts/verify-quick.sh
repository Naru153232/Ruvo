#!/bin/sh
# 変更直後に、独立したコードの検査を最後まで実行して失敗をまとめる。
set -u
cd "$(dirname "$0")/.." || exit 1

. ./scripts/lib/checks.sh

check rustfmt cargo fmt --all --check
check clippy cargo clippy --workspace --all-targets --locked -- -D warnings
check engine cargo test --locked --no-fail-fast -p ruvo-engine \
	--test glass --test stacking --test disposal --test database --test dialog_limits --test reconnect
# 反復の画素比較は全体検査に任せ、ここでは背景の処理回数と描画内容を調べる。
check cpu cargo test --locked -p ruvo-render-cpu --lib
check compiler cargo test --locked --no-fail-fast -p ruvo-compiler --test remote_images --test packages
check_scripts
check_sdk_and_web
check_cli
finish_checks
