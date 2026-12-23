# おおよその位置を確認する

[いまの座標](../../examples/location/src/App.tsx) はボタンを押したときに一度だけ位置を求め、経緯線上に表示します。位置を記録したり、他のサービスへ送ったりしません。実際の位置を使わずに確認するには、最初に代役で試してください。

## 架空の測定値で試す

次のコードを `src/App.tsx` に置きます。代役は実際の位置や許可設定に触れません。

```tsx
/** 架空の測定値で緯度と経度の表示を確認する。 */
import { Button, Text, View, state } from "velix";
import { createLocationMock } from "velix/location-mock";

const location = createLocationMock({
	latitude: 12.346, longitude: -45.676, accuracy: 20, timestamp: 1234567,
});

/** 位置は画面に表示する間だけ保持する。 */
export default function App() {
	const label = state("未取得");

	/** 代役の返す値を二桁に丸めて表示する。 */
	async function show() {
		const position = await location.current();
		label.value = position.latitude.toFixed(2) + " / " + position.longitude.toFixed(2);
	}

	return (
		<View>
			<Button onPress={show}>座標を試す</Button>
			<Text>{label.value}</Text>
		</View>
	);
}
```

失敗を試すには `createLocationMock("denied")` や `createLocationMock("timeout")` を使い、`try` と `catch` で `DeviceError.code` を確認します。成功時には実際と同じ座標の検証と丸めを行います。

## 端末の位置を使う

```tsx
import { Location } from "velix/device";
```

| 呼び出し | 結果 |
|---|---|
| `Location.isAvailable()` | 環境が機能を提供するかを同期的に確認。許可は要求しません |
| `await Location.permission()` | 位置を取得せず、`granted`、`denied`、`prompt`、照会できない場合は `unknown` を返します |
| `await Location.current()` | 操作時に必要なら許可を求め、一件の `Position` を返します |

`current()` は `onPress` などの操作の中から、他の非同期処理を待つ前に呼びます。照会と取得はそれぞれ一件だけ待機でき、どちらも返された `DeviceTask` の `cancel()` で中止できます。中止した直後から、同じ操作の中でも次の要求を始められます。OS やブラウザの許可画面がすでに開いている場合、その画面を閉じたり決定を取り消したりすることはできません。

`Position` の `latitude` は北を正、`longitude` は東を正とした 0.01 度単位の値です。`accuracy` は測位元の水平精度に座標を丸める分の余裕を加えたメートル数、`timestamp` は取得時の Unix 時刻（ミリ秒）です。位置は概算です。丸めた値でも個人の行動に関わる情報なので、必要がなくなったら手放してください。

| `DeviceError.code` | 意味 |
|---|---|
| `denied` | 許可がない、利用者の操作がない、または背面での要求 |
| `unavailable` | 非対応、または位置を取得できない |
| `cancelled` | 中止、画面の終了や再読み込み。Android では、測位が終わったときに通知欄などでアプリがフォーカスを失っている場合も含む |
| `timeout` | 測位の時間切れ、照会が 5 秒、または許可待ちを含む取得が 30 秒を超えた |
| `busy` | 先に開始した要求が未完了 |
| `io` | 測位元の応答が不正、その他の失敗 |
| `invalid` | 代役に範囲外の値を指定 |

Web は安全なコンテキストでブラウザの位置情報 API が必要です。ブラウザの設定やページのポリシーでも拒否されます。高精度を要求せず、最初の応答、中止、背面への移行で監視を停止します。ブラウザや OS 自身が測位に使用するサービスはその環境に依存します。ブラウザ側が測位に対応しているかは `isAvailable()` で確認します。

## Android のアプリに組み込む

`velix.config.ts` に専用の `appId` と位置の利用を明示します。アプリのコードでは Web と共通の `Location` が使えます。

```ts
/** アプリ単位で概算の位置を選ぶ。 */
import { defineConfig } from "velix/config";
export default defineConfig({
	name: "いまの座標",
	appId: "dev.velix.examples.coordinates",
	permissions: { location: "approximate" },
});
```

```sh
velix inspect --json --root examples/location
velix build android --root examples/location --optimize size
```

Android 11（API 30）以降の同梱版で、アプリが `Location` の実装を含み、この設定がある場合にだけ、概算の位置を取得できます。位置情報を求めることをアプリ内で説明した上で、確認ボタンから `current()` を使ってください。端末で位置情報がオフの場合や利用できる測位元がない場合は `unavailable` を返します。OS が未選択と再確認可能な状態を区別できない場合があります。

共用の開発用 APK はアプリ間で権限を共有しないよう非対応です。`velix dev android` で試すには代役を使います。[理由と比べた方法](../decisions/location.md#android-の開発版での扱い) を記録しています。ヘッドレスでも `isAvailable()` が `false` になります。

## macOS と iOS のアプリに組み込む

設定は Android と同じです。`velix build macos --root examples/location`（iOS は `velix build ios`）で作った同梱版だけが位置を取得できます。初めて `current()` を呼ぶと OS の許可画面が開きます。iOS ではおおよその位置だけを求め、正確な位置は頼みません。後から変えるには、iOS では「設定」、macOS では「システム設定」の「プライバシーとセキュリティ」にある「位置情報サービス」を使います。位置情報サービス全体がオフの場合も `denied` になります。

共用の開発用アプリは目的の説明を持たないため、`velix dev macos` と `velix dev ios` では `isAvailable()` が `false` になります。代役で試してください。iOS と macOS の許可画面と測位は未確認です。

## 実際の位置を使わず Web 画面を試す

配布用のファイルを一時領域にコピーし、そのコピーだけに[検査用の代役](../../scripts/web/location-fixture.js) を設置します。

```sh
velix build web --root examples/location
work=$(mktemp -d)
cp -R examples/location/dist/web/. "$work"
cp scripts/web/location-fixture.js "$work/"
sed 's/src="main.js"/src="location-fixture.js"/' examples/location/dist/web/index.html >"$work/index.html"
python3 -m http.server 8080 --bind 127.0.0.1 --directory "$work"
```

`http://127.0.0.1:8080/` を開き、タイトルが「架空の座標テスト」で始まることを確認します。「現在地を確認」で北緯と西経を表示し、「座標を消す」で空にします。次の取得では拒否、その次は中止待ちです。「中止する」を押して再度取得すると時間切れになり、もう一度試すと南緯と東経を表示します。画面を閉じたらサーバーを Ctrl+C で終了します。

[設計判断と参照した仕様](../decisions/location.md) ・ [SDK の試験](../../packages/velix/test/location.test.ts)
