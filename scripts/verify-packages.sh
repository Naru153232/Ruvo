#!/bin/sh
# 指定したホストの同梱版を一時ディレクトリでビルドし、内容を検査する。
set -eu
cd "$(dirname "$0")/.."
cargo build --release --locked -p velix-cli
cli="${CARGO_TARGET_DIR:-target}/release/velix"
work=$(mktemp -d "${TMPDIR:-/tmp}/velix-check.XXXXXXXX")
trap 'rm -rf "$work"' EXIT
app="$work/example"
"$cli" create "$app"
if [ "$#" -eq 0 ]; then
	set -- web
fi

# CLI が選んだ安定版と同じ SDK から Android の検査コマンドを探す。
android_build_tools() {
	if [ -n "${ANDROID_BUILD_TOOLS:-}" ]; then
		printf '%s\n' "$ANDROID_BUILD_TOOLS"
		return
	fi
	case "$(uname)" in
		Darwin) base="$HOME/Library/Android/sdk" ;;
		*) base="$HOME/Android/Sdk" ;;
	esac
	sdk="${ANDROID_HOME:-${ANDROID_SDK_ROOT:-$base}}"
	node -e '
		const fs = require("node:fs");
		const base = process.argv[1];
		const versions = fs.readdirSync(base).filter((v) => /^\d+\.\d+\.\d+$/.test(v));
		versions.sort((a, b) => a.localeCompare(b, "en", {numeric:true}));
		if (!versions.length) throw Error("Build-Tools がありません");
		console.log(base + "/" + versions.at(-1));
	' "$sdk/build-tools"
}

for platform in "$@"; do
	"$cli" setup "$platform"
	"$cli" cache "$platform" --verify
	"$cli" build "$platform" --root "$app" --optimize "${VELIX_OPTIMIZE:-balanced}"
	output="$app/dist/$platform"
	case "$platform" in
		web)
			node --experimental-strip-types scripts/verify-web.ts "$output"
			;;
		macos|ios)
			codesign --verify --strict "$output/Velix.app"
			dir="$output/Velix.app"
			if [ "$platform" = macos ]; then dir="$dir/Contents/Resources"; fi
			test -s "$dir/application.js"
			test -s "$dir/resources.json"
			node --experimental-strip-types scripts/verify-runtime.ts "$output/Velix.app" base
			;;
		android)
			tools=$(android_build_tools)
			apk="$output/Velix.apk"
			"$tools/apksigner" verify "$apk"
			"$tools/zipalign" -c -P 16 4 "$apk"
			"$tools/aapt2" dump badging "$apk" >"$work/badging"
			grep -q "^package: name='dev.velix.app.local'" "$work/badging"
			if grep -Eq "android.permission.INTERNET|android.permission.VIBRATE|android.permission.CAMERA|android.permission.ACCESS_.*LOCATION|android.permission.POST_NOTIFICATIONS|application-debuggable" "$work/badging"; then
				echo "開発設定が APK に含まれています" >&2
				exit 1
			fi
			unzip -tq "$apk" assets/application.js assets/resources.json classes.dex
			unzip -q "$apk" 'assets/*' 'lib/*' classes.dex -d "$work/android"
			node --experimental-strip-types scripts/verify-runtime.ts "$work/android" base
			if [ "${VELIX_OPTIMIZE:-balanced}" = size ]; then
				node --experimental-strip-types scripts/verify-android-location.ts "$cli" "$tools"
			fi
			;;
		*) echo "未対応の対象 $platform" >&2; exit 1 ;;
	esac
done
