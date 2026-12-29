# 撮影とプレビュー

[旅の一枚](../../examples/camera/src/App.tsx) は Android と iOS の撮影画面、Web の画像選択を一つの API から利用します。撮影や選択はボタンを押した時だけ始まります。SDK は写真を保存・送信しません。端末のカメラアプリが原本を保存するかどうかは、そのアプリの動作と設定によります。

## カメラを開かずに処理を試す

次のコードを `src/App.tsx` に置くと、利用が拒否された時の表示を試せます。`createCameraMock` は OS の許可設定を変えません。

```tsx
/** 撮影を許可しなかった場合の例。実際の写真を使わない。 */
import { Button, Text, View, state } from "ruvo";
import { DeviceError } from "ruvo/device";
import { createCameraMock } from "ruvo/testing";

const camera = createCameraMock("denied");

/** 拒否とその他の失敗を別々に表示する。 */
export default function App() {
	const status = state("");

	/** 押下ごとに一枚だけ依頼する。 */
	async function take() {
		try {
			const photo = await camera.capture();
			status.value = photo.width + " × " + photo.height;
			photo.release();
		} catch (error) {
			status.value = error instanceof DeviceError && error.code === "denied"
				? "撮影は許可されませんでした" : "写真を取得できません";
		}
	}

	return (
		<View>
			<Button onPress={take}>撮影を試す</Button>
			<Text>{status.value}</Text>
		</View>
	);
}
```

成功時のテストには `createCameraMock({ src: picture, width: 320, height: 160 })` を使います。`picture` には静的に import した同梱画像を指定します。`"cancelled"` などのエラーを指定でき、`"unavailable"` を渡したときだけ `isAvailable()` が `false` になります。

## 端末で利用する

```tsx
/** 使用する API と型。 */
import { Camera } from "ruvo/device";
import type { DeviceTask, Photo } from "ruvo/device";

/** 撮影の完了前でも取り消せるよう、呼び出し元に処理を渡す。 */
function take(): DeviceTask<Photo> | null {
	return Camera.isAvailable() ? Camera.capture() : null;
}
```

- `Camera.isAvailable()` は同期で機能の有無を返します。許可画面を出しません。利用可能でも撮影アプリが見つからず開始できない場合があります。
- `onPress` または `onLongPress` から直接 `const photo = await Camera.capture()` を呼びます。通知の申請・投稿と合わせ、一回の操作につき一つだけ受け付けます。Web ではブラウザが有効と認めた利用者操作も必要です。
- `Photo` は読み取り専用です。`width` と `height` の単位は画素で、長辺は最大 640 です。`<Image src={photo.src} alt="写真のプレビュー" />` と `object-fit: contain` を組み合わせて表示します。
- 画像が写真と同梱素材だけなら、[撮影例の設定](../../examples/camera/ruvo.config.ts)のように `remoteImages` を `false` にすると、動的な画像参照から推定される通信機能を配布版から省けます。
- `src` は一時的な参照です。保存、ログへの記録、外部への送信に使わないでください。新しい撮影が成功すると以前の参照を解放します。失敗した場合は前の一枚を維持します。
- 使い終わったら `Image` を画面から外し、`photo.release()` を呼びます。同じ参照に複数回呼べます。既に描画に使われている画像は、該当する `Image` を外すか `src` を更新するまで残ります。
- `const job = Camera.capture()` として保持すると、完了前に `job.cancel()` で受け取りを取り消せます。開いている OS の画面は利用者が閉じます。画面の終了時に中止する例は [App.tsx](../../examples/camera/src/App.tsx) にあります。

## 失敗したとき

[DeviceError](device.md) の `code` を調べます。失敗後に操作を自動で繰り返さず、理由を表示して利用者の操作を待ちます。

| code | 主な理由 |
|---|---|
| `unavailable` | 対応するホスト、撮影アプリまたはブラウザ機能がない |
| `denied` | 押下中でない、同じ押下で通知操作を始めた、OS やブラウザが許可しない |
| `busy` | 前の依頼または標準の撮影画面が残っている |
| `cancelled` | 利用者が選択をやめた、または結果の受け取りを中止した |
| `invalid` | Web で対象外のファイル形式を選んだ |
| `too_large` | 入力の容量、長辺または総画素数が上限を超えた |
| `corrupt` | 撮影結果にプレビューがない、または画像のヘッダーや寸法が不正 |
| `io` | その他の OS、デコードや変換の失敗 |

## 環境による違い

| 環境 | 操作と制限 |
|---|---|
| Android | 標準の撮影画面に依頼し、返された縮小画像だけを使います。元の寸法が各辺 4,096 以内、総画素数が 4,194,304 以内に限ります。Ruvo は撮影用の権限や原本の保存先を要求しません。 |
| Web | 安全なコンテキストでファイルの選択と中止に対応するブラウザが対象です。背面カメラを希望する指定は端末によって無視されます。JPEG と PNG のみ、8 MiB 以内、各辺 8,192 以内、2,400 万画素以内。先頭 256 KiB で寸法を確認できる形式に限ります。 |
| iOS | 標準の撮影画面を開きます。初回は OS がカメラの許可を求め、拒否されると `denied` を返します。カメラのないシミュレーターと、カメラの利用目的の文を持たない開発用ホストでは、代わりに OS の写真選択を開きます。写真選択は選んだ一枚だけを受け取り、写真全体への許可は求めません。iPad では写真選択を吹き出しで開き、外側を押すと `cancelled` になります。現在 `ruvo build ios` で作れるのはシミュレーター版だけで、撮影画面と許可の流れは実機で未確認です。元の総画素数は 1 億画素以内です。 |
| macOS | ウィンドウに付けたシートでカメラの映像を表示し、「撮影」で一枚、「キャンセル」か Escape で `cancelled` を返します。初回は OS がカメラの許可を求め、拒否されると `denied` を返します。`Camera` を使う同梱版だけが対象で、カメラのない Mac と開発用ホストでは `isAvailable()` が `false` です。写真はファイルに保存しません。ビルド、実機での表示、許可の流れは未確認です。 |
| ヘッドレス | 非対応です。`isAvailable()` は `false` を返します。代役でアプリの分岐を試せます。 |

## iOS と macOS の利用目的の文

`Camera` を使うアプリを `ruvo build ios` か `ruvo build macos` で作ると、Info.plist に `NSCameraUsageDescription` を加えます。OS はこの文を許可の画面に表示します。使わないアプリには加えません。文は現在「ボタンを押したときに写真を一枚撮り、画面に表示します。」に固定で、アプリごとには変えられません。用途が異なる場合は、ビルドした `Ruvo.app` の Info.plist を書き換え、署名し直してください。macOS でサンドボックスか Hardened Runtime を有効にして署名する場合は、カメラの entitlement も必要です。

[macOS の同梱判定の検査](../../scripts/verify-macos-camera.ts) は、撮影を使うアプリだけに利用目的の文と AVFoundation の処理が入ることを確かめます。macOS でビルド済みの CLI を渡して実行します。まだ実行していません。

## 合成画像で Web 版を検査する

同梱版の一時コピーでだけ [画像選択の代役](../../scripts/web/camera-fixture.js) を使います。テスト用ページのタイトルが「合成画像テスト ｜ 旅の一枚」になったことを確認してから操作します。

```sh
ruvo build web --root examples/camera
work=$(mktemp -d)
cp -R examples/camera/dist/web/. "$work"
cp scripts/web/camera-fixture.js "$work/"
sed 's/src="main.js"/src="camera-fixture.js"/' examples/camera/dist/web/index.html >"$work/index.html"
python3 -m http.server 8000 --bind 127.0.0.1 --directory "$work"
```

ブラウザで `http://127.0.0.1:8000/` を開き「写真を選ぶ」、続けて「選び直す」を 3 回押します。横向き PNG、取り消し、不正な JPEG、縦向き JPEG の順です。結果は 640 × 320、同じ写真を保持、同じ写真を保持、320 × 640 です。「プレビューを消す」で絵に戻ります。確認後は Ctrl+C でサーバーを終了します。

[Android の合成画像試験](../mobile-testing.md) ・ [設計判断と参照した仕様](../decisions/camera.md)
