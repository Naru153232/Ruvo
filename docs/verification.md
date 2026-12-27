# 0.1.0 の動作確認

## 何を動かしたか

[初期仕様](initial-specification.md) 第 43 章の画面操作と開発の流れに沿って、サンプルと `ruvo create` 直後のプロジェクトを使いました。各段階の判定は [ロードマップ](roadmap.md)、手順は [開発者ガイド](contributing.md) にあります。

| 範囲 | 実行した内容 | 判定に使った観察 |
|---|---|---|
| Phase 0〜1 | `ruvo doctor macos` と `ruvo dev macos --root examples/hello` | ネイティブウインドウで増加、800 × 600 から拡大して元に戻す間も値を保持。閉じる操作で終了コード 0 |
| Phase 2 | `ruvo test --root examples/counter --press ＋ --press ＋ --expect 2`、Mac と Web の画面操作 | 見出し、日本語、加算、減算、リセット。Rust の計算した座標からハンドラーへ到達し、値が描画命令に反映 |
| Phase 3 | `src/App.css` の色だけを保存し、構文エラーも別に試験 | スタイルだけが届き、JS の再評価を省略。テストで変数、詳細度、配置、無効な入力を確認 |
| Phase 4 | `ruvo dev macos ios android web` で見出しと加算量を変更。型エラーを入れてから修正 | 4 対象が接続。更新で TSX の 1 モジュールだけが変化。TS2322 の位置が届き、修正後も端末ごとの値を保持 |
| Phase 4 の設定 | Web で `preserveState: false` と `openBrowser: false` を設定 | CSS だけの変更では 1 を維持し、スクリプト変更時は 0 に戻る。自動起動を抑制 |
| Phase 5 | `ruvo test --root examples/motion --press 再生 --expect '100 %'`、[JS エンジンのテスト](../crates/ruvo-engine/tests/animation.rs) | 指定時間の補間と減衰ばねを実行。SDK のテストで一時停止、再開、キャンセル、動きの軽減も確認 |
| Phase 6・8 | 仮想端末の準備、同時起動、保存後の更新と描画通知 | iOS・Android の両方で回転後の加算、背面からの復帰、差し替えと診断からの復旧。実機は対象外 |
| 複数指 | [星を結ぶ](../examples/touch/src/App.tsx) と [入力のテスト](../crates/ruvo-engine/tests/multitouch.rs) | iOS の 2 本指タップ、Android の 2 本指の移動・解放・取り消し、Web のドラッグとリセット、320 × 568 と横向きの表示。両 JS エンジンで各点の座標、押下の中断と最大点数を確認 |
| 日本語入力 | [UITextInput](../scripts/mobile/ios/InputTests/InputTests.swift) と [InputConnection](../scripts/mobile/android/RuvoChecks.java) | 仮名の更新、漢字、絵文字の選択と削除、置換後の「こんにちは、桜の丘」を確認。iOS の表示完了後に開始する検査を 3 回連続で実施。実際の日本語キーボードでの候補選択は対象外 |
| 入力 | `ruvo dev web --root examples/input` | 読み上げ用の欄に「なぎさ」を直接入力し、Tab と Enter で消去。別の画面で「北の丘」「14時30分」を入力し、選択範囲を「南」「45」に変更。無効な欄を飛ばして移動。通常のクリック後の入力と、[変換中の通知や入力先の切り替え](../crates/ruvo-shell-web/tests/web/fields.test.mjs) も検査 |
| Phase 7 | [画面の配色](../examples/preferences/src/App.tsx) と [設定の読み書き](../crates/ruvo-engine/tests/storage.rs) | Mac、iOS シミュレーター、Android エミュレーターで開発用と同梱版を各 2 回起動し、日本語と絵文字の保存・確認・削除と前回の値の復元を検査。Web で再読み込み、設定の初期化、同じポートを使った別プロジェクトとの分離を確認 |
| Phase 7 | [和の色見本](../examples/device/src/App.tsx) と [端末操作](../crates/ruvo-engine/tests/device.rs) | Android の APK で「茜色」をタップし、ホームから復帰後も色コードと選択が一致。コピーと触覚の要求はテスト用の記録先で確認 |
| Phase 7 | [テキストファイル](api/files.md) と [実ファイルの検査](../crates/ruvo-storage/tests/files.rs) | 同梱版を Mac、iOS シミュレーター、Android エミュレーター、ローカルの Web で 2 回開き、同名作成の拒否、先頭の BOM、改行、NUL、日本語と絵文字の復元、一覧、中止、削除、起動回数 1 → 2 を確認 |
| Phase 7 | [お茶の時間](../examples/notifications/src/App.tsx) と [許可と中止の試験](../crates/ruvo-engine/tests/notifications.rs) | iOS と Android の仮想端末で許可と拒否、投稿を確認。iOS は再起動後の許可状態、Android は登録された日本語の題名と本文、一件への置き換えも確認。Mac と Web は設定の照会だけを行い、利用者の通知設定は変更せず。Web の許可と投稿は代役で検査 |
| Phase 7 | [旅の一枚](../examples/camera/src/App.tsx) と [合成画像の検査](../scripts/mobile/android/CameraChecks.java) | Android の描画面で横長画像の色と消去、撮り直しの中止・不正な形式・サイズ上限を確認。Web で 320 × 568 と 640 × 360 の画面を使い、横長 PNG の表示、中止、壊れた JPEG の拒否、縦長 JPEG への置換と消去を確認。実際のカメラと個人の写真は未使用 |
| Phase 7 | [いまの座標](../examples/location/src/App.tsx) と [Web の測位の代役](../scripts/web/location-fixture.js) | Web の同梱版の一時コピーで 320 × 568、390 × 764、640 × 360 を試験。初回取得、消去、拒否、手動中止、時間切れ、再取得に対し 5 件の監視を解除。実際の位置や設定には触れていない |
| 機能の選択 | `ruvo inspect --json` と [同梱版の検査](../scripts/verify-runtime.ts) | 色見本、配色設定、カウンターを macOS、iOS、Android 向けに作成。計 9 通りで設定ファイルの処理、Core Haptics のリンク、Java の OS 呼び出しが利用機能と一致 |
| 文字揃え | [ネイティブ版](../crates/ruvo-text-parley/tests/layout.rs) と [Web](../crates/ruvo-shell-web/tests/text.rs) | 中央と末尾の位置、折り返しと両端揃え、ネイティブの字形・選択範囲・キャレットの位置を検査 |
| 読書メモ | [読書ノートの保存試験](../crates/ruvo-engine/tests/navigation.rs) | iOS と Android で入力、保存、再起動後の復元、削除の取り消しと確定、再起動後の空の一覧を確認。Web は日本語の保存と再読み込み、削除を確認。QuickJS で排他制御の競合を再現し、読み込みの再試行と保存失敗時の下書き保持を検査 |
| 画面遷移 | [読書ノート](../examples/navigation/src/App.tsx) と [エンジンのテスト](../crates/ruvo-engine/tests/navigation.rs) | Web で日本語検索、メモの編集、戻る・進む、直接リンクと再読み込み、横画面でのスクロールを確認。QuickJS と JavaScriptCore で GoBack、Escape と TSX 更新時の入力保持を検査 |
| 配布形式 | `scripts/verify-packages.sh web macos ios android` | Web の JS と WASM、Apple の署名と素材、APK の署名、ZIP 整列、開発用の通信設定の有無を検査 |

## エラーを挟んだ操作

テスト用のアプリで Mac と Web の表示をそれぞれ −1 と 1 にしました。CSS の背景色、TSX の日本語見出しと加算量を更新し、変更後は 1 回の加算でそれぞれ 1 と 3 になりました。型エラー中は直前の画面が操作でき、3 と 5 になりました。修正して元の加算量に戻した後の 1 回で 4 と 6 になりました。

通信の待ち時間を変更した後にも、インストールした CLI から 4 環境を同時起動しました。CSS のみ、TSX のみ、両方の変更に対し、毎回 4 環境の描画確認が届きました。Mac と Web では型エラーを入れる前の 1 と −1 がエラー表示中の加算で 3 と 1 になり、修正後にもその値を保ちました。元のサンプルに戻してリセットし、Ctrl+C による終了コード 0 を確認しました。

[モバイルの検査](mobile-testing.md) に加え、開発用アプリも操作しました。iOS はタップで 1 にした後、CSS と TSX を順に更新し、次の加算で 3 にしました。TS2322 を起こして修正した後も 3 が残り、1 回押すと 4、リセットで 0 になりました。Android は 1 のときにホーム画面へ移動し、背面で TSX を変更しました。復帰後に再接続し、1 のまま更新後の見出しを表示。加算で 3、型エラー中も加算して 5、修正後は 6、リセットで 0 になりました。

別の [反復検査](../crates/ruvo-engine/tests/counter.rs) は、モジュールごとに異なる文字列を使って 1 万回差し替えます。毎回ボタンを押し、見出し、累積値、命令数とエラーの有無を照合しました。[後処理の検査](../crates/ruvo-engine/tests/disposal.rs) では更新失敗時のタイマー、依存モジュール、同じ関数の再登録と状態宣言の削除を扱います。

## 必須テストの補完

[初期仕様](initial-specification.md) 第 36 章の必須テスト例と既存のテストを照合し、不足していた 3 項目を Linux x86_64、Rust 1.100.1 で追加しました。

| 項目 | テスト | 確認した内容 |
|---|---|---|
| 無効なネイティブハンドル | [handles.rs](../crates/ruvo-engine/tests/handles.rs) | 削除済み・未作成・範囲外の番号、循環する親子、番号の二重使用が表示に影響しない。根を含む要素を消すと次の描画で異常終了する不具合を修正し、新しい根を置けることも検査 |
| ビルド失敗時の復旧 | [lifecycle.rs](../crates/ruvo-cli/tests/lifecycle.rs) | 失敗したホストを保存せず、ソースの修正後に同じコマンドで準備できる。後の失敗で以前の成果物を失わない |
| CLI の終了処理 | [lifecycle.rs](../crates/ruvo-cli/tests/lifecycle.rs) | SIGINT と SIGTERM で終了コード 0 になり、自分のホストだけを止める。型検査とホストのプロセス、開発用の接続を残さず、同じアプリを起動し直せる。ホストの異常終了では 1 を返す |

## 自動検査

`scripts/verify.sh` が Rust の整形、警告、テスト、TypeScript の型とテスト、Web、サンプル、ドキュメントの例を検査します。外部ツールや仮想端末を必要とするテストは条件を満たした環境で個別に実行します。反復テストでは JS エンジンごとに独立したプロセスを使います。

| 検証 | 結果 |
|---|---|
| `cargo fmt --all --check`、`cargo clippy --workspace --all-targets --locked -- -D warnings` | 成功 |
| `cargo test --locked --workspace` | 通常 397 件成功。標準で保留の 5 件はそれぞれ対象環境で検査済み |
| 個別に実行した 5 件 | Node.js を使う型エラーからの復帰と再整形、AVD 接続、QuickJS と JavaScriptCore の反復更新 |
| SDK と Web | TypeScript の厳密な型検査、SDK 102 件、Web 12 件、SDK 単体の Hello とカウンター例が成功 |
| サンプル | 11 件とも lint と format の検査に合格。ガイドの TSX と設定の実行、同一操作の PNG 比較、失敗時のファイル保護も確認 |
| モバイルの画面 | [同梱版の統合テスト](mobile-testing.md) で iOS 26.5 と Android API 37 の各 8 サンプルが成功。文字とボタンの識別、画面の回転、復帰、英数字入力、消去、遷移、保存の復元、選色、2 本指の操作、日本語の編集、通知の許可と拒否を確認。iOS は画面操作 9 件とテストホスト 2 件、Android は画面操作 9 件とアプリ内の API 検査 5 件 |
| ホストの追加検査 | macOS は 8 通り、iOS は 16 通り、Android は 32 通りの同梱用 feature で Clippy が成功。Android は開発版と同梱版 32 通りの JNI 試験も成功 |
| 同梱版 | 4 環境 × 3 設定で作成と内容検査が成功。検査には [Web](../scripts/verify-web.ts) と [ネイティブ](../scripts/verify-runtime.ts) の既知の開発用識別子の照合を含む |

## 仮想端末での再試験

Android の初回検査では通知を許可した後、拒否を試すアプリのインストール前に ADB が応答しなくなりました。エミュレーターの記録にハング検出がありました。Pixel 10 Pro、API 37 の AVD をソフトウェア描画、仮想カメラ、スナップショットなしで再起動し、[全 9 件と API 検査](mobile-testing.md) を最初から実行しました。成功後に検査用 APK を外し、エミュレーターを終了しました。

iOS 27.2 の初回検査では「旅の一枚」の非対応表示を含む 7 件が通った後、「星を結ぶ」の終了時に XCTest がクラッシュ報告の待機を続けました。別に作った同じ OS の端末でも非対応表示の確認を終えた後に 3 分で時間切れになり、続くカウンターでも終了処理が進みませんでした。原因は未確定です。この実行を一式の成功数に含めていません。iPhone 17e、iOS 26.5 の新規端末で全 9 件、入力と支援技術の 2 件が通りました。テスト後は検査用のシミュレーターだけを削除しました。

## おおよその位置の一回取得

[いまの座標](../examples/location/src/App.tsx) を `--optimize size` で作成しました。位置情報を有効にした Android APK の権限は `ACCESS_COARSE_LOCATION` の一件だけでした。[使用と設定の比較](../scripts/verify-android-location.ts) で APK の署名、16 KB 整列、権限、DEX を照合しました。SDK を使わない場合、使っても設定がない場合、代役だけの場合は測位クラスと権限の両方が省かれました。

Android API 37 の [検査専用アプリ](../scripts/mobile/android/RuvoChecks.java) で起動、押下後にだけ開く許可画面、拒否後の表示と未許可状態を確認しました。[JVM と JNI](../crates/ruvo-shell-android/tests/java/dev/ruvo/shell/JniTest.java)、[QuickJS と JavaScriptCore](../crates/ruvo-engine/tests/location.rs) には架空の値を渡し、正常終了、無効な座標、古い要求、時間切れ、中止、復帰を検査しました。実際の位置を収集していないため、実機での測位速度、精度、電力消費は未測定です。

Web の同梱版は[架空の座標を返す代役](../scripts/web/location-fixture.js)を置いた一時コピーで操作しました。北緯・西経の表示と消去、拒否、中止、時間切れ、南緯・東経の再取得を順に確認し、五回とも監視を解除しました。320 × 568 と 640 × 360 でも座標と操作ボタンが収まりました。

位置を取得するサンプルの Android APK は 4,674,164 B、ディスク使用量は 4,568 KiB でした。ホストをビルドしたときの `/usr/bin/time -lp` は 5.81 秒、最大 RSS 401,997,824 B、再利用時は 1.01 秒、179,077,120 B でした。Web は 818,319 B、844 KiB、5.24 秒、336,281,600 B でした。各 1 回で他の検査と並行した値です。Android の位置取得はアプリごとの権限を持つ同梱版に限定したため、位置を利用中の開発版での更新時間はありません。

位置の追加が開発版の更新に影響しないかは、位置を使わないカウンターで確認しました。[保存から描画確認まで](../benchmarks/hot-reload.mjs) を API 37 の仮想端末で、ほかの検査を止めて各 60 回、3 回繰り返しました。中央値は CSS が 33.96〜34.24 ms、TSX が 53.81〜56.11 ms、p95 は CSS が 40.58〜42.13 ms、TSX が 66.39〜69.47 ms でした。

## 固定の JSX と末端の再利用

[解析](../crates/ruvo-compiler/tests/ui.rs) では別名、同名の引数、子孫の式、遅延先、変換失敗からの復旧と削除を確認しました。[SDK](../packages/ruvo/test/static-ui.test.ts) では数値、キー、属性、入力欄、再購読、アクセサー、列挙されない子を扱います。Web の配布版では 320 × 568 と 640 × 360 の間で画面を変え、増加、減少、負の数、日本語のリセットと 0 への復帰を確認しました。

`d16dc1f` からカウンターの配布 JS は 24,003 B から 25,993 B に増えました。[リストの比較](benchmarks.md) では 1,000 ラベルのうち末尾のカウンターだけを変えたとき、両エンジンで JS 更新時間の中央値が半分以下になりました。次は既存のホストを再利用し、`--optimize size` で各 1 回ビルドした結果です。作成時間と最大 RSS は `/usr/bin/time -lp`、ディスク使用量は `du -sk` で測定しました。

| 対象 | ファイル合計 | 作成時間 | ビルド時の最大 RSS | ディスク使用量 |
|---|---:|---:|---:|---:|
| macOS | 2,473,455 B | 0.59 秒 | 157,646,848 B | 2,428 KiB |
| iOS シミュレーター | 2,455,339 B | 0.27 秒 | 157,532,160 B | 2,408 KiB |
| Android arm64 | 4,645,491 B | 0.56 秒 | 154,779,648 B | 4,540 KiB |
| Web | 803,162 B | 0.23 秒 | 156,434,432 B | 832 KiB |

[保存から描画確認まで](../benchmarks/hot-reload.mjs) を各 30 回測定しました。CSS と TSX の中央値は Mac で 26.47 ms と 49.23 ms、Web で 31.26 ms と 42.08 ms でした。カウンター 1 万回更新後のテストプロセスの RSS は QuickJS 14,112 KiB、JavaScriptCore 66,016 KiB です。この変更ではモバイルの更新時間を再計測していません。

## 数値補間の使用判定

`ac456a8` を基準に 10 例の `ruvo inspect --json` を比較しました。[補間を使う例](../examples/motion/src/App.tsx) を除く 9 例では配布 JS がそれぞれ 4,299 B 減りました。カウンターは 28,302 B から 24,003 B になりました。補間を使う例は接続と破棄の処理を含めて 28,999 B から 29,409 B に増えました。全例で `nativeFeatures` と `lazyModules` は変更前と同じでした。

カウンターと補間の同梱版を各 4 環境向けに生成し、JS 本体がそれぞれのアプリ内で 4 環境とも同一であることを照合しました。Web で増減、リセット、補間とばねの進行・完了・リセットを操作しました。カウンターの `--optimize size` でホスト再利用時の 1 回分の結果です。APK は圧縮・整列・署名による差を含みます。

| 対象 | 変更前 | 変更後 | 作成時間 | ビルド時の最大 RSS | ディスク使用量 |
|---|---:|---:|---:|---:|---:|
| macOS | 2,475,764 B | 2,471,465 B | 0.27 秒 | 160,104,448 B | 2,424 KiB |
| iOS シミュレーター | 2,457,648 B | 2,453,349 B | 0.26 秒 | 151,175,168 B | 2,404 KiB |
| Android arm64 | 4,645,491 B | 4,629,107 B | 0.54 秒 | 151,388,160 B | 4,524 KiB |
| Web | 805,471 B | 801,172 B | 0.22 秒 | 151,355,392 B | 828 KiB |

[保存から描画確認まで](../benchmarks/hot-reload.mjs) を各 30 回測定しました。CSS と TSX の中央値は Mac で 32.53 ms と 50.40 ms、Web で 33.24 ms と 43.52 ms でした。カウンター 1 万回更新後のテストプロセスの RSS は QuickJS 13,856 KiB、JavaScriptCore 59,456 KiB でした。[追加・削除の検査](../crates/ruvo-engine/tests/animation.rs) は背面での初回評価と復帰、途中での削除、再追加も含みます。この変更ではモバイルの保存時間は再計測していません。

## 遅延評価の検査

[コンパイラ](../crates/ruvo-compiler/tests/lazy.rs) と [両 JS エンジン](../crates/ruvo-engine/tests/lazy.rs) で、初回評価の順序、並行した読み込み、共有と循環、例外の再利用、古い処理の中止、修正後の復旧を検査しました。`ruvo inspect --root examples/device --json` では 14 モジュール中 `src/values.ts` の 1 件だけが遅延評価の対象でした。

[和の色見本](../examples/device/src/App.tsx) の Web 同梱版を 320 × 568 と 640 × 360 で開き、数値表示中の選色と色名への復帰を確認しました。開発用の一時コピーでは、数値を開く前と開いた後に変換処理を保存し、茜色の選択を保ったまま表示が切り替わりました。例外後の修正では変換 32 ms、Web エンジンの反映 0.40 ms を 1 回観測しました。保存から画面表示までの総時間は測っていません。TS2322 の診断中は直前の値が残り、修正後に藤紫を選択できました。

`/usr/bin/time -lp target/release/ruvo build web --root examples/device --optimize size` の対象を替えて各 1 回計測しました。既存ホストを再利用し、成果物は CLI のファイル合計、ディスク使用量は `du -sk` を記録しました。

| 対象 | 作成時間 | ビルド時の最大 RSS | 成果物 | ディスク使用量 |
|---|---:|---:|---:|---:|
| Web | 0.27 秒 | 163,299,328 B | 817,421 B | 844 KiB |
| macOS | 0.54 秒 | 175,144,960 B | 2,487,714 B | 2,440 KiB |
| iOS シミュレーター | 0.36 秒 | 165,265,408 B | 2,486,244 B | 2,436 KiB |
| Android arm64 | 0.81 秒 | 171,786,240 B | 4,645,492 B | 4,540 KiB |

この変更で更新した JS 実行環境を使い、カウンターを各 1 万回差し替えました。テストプロセスの終了直前の RSS は QuickJS 14,000 KiB、JavaScriptCore 61,040 KiB でした。各端末上での初回評価の時間や JS の分割配信による差は未測定です。今回は JS を分割せずに同梱しています。

## キャッシュ管理の検査

[CLI のテスト](../crates/ruvo-cli/tests/cache.rs) で、空の保存先、容量の集計、ビルド種類ごとの保護、同時利用、破損、リンクを調べました。実際の `dev` の実行中は照合が成功し、整理の実行は拒否されました。一時領域にビルド済みのヘッドレス用ホストを 2 世代分コピーし、`cache headless --prune --limit-mib 0 --apply` で 14,543,072 B から 7,271,536 B に減らしました。`cache --verify` が成功し、`test --frozen` で再構築せずカウンターの増減とリセットを確認しました。

普段使う保存先では読み取りと候補の確認だけを行いました。計測時点で 331 件のホストが 1,511,880,283 B、マニフェストと Cargo 中間生成物も含めたファイル長の合計が 11,140,040,137 B でした。`/usr/bin/time -lp target/release/ruvo cache --prune --json` を一度実行し、照合と計算が 3.51 秒、最大 RSS が 8,323,072 B でした。目標 1 GiB で 91 件、440,176,420 B が候補になり、`applied` は `false` でした。OS が割り当てた実際の領域とは異なるため [容量の定義](setup-and-cache.md) も参照してください。

## 履歴と戻る操作の検査

[読書ノート](../examples/navigation/src/App.tsx) で iOS の画面中央からのドラッグと左端から画面幅の約 13 % までの移動は、詳細画面を保ちました。左端から約 72 % まで動かすと編集画面、詳細画面の順に一画面ずつ戻りました。Android はシステムの戻る操作を含む保存、復元、削除の検査に成功しました。右から左に読む向きの操作は [Rust の単体検査](../crates/ruvo-shell-ios/src/back.rs) で方向を逆にした入力を使いました。右端からの操作を実際の画面で試す検査は含みません。

[支援技術の検査](../scripts/mobile/ios/NavigationTests/NavigationTests.swift) では、`accessibilityActivate` で本とメモを開き、タイトルとボタンの `accessibilityPerformEscape` で戻れました。タブの先頭、隠れたボタン、破棄後のタイトルは `false` を返しました。VoiceOver の音声やジェスチャーの認識は未検証です。

`/usr/bin/time -lp target/release/ruvo build ios --root examples/navigation --optimize size` と同じ条件で各対象のビルド済みホストを再利用し、一回ずつ測定しました。別のビルドと画面の検査が並行しており、単独での性能比較には使えません。

| 対象 | 作成時間 | ビルド時の最大 RSS | 成果物 | ディスク使用量 |
|---|---:|---:|---:|---:|
| macOS | 2.48 秒 | 185,810,944 B | 2,578,624 B | 2,528 KiB |
| iOS シミュレーター | 3.01 秒 | 184,057,856 B | 2,560,450 B | 2,512 KiB |
| Android arm64 | 2.18 秒 | 180,387,840 B | 4,776,562 B | 4,668 KiB |
| Web | 0.76 秒 | 174,997,504 B | 840,036 B | 868 KiB |

同梱版には開発用通信がないため、画面操作時の差し替え時間は測っていません。反復検査はカウンターで各 1 万回実行し、最後に読み取ったテストプロセスの RSS は QuickJS で 14,000 KiB、JavaScriptCore で 59,424 KiB でした。アプリ起動時の常駐メモリと測定条件が異なります。

## 写真のプレビューを使うアプリの計測

[旅の一枚](../examples/camera/src/App.tsx) を `/usr/bin/time -lp target/release/ruvo build android --root examples/camera --optimize size` で作成し、対象名を替えて各環境で一回ずつ測りました。二回目はビルド済みホストを再利用しました。各時間には型検査と梱包が含まれます。初回にも Cargo の中間生成物があり、別のビルドと同時に走っています。クリーンビルドや統計上の代表値としては使えません。

| 対象 | ホスト再構築時 | 再利用時 | 再利用時の最大 RSS | 成果物 | ディスク使用量 |
|---|---:|---:|---:|---:|---:|
| macOS | 15.21 秒 | 0.64 秒 | 173,850,624 B | 2,491,628 B | 2,444 KiB |
| iOS シミュレーター | 14.36 秒 | 0.44 秒 | 171,311,104 B | 2,473,534 B | 2,424 KiB |
| Android arm64 | 5.73 秒 | 0.77 秒 | 167,460,864 B | 4,670,069 B | 4,564 KiB |
| Web | 16.53 秒 | 0.34 秒 | 165,445,632 B | 821,333 B | 848 KiB |

`aapt2 dump permissions` で同梱版の APK に権限要求がないことを確認しました。iOS と macOS は非対応時の表示を含む同梱版です。実際の撮影中のメモリはカメラを開いていないため未測定です。同梱版では保存時の差し替えを行いません。開発用のカウンターを別途 1 万回更新し、テストプロセスの最終 RSS は QuickJS で 13,984 KiB、JavaScriptCore で 60,000 KiB でした。

## 通知サービスの応答がない場合

作成直後の iOS 27.2 シミュレーターで、通知設定の照会が返らない事例がありました。アプリを一度開き直しても改善しない場合があります。アプリ側では許可を推測せず、8 秒で照会を終了して手動で再確認できるようにしました。[QuickJS と JavaScriptCore の検査](../crates/ruvo-engine/tests/notifications.rs)では、二回の失敗、古い回答の破棄、三回目の復旧を確認します。端末側の準備状況は [XCTest](mobile-testing.md) の事前照会で区別します。通知の二件を単独で実行したとき、事前照会を含めて最初のアプリを開き始めるまで 41.35 秒でした。

## 作業ツリー外からの再検証

通知を含む `97d58b4` を `git archive` で一時フォルダに展開し、`npm ci` 後に `CARGO_BUILD_JOBS=4` で `scripts/verify.sh` を実行しました。空の Cargo 出力先で全体の検査は 417.67 秒、最大 RSS は 1,822,064,640 B でした。検査後の `target` は 6,956,556 KiB、SDK の `node_modules` は 26,128 KiB でした。コンパイラやダウンロード済み依存のキャッシュは共有しています。

撮影とキャッシュ整理を含む `03fc9c2` を同じ方法で検査し、全項目が成功しました。所要時間は 186.60 秒、最大 RSS は 1,977,417,728 B でした。検査後の `target` は 7,011,308 KiB、SDK の `node_modules` は 26,128 KiB でした。実行時のマシン負荷や外部のキャッシュが異なるため、時間の差から変更の効果は判断できません。

## ローカル通知を使うアプリの計測

[お茶の時間](../examples/notifications) を `/usr/bin/time -lp target/release/ruvo build ios --root examples/notifications --optimize size` で作り、Android、macOS、Web も対象名を替えて一回ずつ計測しました。ホストのビルド済みキャッシュを利用しています。最大 RSS はビルド時に `time` が報告した値です。成果物の合計は CLI の表示、ディスク使用量は対象ごとの `du -sk` の値を使います。

| 対象 | 作成時間 | ビルド時の最大 RSS | 成果物 | ディスク使用量 |
|---|---:|---:|---:|---:|
| iOS シミュレーター | 0.74 秒 | 161,611,776 B | 2,486,726 B | 2,436 KiB |
| Android arm64 | 1.89 秒 | 157,122,560 B | 4,670,067 B | 4,564 KiB |
| macOS | 0.73 秒 | 162,955,264 B | 2,504,884 B | 2,456 KiB |
| Web | 0.56 秒 | 164,544,512 B | 816,052 B | 844 KiB |

この検査には開発用の通信が入らない同梱版を使いました。通知の操作中のメモリは OS の許可画面も動作するため切り分けておらず、保存から更新までの時間は開発版の[カウンターの計測](benchmarks.md)に記録しています。

## 機能を省いたときの容量

`ruvo build` の `--optimize size` で同じカウンターを比較しました。端末操作の追加直後（`f19025b`）から、配布する SDK に合わせてネイティブ処理を選択する変更（`5edafe0`）までの比較です。後続の iOS アクセシビリティ修正は含みません。容量は CLI が報告したファイル合計で、Android はローカル署名と整列後の APK です。

| 対象 | 選択前 | 選択後 | 減少量 |
|---|---:|---:|---:|
| macOS | 2,542,255 B | 2,475,359 B | 66,896 B |
| iOS シミュレーター | 2,524,203 B | 2,440,763 B | 83,440 B |
| Android arm64 | 4,739,700 B | 4,629,108 B | 110,592 B |

## 配布物に残る情報の検査

2026-12-26 に Linux x86_64 で、テスト用のアプリと [examples/session](../examples/session) を使って調べました。本物の証明書、署名鍵、外部の署名サービスは使っていません。

| 対象 | 作って調べたこと | 結果 |
|---|---|---|
| Web | [配布物の検査](../crates/ruvo-cli/tests/distribution.rs) 6 件、[verify-web.ts](../scripts/verify-web.ts)、Chromium で起動してログイン操作 | 開発用の接続、ソースマップ、コメント、絶対パスはない。起動時のエラーもない |
| Web の対応表 | `--symbols` の有無で配布物を比較し、対応表から 3 か所の位置を戻した | 配布物は同じ。元のファイルと行に戻った |
| Linux | 実行ファイルの記号、文字列、共有ライブラリを読み、仮想の画面で起動 | 記号とデバッグ情報はない。5 秒後も動作し、最初の画面を表示した |

Linux では、同梱の QuickJS の C のコードから、ビルドした人のキャッシュの絶対パスが 4 種類見つかりました。C のコンパイラーにもパスの置き換えを渡して除き、同じ検査に加えました。パスに空白を含む環境と、MSVC でコンパイルする Windows では、C のコードのパスが残る可能性があります。

開発版と配布版の違いは次のとおりです。

| 項目 | 開発版 | 配布版 |
|---|---|---|
| 開発サーバーとの接続、差し替え | ある | ホストに含めない |
| Web のホストの JS と CSS | 読める形 | 圧縮する。19 ファイルの合計は 121,081 から 53,549 バイト、gzip では 46,909 から 20,684 バイト |
| 絶対パス、記号 | 残す | 除く |
| 対応表 | 画面と端末の表示に使う | `--symbols` で、公開しない場所に別に作る |

Linux の配布物は 12,136,427 バイトで、実行ファイルが 12,061,864 バイトです。

次は確かめていません。

- macOS と iOS の配布物、コード署名とその検証、Windows の配布物と署名: この環境では作れません。
- Android の配布物、apksigner による署名の検証、Java のデバッグ情報を除く指定の結果: Android SDK がありません。
- Linux には、実行ファイルの署名の仕組みを用意していません。
- 複数の OS の版での起動、長時間の使用、難読化の強さ。解析を防ぐものとしては扱いません。

## Miri と Sanitizer

[初期仕様](initial-specification.md) 第 36 章の Miri と Sanitizer の記録です。**すべての対象は終わっていません。** 境界ごとの所有者、解放の時点、終わった後に届く結果の扱いは[ネイティブとの境界](decisions/native-boundaries.md)にあります。

### 2026-12-26 の再検査

Linux x86_64、nightly の cargo 1.103.0（2026-12-22）、clang で実行しました。製品のビルドに使う版は変えていません。

```sh
rustup toolchain install nightly --component miri,rust-src --profile minimal
scripts/verify-memory.sh miri      # 10 分以上かかる
scripts/verify-memory.sh address
```

| 検査 | 対象 | 成功 | 失敗 | 対象外 |
|---|---|---:|---:|---:|
| AddressSanitizer | js-quickjs、desktop（`native`）、storage、websocket、engine、protocol、platform、svg | 367 | 0 | 6 |
| Miri | protocol、platform、storage、shell-web の `edit` と `text`、android-package の単体、desktop の C++ の受け口 | 49 | 0 | 0 |

- AddressSanitizer では QuickJS の C のコードも計測しました。メモリの誤りと漏れの報告はありません。スタックの上限は製品のままで、テストのスレッドだけ `RUST_MIN_STACK` で広げています。対象外の 6 件は、`#[ignore]` の付いた長いテストなどで、実行していません。
- 初回は位置情報の時間切れのテストが 1 件失敗しました。JS の時計が実際の経過時間も足すのに、テストの余裕が 1 ミリ秒しかなかったためです。製品の問題ではなく、余裕を広げて成功しました。
- Miri で完了しなかったものは、shell-web の `font_file`（15 分で打ち切り）、websocket（テストの 10 秒の期限に間に合わない）、android-package の `sdk`（プロセスの起動を実行できない）です。成功には数えていません。
- 計測していないもの: Apple と Windows と Android のホスト、JavaScriptCore、JNI、アプリの C++ と Swift、GPU。ThreadSanitizer も再実行していません。

次の結果は 2026 年 12 月 24 日（日本時間）に途中で止めた検査のもので、今の main では確認していません。

### Miri

Linux x86_64、rustc 1.103.0-nightly（2026-12-22）、`MIRIFLAGS=-Zmiri-disable-isolation cargo +nightly miri test -p <クレート>` です。対象のコードは `df15933` から `29d35bb` までの main です。

| 対象 | 結果 |
|---|---|
| ruvo-protocol、ruvo-platform、ruvo-shell-web、ruvo-engine の単体テスト | 成功 |
| ruvo-storage | 成功。Miri は遅いため、完了を待つ上限を Miri のときだけ 600 秒にしました |
| ruvo-render-cpu | 画素のテスト 6 件中 1 件が成功。4 件は vello_cpu 0.5.0 が内部の作業領域を `u32` として読むときに、Miri が割り当てた位置の整列が足りず停止しました。通常の確保では起きていません。文字の 1 件は fontconfig の呼び出しに Miri が対応していません |
| ruvo-compiler | 単体 3 件は成功。`rejects_external_symlink_after_success` で、lightningcss 1.0.0-alpha.72 の `values/string.rs:65` が Stacked Borrows（実験中の規則）の違反と報告されて停止しました。呼び出し元は `crates/ruvo-compiler/src/style.rs` です。原因の切り分けと残りのテストは未実施です |
| ruvo-android-package | 未実行 |
| QuickJS や OS の API を呼ぶテストとホスト | 対象外。Miri は外部の C の関数を実行できません |

### Linux の Sanitizer

`29d35bb` を複製し、`RUSTFLAGS=-Zsanitizer=address CC=clang CFLAGS=-fsanitize=address` と `--target x86_64-unknown-linux-gnu` で実行しました。対象は protocol、platform、storage、engine、js-quickjs、text-parley、render-cpu、compiler、dev-client、shell-headless、shell-web、cli、android-package です。

- AddressSanitizer（LeakSanitizer は既定のまま）は 295 件成功、失敗 0、対象外 9 で、メモリの誤りの報告はありません。QuickJS の C コードも計測対象で、C のスタックの検査は切っていません。
- そのままでは QuickJS のスタックの上限 1 MiB を超え、`Maximum call stack size exceeded` で多数のテストが失敗します。上の結果は、複製の中だけで `STACK_SIZE` を 8 MiB にし、`RUST_MIN_STACK=67108864` を指定した値です。製品のコードは変えていません。
- ruvo-cli の `dev web` のテストには、nightly にも `wasm32-unknown-unknown` が必要です。
- ThreadSanitizer（`-Zsanitizer=thread -Zbuild-std`）は ruvo-storage と ruvo-dev-client の 22 件が成功し、競合の報告はありません。ほかのクレートは未実行です。
- Rust の標準ライブラリは AddressSanitizer の計測対象外です。

### Apple の AddressSanitizer

Mac の担当の報告です。`df15933`、rustc 1.100.0、aarch64-apple-darwin で、ruvo-js-jsc、ruvo-render-apple、ruvo-notifications-apple、ruvo-shell-macos、ruvo-js-quickjs、ruvo-engine の 158 件が成功、失敗 0、対象外 2 で、メモリの誤りの報告はありません。初回は QuickJS の 17 件が同じスタックの上限で失敗し、成功した実行では C のスタックの検査と、関数から戻った後の使用の検査を切っています。iOS ホスト、画面の操作、LeakSanitizer、ThreadSanitizer、Main Thread Checker は未実施です。

## 対象外

実機のタッチと音声読み上げ、異なる機種での IME、長時間の温度変化は確認していません。安定版の Rust ツールチェーンで検証したため、Miri や nightly のサニタイザーによる判定は含みません。ホスト別の差は [対応表](platform-support.md)、処理時間とメモリの観測方法は [ベンチマーク](benchmarks.md) にまとめています。

## OS ごとの確認 (2026-12-26)

クラウドの Linux x86_64 (仮想の画面) と、Mac (macOS 27.2.1、Apple Silicon、Xcode 27.3、iOS 27.2 シミュレーターの iPhone 18 Pro と iPhone Duo、Android 17 の AVD Pixel_10_Pro) で調べました。実機は使っていません。手順は [OS ごとの確認手順](os-checks.md) です。

Mac の確認では、npm の SDK が 0.1.12、CLI が 0.1.14 のため新しいアプリの型検査が失敗し、一時アプリの SDK を同じコミットのものに差し替えました。

| 対象 (コミット) | コンパイル | 起動 | 画面操作 | 配布版の起動 |
|---|---|---|---|---|
| macOS (`33a5a219`) | 成功 | 成功 | 更新、型エラー、復旧は成功。ウィンドウ内のボタンと大きさの変更は未実施 (ウィンドウを手前に出せなかった) | 成功 (日本語と終了を含む) |
| iOS シミュレーター (`33a5a219`、`8dd29d6c`) | 成功 | 成功 | 下の表 | 成功 |
| Android エミュレーター (`33a5a219`) | 成功 | 成功 | 10 項目と回転、更新、復旧が成功 | 成功 |
| Web (`23de4d8`) | 成功 | 成功 | 増加、日本語、更新、復旧、320 × 568 が成功 | 増加、減少、リセットが成功 |
| Linux (`23de4d8`、`8b947768`) | 成功 | 成功 | X11 で増減、リセット、日本語、更新、復旧、360 × 600、終了が成功 | X11 と Wayland で起動 |
| Windows (`23de4d8`) | mingw のクロスコンパイルだけ成功 | 未実施 (Wine がこの環境で動かなかった) | 未実施 | 未実施 |
| headless (`23de4d8`) | 成功 | 成功 | 増加、リセットの検査が成功 | 対象外 |

iOS の画面の検査 (`verify-ios.ts`) の結果です。

| 検査 | 結果 |
|---|---|
| counter、navigation、input (iPhone 18 Pro、`8dd29d6c`) | 画面テスト 3 件、日本語変換 (`InputTests`)、支援技術の「閉じる」(`NavigationTests`) が成功 |
| touch、device、preferences、notifications、denied (iPhone 18 Pro、`33a5a219`) | 成功 |
| camera の写真選択 (`testPhotoPicker`、iOS 27.2 と 26.5) | 成功。利用目的の文を外した複製で、取り消し、選択、長辺 640 への縮小、表示、消去を確認 |
| camera のカメラ (`testCamera`、iOS 27.2 と 26.5) | 拒否と取り消しまでは確認。シャッターを押しても確認画面が出ず失敗する。Ruvo を使わない UIKit アプリでも同じ (27.2 で確認) ため、シミュレーターの制限と考えられる。撮影した写真の表示と消去は未確認 |
| secrets (`testSecrets` と開発版の 2 件、iOS 27.2 と 26.5) | 成功 |
| counter、input、navigation の回転や表示 (iPhone Duo、`33a5a219`) | 失敗。横向きにしても画面が 466 × 678 のまま。検査は番号の付いた機種を先に選ぶように直した |

`scripts/verify-runtime.ts` は、SDK の中の文字列 `eval` を開発用のコードと誤って判定していました。呼び出しだけを調べるように直し、`8b947768` の macOS と iOS の同梱版で成功しました。

値と秘密の扱いは次のとおりです。`publicEnv` は調べた版にないため未実施です。

| 対象 | SecureStorage |
|---|---|
| Android | 可否、架空の値の保存、読み出し、削除が成功 |
| iOS シミュレーター | 同梱版と開発版で、架空の値の保存、読み出し、アプリ再起動後の読み出し、削除が成功 (`verify-ios.ts`)。以前はキーチェーンの権限がなく `-34018` で `unavailable` だった。実行ファイルに権限を埋め込んで直した |
| macOS | 未実施 (開発に使う Mac のキーチェーンに書き込むため) |
| Web、Linux | `isAvailable()` は `false`。保存は失敗し、Web の `localStorage`、`sessionStorage`、IndexedDB、Cookie と、Linux のデータ保存先に値は残らない |

### ファイル監視テスト

以前の `batches_saves_and_reports_deletes` は、保存が 1 回にまとまり、削除の通知に前の保存が混ざらないことを期待していました。

| 環境 | 単独 | 並列 | 観測 |
|---|---|---|---|
| Linux (inotify、`23de4d8`) | 500 回で失敗 0 (うち 200 回は CPU に負荷) | bin テスト全体 100 回で失敗 0 | 期待どおり |
| macOS (FSEvents、`33a5a219`) | 100 回で失敗 3 | 50 回で失敗 3 | 最初が `a.tsx` だけ、削除後が `b.css`、削除後が `a.tsx` と `b.css` |
| macOS (分割後、`8b947768`) | 100 回で失敗 0 | 50 回で失敗 0 | |

FSEvents は通知を分けたり、遅れて重ねて届けたりします。開発サーバーでは変換が 1 回増えるだけなので、監視の動きは変えていません。集約の条件は時刻を渡すテストで、OS の通知は届いたパスの集合で調べます。`.` で始まる名前のファイル (`.env` など) は監視の対象外です。

### Windows と Linux の動画と音声

2026-12-26 に、合成した 3 秒の mp4（320 × 180、H.264 と AAC）と 2 秒の wav で調べました。通知の順番は `scripts/verify-video-desktop.ts` で検査できます。

| 対象 | 結果 |
|---|---|
| Linux（仮想の X11 と Wayland） | 動画の再生、`contain`、`cover`、`fill`、スクロールでの切り抜き、繰り返し、位置の移動、2 倍速、終了の通知を確認 |
| Linux（X11、失敗の扱い） | 壊れたファイルは `corrupt`、H.264 のデコーダーがないと `unavailable`、GStreamer がないと `isVideoAvailable()` が `false` |
| Linux（音声） | wav の準備、再生、2 倍速、終了の通知を確認。音は聞いていない |
| Windows | `x86_64-pc-windows-gnu` 向けのコンパイルとリンクだけを確認。再生、映像の位置、音は未確認 |

https の動画、4K などの大きな動画の重さ、実機の Linux は未確認です。

## ワークスペース全体の検証 (2026-12-26)

`528fb169` で見つかった問題を直し、必須の検査をやり直しました。Linux はクラウドの x86_64、Mac は macOS 27.2.1 (Apple Silicon、Xcode 27.3) です。Rust は 1.100.1 です。

| 検査 | 修正前 | 修正後 |
|---|---|---|
| Mac の Clippy とテスト (ワークスペース全体) | `ruvo-shell-linux` が E0432 で停止 | Clippy 警告 0、テスト 853 件成功、対象外 18 件 (`be656208`) |
| Linux の Clippy とテスト (ワークスペース全体) | 成功 | Clippy 警告 0、テスト 829 件成功、対象外 18 件 (`be656208`) |
| Linux ホストの配布用の構成の Clippy | `needless_return` で失敗 | 警告 0 |
| `css_warnings` | 日本語でプロパティ名と候補が消えて失敗 | 成功 |
| `distribution` | 2 件失敗。main の途中の版では、検査用のアプリが `ruvo/clock` を解決できず全件失敗 | Linux 7 件、Mac 6 件が成功 |
| Web の JS の単体テスト | 英語の環境で 1 件失敗 | 日本語と英語で 19 件ずつ成功 |

各ホストの開発用と配布用の構成です。「Clippy」は起動していないことを示します。

| ホスト | 確かめた範囲 | 確かめていない範囲 |
|---|---|---|
| macOS、iOS (シミュレーター向け)、Android (arm64)、Web (wasm) | 両方の構成の Clippy。Web は配布物の作成も成功 | この検証での起動と画面操作 |
| Linux | 両方の構成の Clippy と配布物の作成 | この検証での起動と画面操作 |
| Windows | 両方の構成の Clippy。範囲は [ホストの README](../crates/ruvo-shell-windows/README.md#コンパイラの種類) | Windows 上のビルド、MSVC と GNULLVM のリンク、起動、テストの実行 |

## Windows の操作部品とダイアログ (2026-12-27)

Linux 上で、mingw でビルドした開発用のホストを Wine で動かした結果です。手順は [OS ごとの確認手順](os-checks.md) にあります。

| 対象 | 結果 |
|---|---|
| 起動、描画、スクロール、部品の切り抜きと背景 | 成功 |
| `Checkbox`、`Radio`、`Slider`、`Stepper`、`Progress`、選択、候補つきの入力欄、日付と時刻の欄、暦、ボタン | 表示と操作に成功 |
| 警告、確認、文字の入力、一覧、メニュー、日付、時刻、色のダイアログと、アプリからの取り消し | 成功 |
| 本物の Windows、MSVC でのリンク、暗い配色の部品、読み上げ、日本語入力、倍率の違う画面 | 未確認 |
