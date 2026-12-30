#!/bin/sh
# 共通のコード品質、テストと初期サンプルを実際の CLI で検証する。
set -eu
cd "$(dirname "$0")/.."

if [ ! -x packages/ruvo/node_modules/.bin/tsc ]; then
	echo '先に npm ci --prefix packages/ruvo を実行してください' >&2
	exit 1
fi
# 検証は作業ツリーを書き換えない。終わりに、始めと同じ状態かを確かめる。
before="$(git status --porcelain)"
# scripts は Node.js が型を取り除いて実行するため、型検査を別に行う。
packages/ruvo/node_modules/.bin/tsc -p scripts/tsconfig.json
node --experimental-strip-types --test scripts/verify-cli-mirror.ts
cargo fmt --all --check
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --locked --workspace
cargo test --locked -p ruvo-cli --bin ruvo typed_updates -- --ignored
cargo test --locked -p ruvo-cli --test project format_is_idempotent -- --ignored
node --experimental-strip-types scripts/dependencies.ts --check
node --experimental-strip-types scripts/verify-packaged-dependencies.ts
node --experimental-strip-types scripts/verify-docs.ts
node --experimental-strip-types scripts/verify-map.ts
node --experimental-strip-types scripts/verify-create-ruvo.ts
npm --prefix packages/ruvo run typecheck
npm --prefix packages/ruvo test
npm --prefix packages/ruvo run test:example
npm --prefix packages/ruvo run test:counter
packages/ruvo/node_modules/.bin/tsc --allowJs --checkJs --target es2022 \
	--module esnext --moduleResolution bundler --strict --noEmit \
	--lib es2022,dom,dom.iterable crates/ruvo-shell-web/web/*.js
node --test crates/ruvo-shell-web/tests/web/*.mjs

cargo build --locked --release -p ruvo-cli
cli="$(cd "${CARGO_TARGET_DIR:-target}/release" && pwd)/ruvo"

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
"$cli" setup headless
for sample in hello counter input touch motion navigation preferences device notifications camera location session; do
	"$cli" lint --root "examples/$sample"
	"$cli" format --check --root "examples/$sample"
done
"$cli" test --frozen --root examples/hello --press 'Count: 0' --expect 'Count: 1'
"$cli" test --frozen --root examples/counter --press ＋ --press ＋ --expect 2
"$cli" test --frozen --root examples/counter --press − --expect -1
"$cli" test --frozen --root examples/counter --press − --press リセット --expect 0
"$cli" test --frozen --root examples/input --expect こんにちは --expect 表示名
"$cli" test --frozen --root examples/touch --expect 星を結ぶ --expect '接触中 0 点' --expect '最大 0 点'
"$cli" test --frozen --root examples/motion --press 再生 --expect '100 %'
"$cli" test --frozen --root examples/motion --press 再生 --press リセット --expect '0 %'
"$cli" test --frozen --root examples/navigation --press メモ --press 本棚 --expect 波の手紙
"$cli" test --frozen --root examples/navigation --press 光の地図 --press メモを書く --expect メモを編集
"$cli" test --frozen --root examples/navigation --press 森の時計 --press メモを書く \
	--press キャンセル --press 一覧に戻る --expect 読書ノート
"$cli" test --frozen --root examples/preferences --press ダーク --expect ダーク表示
"$cli" test --frozen --root examples/preferences --press ダーク --press 初期設定に戻す \
	--expect ライト表示 --expect 初期設定に戻しました
"$cli" test --frozen --root examples/device --press 常磐色 --press 茜色 \
	--expect '#AC3546' --expect この環境ではコピーを利用できません
"$cli" test --frozen --root examples/device --press 数値を見る --expect '33, 78, 105' --expect '203°  52%  27%'
"$cli" test --frozen --root examples/device --press 数値を見る --press 茜色 \
	--expect '172, 53, 70' --expect '351°  53%  44%'
"$cli" test --frozen --root examples/device --press 数値を見る --press 藤紫 \
	--press 色名に戻す --expect ふじむらさき --expect '#695282'
"$cli" test --frozen --root examples/notifications --expect お茶の時間 --expect 非対応
"$cli" test --frozen --root examples/camera --expect 旅の一枚 --expect この環境では利用できません
"$cli" test --frozen --root examples/location --expect いまの座標 --expect この環境では利用できません
"$cli" test --frozen --root examples/session --expect ログインしてください
"$cli" test --frozen --root examples/session --press ログイン --expect ログインできませんでした
node --experimental-strip-types scripts/verify-examples.ts "$cli"

# SDK とソースだけを調べる検証。代役のホストを使い、OS と端末には触れない。
for feature in android-fold android-input-hints android-screen android-text-selection \
	app-review background-tasks binary-files biometrics calendar canvas clipboard contacts \
	context-menu credentials css-filters file-picker gestures haptics live-activities motion network \
	notifications photos purchases push secure-storage share system events virtual-list \
	windows-features ai-guide context memo modal-focus native-callbacks native-code \
	native-view ref remote-image web-element build-cache \
	npm-package node-globals websocket; do
	node --experimental-strip-types "scripts/verify-$feature.ts"
done

# 生成した一時プロジェクトを CLI で変換し、画面を開かずに操作する検証。
for feature in app-state audio auto-tracking bottom-tabs bottom-tabs-icons bottom-tabs-features commonjs components css-url \
	database deep-tree error-boundary feedback forms i18n icons cli-languages i18n-languages lazy linking persisted permissions release app-signing app-icon reactivity \
	refresh resource services skeleton suspense svg text-selection theme video guides platform \
	tool-install mac-os slider-values tabs glass glass-panel symbol-view native-tabs init-name init-screen npm-libraries \
	markdown native-controls structure-components splash sdk-version upgrade public-env secret-env secret-leak device-selection; do
	node --experimental-strip-types "scripts/verify-$feature.ts" "$cli"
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
	exit 1
fi
