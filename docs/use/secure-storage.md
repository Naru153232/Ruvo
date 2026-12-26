# 機密情報を保存する

トークンや鍵のような小さな秘密は、`ruvo/device` の `SecureStorage` で OS の保管場所に置きます。画面の設定など、秘密でない値には [Storage](../api/storage.md) を使います。

## 最小の例

次の例は代役を使い、値をメモリだけに置きます。実際に保存するときは、代役の代わりに `import { SecureStorage } from "ruvo/device"` を使います。

```tsx
/** 架空の値を保存し、値そのものは表示しない。 */
import { Button, Text, View, state } from "ruvo";
import { DeviceError } from "ruvo/device";
import { createSecretMock } from "ruvo/secret-mock";

const secrets = createSecretMock();

/** 保存できたかどうかだけを画面に出す。 */
export default function App() {
	const message = state("未保存");

	/** 保存した後に読み直し、値があることを確かめる。 */
	async function save() {
		try {
			await secrets.set("session", "架空のトークン");
			message.value = (await secrets.get("session")) === null ? "未保存" : "保存しました";
		} catch (error) {
			message.value = error instanceof DeviceError ? error.message : "処理に失敗しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void save(); }}>保存する</Button>
			<Text>{message.value}</Text>
		</View>
	);
}
```

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `SecureStorage.isAvailable()` | OS の保管場所を使えるか |
| `await SecureStorage.get(key)` | 値。保存していなければ `null` |
| `await SecureStorage.set(key, value)` | 追加するか、同じ名前の値を差し替える |
| `await SecureStorage.remove(key)` | 一件を消す。保存していなくても成功 |

名前は UTF-8 で 96 バイト、値は 8 KiB までです。どの呼び出しも `cancel()` で結果の受け取りを中止できますが、OS が確定した変更は戻りません。

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | この環境に安全な保管場所がない |
| `denied` | 端末のロック中、または利用者か OS が拒否した |
| `invalid`、`too_large` | 名前か値の形式、大きさが条件に合わない |
| `corrupt` | 保存した値を読み戻せない |
| `busy`、`cancelled`、`io` | 混雑、中止、その他の失敗 |

## 対応状況と制限

- **Web では使えません。** ブラウザには、同じページのスクリプトから守られた保存場所がないためです。`isAvailable()` は `false` です。`Storage` に置き換えず、値をメモリにだけ置いてください。`Network` は Cookie を送らないため、HttpOnly Cookie には[追加の設計](credentials.md#web)が要ります。
- ヘッドレスでは `false` です。Android は AndroidKeyStore の鍵で暗号化し、バックアップに含まれないアプリ専用領域に置きます。
- iOS と macOS ではキーチェーンに置きます。iOS の値はロック中に読めず、ほかの端末に移りません。アプリを削除してもキーチェーンの値は残ることがあるため、不要になったら `remove()` を呼んでください。
- macOS では、署名の異なるビルドから同じ値を読むと OS が確認画面を出します。開発時はプロジェクトごとに保存先を分けます。
- 読み出した値は JS のメモリに残ります。ログ、URL、画面、クリップボードに出さず、使い終えたら参照を手放してください。

開発者が契約した共通の API キーは、ここにも置かないでください。アプリに渡した時点で利用者が取り出せます。[サーバーに置く方法](credentials.md)を使います。

[認証情報の分け方](credentials.md) ・ [設計判断](../decisions/services.md) ・ [生体認証](biometrics.md)
