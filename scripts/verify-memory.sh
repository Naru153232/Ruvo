#!/bin/sh
# unsafe と FFI の境界を、Miri と Sanitizer で調べる。動かした OS に合わせて対象を選ぶ。
#
# 製品のビルドは rust-toolchain.toml の版のままで、ここだけ nightly を使う。出力先も分ける。
# 用意: rustup toolchain install nightly --component miri,rust-src --profile minimal
#   Linux:   clang。ホストの Android のテストも調べる
#   macOS:   Xcode。iOS は起動済みのシミュレーターと
#            rustup target add --toolchain nightly aarch64-apple-ios-sim
#   Windows: 「x64 Native Tools Command Prompt for VS」から開いた Git Bash
#            （C++ AddressSanitizer のコンポーネントが必要）
#   Android: Android SDK と NDK、adb につないだ 64 ビットの端末かエミュレーター 1 台と
#            rustup target add --toolchain nightly aarch64-linux-android x86_64-linux-android
# 使い方: scripts/verify-memory.sh [all|miri|address|thread|ios|android]
#   省略と all は、動かした OS の miri と address。ios は macOS だけ。
# 数の読み方と対象外の理由は docs/verification.md の「Miri と Sanitizer」にある。
set -eu
cd "$(dirname "$0")/.."
toolchain="+${RUVO_NIGHTLY:-nightly}"
output="${CARGO_TARGET_DIR:-target}/memory"
mode="${1:-all}"
# 計測でスタックを多く使うので、テストのスレッドだけ広げる。
stack=67108864

# 使い方を表示して終わる。
usage() {
	echo '使い方: scripts/verify-memory.sh [all|miri|address|thread|ios|android]' >&2
	exit 2
}

# 足りないものを表示して終わる。
fail() {
	echo "$1" >&2
	exit 1
}

case "$mode" in
	all|miri|address|thread|ios|android) ;;
	*) usage ;;
esac

case "$(uname -s)" in
	Linux) os=linux ;;
	Darwin) os=macos ;;
	MINGW*|MSYS*) os=windows ;;
	*) fail 'Linux、macOS、Windows (Git Bash) で実行してください' ;;
esac

cargo "$toolchain" --version
host="$(rustc "$toolchain" -vV | tr -d '\r' | sed -n 's/^host: //p')"

# Miri は C の関数、プロセスの起動、通信を実行できないので、使わないテストだけを調べる。
run_miri() {
	# 一時ファイルを使うテストがあるので、OS からの隔離だけを切る。
	export MIRIFLAGS=-Zmiri-disable-isolation
	miri() {
		CARGO_TARGET_DIR="$output/miri" cargo "$toolchain" miri test --locked "$@"
	}
	miri -p ruvo-protocol -p ruvo-platform
	miri -p ruvo-desktop --features native --lib native
	miri -p ruvo-shell-web --test edit --test text
	miri -p ruvo-android-package --lib
	# Apple の部品の解放と依頼の中止は、Swift の代役を使う単体テストで調べられる。
	if [ "$os" = macos ]; then
		miri -p ruvo-native-apple --lib
	fi
	# 保存のテストは待ち時間が多く、10 分以上かかる。
	miri -p ruvo-storage
}

# ホスト向けに、指定した Sanitizer を付けてテストする。引数は Sanitizer の名前と cargo の指定。
sanitized() {
	kind="$1"
	shift
	flags="-Zsanitizer=$kind"
	cflags="-fsanitize=$kind"
	# ThreadSanitizer は、標準ライブラリも計測し直さないと誤った競合を報告する。
	if [ "$kind" = thread ]; then
		set -- -Zbuild-std "$@"
	fi
	(
		export RUSTFLAGS="$flags" RUST_MIN_STACK="$stack"
		export CARGO_TARGET_DIR="$output/$kind"
		# Windows は MSVC の cl を使う。/ で始まる指定は Git Bash がパスに変えるので - で書く。
		export CFLAGS="$cflags" CXXFLAGS="$cflags"
		if [ "$os" = linux ]; then
			export CC=clang CXX=clang++
		fi
		# 戻った後のスタックの検査は、QuickJS のスタックの深さの判定を狂わせる。
		if [ "$os" = macos ]; then
			export ASAN_OPTIONS="${ASAN_OPTIONS:-detect_stack_use_after_return=0}"
		fi
		cargo "$toolchain" test --locked --no-fail-fast --target "$host" "$@"
	)
}

# Linux の AddressSanitizer。QuickJS の C のコードも計測する。
address_linux() {
	sanitized address \
		-p ruvo-js-quickjs -p ruvo-desktop -p ruvo-storage -p ruvo-websocket -p ruvo-engine \
		-p ruvo-protocol -p ruvo-platform -p ruvo-svg --features ruvo-desktop/native
	# Android のホストは、破棄した後に届く結果などを Java なしで調べられる分だけ動かす。
	# jni、deadkeys、location、requests は JDK を起動するので含めない。
	sanitized address -p ruvo-shell-android --lib \
		--test config --test host --test images --test keys --test motion \
		--test picture --test text --test viewport --test websocket
}

# macOS と、iOS と共用する Apple の部品。
apple_packages='-p ruvo-js-jsc -p ruvo-render-apple -p ruvo-native-apple -p ruvo-media-apple
	-p ruvo-services-apple -p ruvo-notifications-apple -p ruvo-location-apple
	-p ruvo-widgets-apple -p ruvo-host-apple'
apple_features='ruvo-media-apple/video,ruvo-services-apple/development,ruvo-services-apple/network,ruvo-services-apple/websocket,ruvo-services-apple/secrets,ruvo-services-apple/picker,ruvo-services-apple/biometrics'

# Swift の受け口と代役を、Sanitizer を付けて組んで動かす。引数は Sanitizer の名前。
# Rust のテスト (resources.rs) が起動する swiftc には指定が渡らないので、ここで別に組む。
swift_checks() {
	program="$output/$1/swift-resources"
	root=crates/ruvo-native-apple
	mkdir -p "$output/$1"
	xcrun --sdk macosx swiftc "-sanitize=$1" -g -parse-as-library -o "$program" \
		"$root/swift/Bridge.swift" "$root/swift/Ruvo.swift" "$root/swift/Photos.swift" \
		"$root/tests/Resources.swift"
	"$program"
}

# macOS の Sanitizer。引数は Sanitizer の名前。
sanitize_macos() {
	# 一覧は空白で分けて渡す。
	# shellcheck disable=SC2086
	sanitized "$1" $apple_packages -p ruvo-shell-macos -p ruvo-js-quickjs -p ruvo-engine \
		--features "$apple_features"
	swift_checks "$1"
}

# Windows の AddressSanitizer。計測した実行ファイルは、MSVC の ASan の DLL を読み込む。
address_windows() {
	where.exe clang_rt.asan_dynamic-x86_64.dll > /dev/null 2>&1 ||
		fail 'ASan の DLL が PATH にありません。x64 Native Tools Command Prompt から実行してください'
	sanitized address \
		-p ruvo-shell-windows -p ruvo-desktop -p ruvo-js-quickjs -p ruvo-storage \
		-p ruvo-websocket -p ruvo-engine -p ruvo-protocol -p ruvo-platform -p ruvo-svg \
		--features ruvo-desktop/native,ruvo-desktop/accessibility
}

run_address() {
	case "$os" in
		linux) address_linux ;;
		macos) sanitize_macos address ;;
		windows) address_windows ;;
	esac
}

run_thread() {
	case "$os" in
		linux)
			sanitized thread -p ruvo-storage -p ruvo-dev-client -p ruvo-websocket
			sanitized thread -p ruvo-desktop --features native
			;;
		macos) sanitize_macos thread ;;
		windows) fail 'ThreadSanitizer は Windows に対応していません' ;;
	esac
}

# 起動済みの iOS シミュレーターの中で、AddressSanitizer を付けたテストを動かす。
# アプリを起動して画面を操作する確認は含まない。
run_ios() {
	[ "$os" = macos ] || fail 'iOS の検査は macOS で実行してください'
	xcrun simctl list devices booted | grep -q Booted ||
		fail '先に iOS シミュレーターを起動してください'
	(
		export RUSTFLAGS=-Zsanitizer=address CFLAGS=-fsanitize=address
		export CARGO_TARGET_DIR="$output/ios"
		export CARGO_TARGET_AARCH64_APPLE_IOS_SIM_RUNNER='xcrun simctl spawn booted'
		# シミュレーター内のプロセスには、SIMCTL_CHILD_ を付けた値だけが渡る。
		export SIMCTL_CHILD_RUST_MIN_STACK="$stack"
		export SIMCTL_CHILD_ASAN_OPTIONS="${ASAN_OPTIONS:-detect_stack_use_after_return=0}"
		# 一覧は空白で分けて渡す。
		# shellcheck disable=SC2086
		cargo "$toolchain" test --locked --no-fail-fast --target aarch64-apple-ios-sim --lib \
			$apple_packages -p ruvo-shell-ios -p ruvo-js-quickjs -p ruvo-engine \
			--features "$apple_features"
	)
}

# NDK の場所を返す。指定がなければ、SDK の中の最も新しい版を使う。
find_ndk() {
	if [ -n "${ANDROID_NDK_HOME:-}" ]; then
		echo "$ANDROID_NDK_HOME"
		return
	fi
	case "$os" in
		macos) sdk="$HOME/Library/Android/sdk" ;;
		windows) sdk="${LOCALAPPDATA:-}/Android/Sdk" ;;
		linux) sdk="$HOME/Android/Sdk" ;;
	esac
	sdk="${ANDROID_HOME:-$sdk}"
	ls -d "$sdk"/ndk/* 2>/dev/null | sort -V | tail -n 1
}

# テストの実行ファイルを端末へ送って動かす代役を作る。引数は作る場所、端末の場所、環境変数。
write_runner() {
	cat > "$1" <<EOF
#!/bin/sh
set -eu
export MSYS_NO_PATHCONV=1
program="\$1"
shift
adb push "\$program" "$2/test" > /dev/null
adb shell "cd $2 && chmod 755 test && TMPDIR=$2 LD_LIBRARY_PATH=$2 RUST_MIN_STACK=$stack $3 ./test \$*"
EOF
	chmod +x "$1"
}

# 端末の種類から、Rust の対象と Sanitizer を決める。
# 64 ビット Arm の Android 14 以降は HWASan、それ以外は ASan を使う。
android_target() {
	abi="$(adb shell getprop ro.product.cpu.abi | tr -d '\r')"
	api="$(adb shell getprop ro.build.version.sdk | tr -d '\r')"
	kind=address
	case "$abi" in
		arm64-v8a)
			target=aarch64-linux-android
			arch=aarch64
			if [ "$api" -ge 34 ]; then
				kind=hwaddress
			fi
			;;
		x86_64)
			target=x86_64-linux-android
			arch=x86_64
			;;
		*) fail "対応していない端末の種類です: $abi" ;;
	esac
}

# NDK のコンパイラと、計測の指定を環境変数にする。引数は NDK の道具の場所。
android_env() {
	upper="$(echo "$target" | tr 'a-z-' 'A-Z_')"
	lower="$(echo "$target" | tr '-' '_')"
	suffix=''
	if [ "$os" = windows ]; then
		suffix=.cmd
	fi
	# Sanitizer は API 29 以降が対象なので、製品の最小版より上の clang を使う。
	clang="$1/bin/${target}29-clang$suffix"
	flags="-Zsanitizer=$kind -Clink-arg=-fsanitize=$kind"
	if [ "$kind" = hwaddress ]; then
		flags="$flags -Ctarget-feature=+tagged-globals"
	fi
	export RUSTFLAGS="$flags"
	export "CARGO_TARGET_${upper}_LINKER=$clang" "CC_$lower=$clang" "CXX_$lower=$1/bin/${target}29-clang++$suffix"
	export "AR_$lower=$1/bin/llvm-ar" "CFLAGS_$lower=-fsanitize=$kind -fno-omit-frame-pointer"
	export "BINDGEN_EXTRA_CLANG_ARGS_$lower=--target=${target}29 '--sysroot=$1/sysroot'"
}

# 端末で、QuickJS の C のコードと Android のホストを計測しながらテストする。
# Java から呼ぶ JNI の受け口と APK の動作は含まない。
run_android() {
	command -v adb > /dev/null || fail 'adb が PATH にありません'
	android_target
	ndk="$(find_ndk)"
	tools="$(ls -d "$ndk"/toolchains/llvm/prebuilt/* 2>/dev/null | head -n 1)"
	[ -n "$tools" ] || fail 'Android NDK がありません。ANDROID_NDK_HOME を指定してください'

	name=asan
	settings='ASAN_OPTIONS=detect_stack_use_after_return=0'
	if [ "$kind" = hwaddress ]; then
		name=hwasan
		settings='LD_HWASAN=1'
	fi
	runtime="$(ls "$tools"/lib/clang/*/lib/linux/libclang_rt."$name"-"$arch"-android.so | head -n 1)"
	# 同時に別の検査をしていても、その作業場所を消さない。
	remote="/data/local/tmp/ruvo-memory-$$"
	mkdir -p "$output/android"
	runner="$(cd "$output/android" && pwd)/run-$$.sh"
	(
		export MSYS_NO_PATHCONV=1
		adb shell "mkdir $remote"
	)
	trap 'rm -f "$runner"; MSYS_NO_PATHCONV=1 adb shell "rm -rf $remote" >/dev/null 2>&1 || :' EXIT
	MSYS_NO_PATHCONV=1 adb push "$runtime" "$remote/" > /dev/null
	write_runner "$runner" "$remote" "$settings"
	(
		android_env "$tools"
		export CARGO_TARGET_DIR="$output/android/$kind"
		export "CARGO_TARGET_${upper}_RUNNER=sh $runner"
		# engine の tests/ と Java を使うテストは、端末にないファイルを読むので --lib に絞る。
		cargo "$toolchain" test --locked --no-fail-fast --target "$target" --lib \
			-p ruvo-shell-android -p ruvo-engine -p ruvo-protocol -p ruvo-platform
		cargo "$toolchain" test --locked --no-fail-fast --target "$target" --lib --tests \
			-p ruvo-js-quickjs -p ruvo-storage
	)
}

case "$mode" in
	all)
		run_miri
		run_address
		;;
	miri) run_miri ;;
	address) run_address ;;
	thread) run_thread ;;
	ios) run_ios ;;
	android) run_android ;;
esac
