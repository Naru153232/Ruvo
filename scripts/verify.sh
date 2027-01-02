#!/bin/sh
# 共通のコード品質、テストと初期サンプルを実際の CLI で検証する。
set -eu
cd "$(dirname "$0")/.."

. ./scripts/lib/checks.sh

# 検証は作業ツリーを書き換えない。終わりに、始めと同じ状態かを確かめる。
before="$(git status --porcelain)"
check_scripts
check rustfmt cargo fmt --all --check
check clippy cargo clippy --workspace --all-targets --locked -- -D warnings
check workspace cargo test --locked --workspace --no-fail-fast
check typed-updates cargo test --locked -p ruvo-cli --bin ruvo typed_updates -- --ignored
check css-warnings cargo test --locked -p ruvo-cli --test css_warnings -- --ignored
check format-project cargo test --locked -p ruvo-cli --test project format_is_idempotent -- --ignored
check dependencies node --experimental-strip-types scripts/dependencies.ts --check
for feature in packaged-dependencies docs map create-ruvo; do
	check "$feature" node --experimental-strip-types "scripts/verify-$feature.ts"
done
check_sdk_and_web
check example-types npm --prefix packages/ruvo run test:example
check counter-types npm --prefix packages/ruvo run test:counter

# ここから先は今回のビルドに依存する。失敗時に古い実行ファイルで検証しない。
if ! cargo build --locked --release -p ruvo-cli; then
	failed="$failed release-cli"
	finish_checks
fi
cli="$(cd "${CARGO_TARGET_DIR:-target}/release" && pwd)/ruvo"

# この 2 件は専用の npm の代役とローカルのレジストリを使う。
check config-migration node --experimental-strip-types scripts/verify-config-migration.ts "$cli"
check update-packages node --experimental-strip-types scripts/verify-update-packages.ts "$cli"
check sdk-version node --experimental-strip-types scripts/verify-sdk-version.ts "$cli"

# ここからは実際の CLI を使う。利用者のキャッシュ、グローバルの CLI、公開中の SDK に
# 触れないように、置き場所を一時フォルダーにし、アプリの `npm install` は代役にする。
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir "$work/bin"
RUVO_VERIFY_NPM="$(command -v npm)"
RUVO_VERIFY_SOURCE="$(pwd)"
export RUVO_VERIFY_NPM RUVO_VERIFY_SOURCE
printf '#!/bin/sh\nexec node --experimental-strip-types "%s/scripts/lib/npm-stub.ts" "$@"\n' \
	"$RUVO_VERIFY_SOURCE" >"$work/bin/npm"
chmod +x "$work/bin/npm"
export PATH="$work/bin:${cli%/*}:$PATH"
export RUVO_HOME="$work/home"
export RUVO_NO_UPDATE=1
export RUVO_LANG=ja
unset npm_config_user_agent
if ! "$cli" setup headless; then
	failed="$failed headless-setup"
	finish_checks
fi
for sample in hello counter input touch motion navigation preferences device notifications camera location session; do
	check "lint-$sample" "$cli" lint --root "examples/$sample"
	check "format-$sample" "$cli" format --check --root "examples/$sample"
done
check hello-1 "$cli" test --frozen --root examples/hello --press 'Count: 0' --expect 'Count: 1'
check counter-2 "$cli" test --frozen --root examples/counter --press ＋ --press ＋ --expect 2
check counter-3 "$cli" test --frozen --root examples/counter --press − --expect -1
check counter-4 "$cli" test --frozen --root examples/counter --press − --press リセット --expect 0
check input-5 "$cli" test --frozen --root examples/input --expect こんにちは --expect 表示名
check touch-6 "$cli" test --frozen --root examples/touch --expect 星を結ぶ --expect '接触中 0 点' --expect '最大 0 点'
check motion-7 "$cli" test --frozen --root examples/motion --press 再生 --expect '100 %'
check motion-8 "$cli" test --frozen --root examples/motion --press 再生 --press リセット --expect '0 %'
check navigation-9 "$cli" test --frozen --root examples/navigation --press メモ --press 本棚 --expect 波の手紙
check navigation-10 "$cli" test --frozen --root examples/navigation --press 光の地図 --press メモを書く --expect メモを編集
check navigation-11 "$cli" test --frozen --root examples/navigation --press 森の時計 --press メモを書く \
	--press キャンセル --press 一覧に戻る --expect 読書ノート
check preferences-12 "$cli" test --frozen --root examples/preferences --press ダーク --expect ダーク表示
check preferences-13 "$cli" test --frozen --root examples/preferences --press ダーク --press 初期設定に戻す \
	--expect ライト表示 --expect 初期設定に戻しました
check device-14 "$cli" test --frozen --root examples/device --press 常磐色 --press 茜色 \
	--expect '#AC3546' --expect この環境ではコピーを利用できません
check device-15 "$cli" test --frozen --root examples/device --press 数値を見る --expect '33, 78, 105' --expect '203°  52%  27%'
check device-16 "$cli" test --frozen --root examples/device --press 数値を見る --press 茜色 \
	--expect '172, 53, 70' --expect '351°  53%  44%'
check device-17 "$cli" test --frozen --root examples/device --press 数値を見る --press 藤紫 \
	--press 色名に戻す --expect ふじむらさき --expect '#695282'
check notifications-18 "$cli" test --frozen --root examples/notifications --expect お茶の時間 --expect 非対応
check camera-19 "$cli" test --frozen --root examples/camera --expect 旅の一枚 --expect この環境では利用できません
check location-20 "$cli" test --frozen --root examples/location --expect いまの座標 --expect この環境では利用できません
check session-21 "$cli" test --frozen --root examples/session --expect ログインしてください
check session-22 "$cli" test --frozen --root examples/session --press ログイン --expect ログインできませんでした
check examples node --experimental-strip-types scripts/verify-examples.ts "$cli"

# SDK とソースを調べる検証。一部は CLI と上の npm の代役も使う。代役のホストを使い、OS と端末には触れない。
for feature in android-fold android-input-hints android-screen android-text-selection \
	app-review background-tasks binary-files biometrics calendar canvas clipboard contacts \
	context-menu credentials css-filters file-picker gestures haptics live-activities motion network \
	notifications photos purchases push secure-storage share system events virtual-list \
	windows-features ai-guide context memo modal-focus native-callbacks native-code \
	native-view ref remote-image web-element build-cache \
	npm-package node-globals websocket; do
	check "$feature" node --experimental-strip-types "scripts/verify-$feature.ts"
done

# 生成した一時プロジェクトを CLI で変換し、画面を開かずに操作する検証。
for feature in app-state audio auto-tracking bottom-tabs bottom-tabs-accessory bottom-tabs-icons bottom-tabs-features commonjs components css-url \
	database deep-tree error-boundary feedback forms i18n icons cli-languages i18n-languages lazy linking persisted permissions release app-signing app-icon reactivity \
	refresh resource services skeleton suspense svg text-selection theme video guides platform \
	tool-install mac-os slider-values tabs glass glass-panel symbol-view native-tabs init-name init-screen npm-libraries \
	markdown native-controls structure-components tree-view-animation splash upgrade startup-update public-env secret-env secret-leak device-selection; do
	check "$feature" node --experimental-strip-types "scripts/verify-$feature.ts" "$cli"
done

# 次は OS の追加ライブラリ、ネットワーク、端末、ブラウザが必要なので、ここでは実行しない。手順は各ファイルの冒頭にある。
# android、android-background、android-contacts-calendar、android-location、android-usercode、ios、ios-input-selection、ios-trackpad、linux、linux-ui、macos-camera、video-desktop、
# desktop-services、photos-hosts (Linux では Wayland などの開発用ライブラリ)、native-dependencies (Gradle と
# Maven への接続)、install (CLI を実際に導入する)、package-size (対象ごとの配布版ビルド)、
# runtime、web、web-device、web-page-keys、web-selection、widgets、windows、
# windows-accessibility

if [ "$(git status --porcelain)" != "$before" ]; then
	echo '検証中に作業ツリーが変わりました' >&2
	git status --short >&2
	failed="$failed working-tree"
fi
finish_checks
