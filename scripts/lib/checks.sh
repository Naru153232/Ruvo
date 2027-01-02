# 標準検証、簡易検証、PR で使う独立した検査。失敗後もほかの結果を集める。
failed=

# 診断をそのまま残し、失敗した検査名を記録する。
check() {
	check_name=$1
	shift
	printf '\n== %s ==\n' "$check_name"
	if ! "$@"; then
		failed="$failed $check_name"
	fi
}

# Node.js は実行時に型を取り除くので、スクリプト自体も検査する。
check_scripts() {
	check script-types packages/ruvo/node_modules/.bin/tsc -p scripts/tsconfig.json
	check cli-scripts node --experimental-strip-types --test \
		scripts/verify-cli-mirror.ts scripts/verify-dev-build.ts
	check launcher node --experimental-strip-types scripts/verify-update-launcher.ts
	check dev-priority node --experimental-strip-types scripts/verify-dev-priority.ts
	check update-dev-label node --experimental-strip-types scripts/verify-update-dev-label.ts
	check update-progress node --experimental-strip-types scripts/verify-update-progress.ts
}

# SDK と Web は型エラーがあっても、実行できるテストをすべて試す。
check_sdk_and_web() {
	check sdk-types npm --prefix packages/ruvo run typecheck
	check sdk-tests npm --prefix packages/ruvo test
	check web-types packages/ruvo/node_modules/.bin/tsc --allowJs --checkJs --target es2022 \
		--module esnext --moduleResolution bundler --strict --noEmit \
		--lib es2022,dom,dom.iterable crates/ruvo-shell-web/web/*.js
	check web-tests node --test crates/ruvo-shell-web/tests/web/*.mjs
}

# 公開名による機能の選択と、npm の共有状態がキャッシュの有無に左右されないことを調べる。
check_compiler() {
	check compiler cargo test --locked --no-fail-fast -p ruvo-compiler \
		--test remote_images --test features --test packages --test package_splitting
}

# 配布テストもコンパイルする。ビルド失敗時は前回の本体を誤って使わない。
check_cli() {
	check cli-tests cargo test --locked --no-fail-fast -p ruvo-cli --bin ruvo --test distribution
	if cargo build --locked -p ruvo-cli; then
		check upgrade node --experimental-strip-types scripts/verify-upgrade.ts \
			"${CARGO_TARGET_DIR:-target}/debug/ruvo"
		check startup-update node --experimental-strip-types scripts/verify-startup-update.ts \
			"${CARGO_TARGET_DIR:-target}/debug/ruvo"
		check config-migration node --experimental-strip-types scripts/verify-config-migration.ts \
			"${CARGO_TARGET_DIR:-target}/debug/ruvo"
		check update-packages node --experimental-strip-types scripts/verify-update-packages.ts \
			"${CARGO_TARGET_DIR:-target}/debug/ruvo"
	else
		failed="$failed cli-build"
	fi
}

# 失敗の有無を一度だけ呼び出し元へ返す。
finish_checks() {
	if [ -n "$failed" ]; then
		printf '\n失敗した検査%s\n' "$failed" >&2
		return 1
	fi
	printf '\nすべての検査に成功しました。\n'
}
