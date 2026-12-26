#!/bin/sh
# unsafe と FFI の境界を、Miri と AddressSanitizer で調べる。Linux x86_64 用。
#
# 製品のビルドは rust-toolchain.toml の版のままで、ここだけ nightly を使う。出力先も分ける。
# 用意: rustup toolchain install nightly --component miri,rust-src --profile minimal
#       clang
# 使い方: scripts/verify-memory.sh [miri|address]   省略すると両方
# 数の読み方と対象外の理由は docs/verification.md の「Miri と Sanitizer」にある。
set -eu
cd "$(dirname "$0")/.."
toolchain="+${RUVO_NIGHTLY:-nightly}"
output="${CARGO_TARGET_DIR:-target}/memory"
mode="${1:-all}"

case "$mode" in
	all|miri|address) ;;
	*) echo '使い方: scripts/verify-memory.sh [miri|address]' >&2; exit 2 ;;
esac
cargo "$toolchain" --version

if [ "$mode" != address ]; then
	# Miri は C の関数、プロセスの起動、通信を実行できないので、使わないテストだけを調べる。
	# 一時ファイルを使うテストがあるので、OS からの隔離だけを切る。
	export MIRIFLAGS=-Zmiri-disable-isolation
	miri() {
		CARGO_TARGET_DIR="$output/miri" cargo "$toolchain" miri test --locked "$@"
	}
	miri -p ruvo-protocol -p ruvo-platform
	miri -p ruvo-desktop --features native --lib native
	miri -p ruvo-shell-web --test edit --test text
	miri -p ruvo-android-package --lib
	# 保存のテストは待ち時間が多く、10 分以上かかる。
	miri -p ruvo-storage
fi

if [ "$mode" != miri ]; then
	# QuickJS の C のコードも計測する。計測でスタックを多く使うので、テストのスレッドだけ広げる。
	RUSTFLAGS=-Zsanitizer=address CC=clang CFLAGS=-fsanitize=address \
		RUST_MIN_STACK=67108864 CARGO_TARGET_DIR="$output/address" \
		cargo "$toolchain" test --locked --no-fail-fast --target x86_64-unknown-linux-gnu \
		-p ruvo-js-quickjs -p ruvo-desktop -p ruvo-storage -p ruvo-websocket -p ruvo-engine \
		-p ruvo-protocol -p ruvo-platform -p ruvo-svg --features ruvo-desktop/native
fi
