# 指紋や顔で本人か確かめる

`velix/device` の `Biometrics.authenticate()` は、OS の確認画面を一度だけ開きます。指紋や顔の情報はアプリに渡りません。

## 最小の例

次の例は代役を使い、OS の画面を開きません。実際に確かめるときは、代役の代わりに `import { Biometrics } from "velix/device"` を使います。

```tsx
/** 架空の本人確認で、メモの表示を切り替える。 */
import { Button, Text, View, state } from "velix";
import { DeviceError } from "velix/device";
import { createBiometricMock } from "velix/biometric-mock";

const biometrics = createBiometricMock("success");

/** 確認が済むまで中身を表示しない。 */
export default function App() {
	const message = state("ロック中");

	/** 押下の処理の中で、ほかの処理を待つ前に呼ぶ。 */
	async function unlock() {
		try {
			await biometrics.authenticate("メモを開くために確認します");
			message.value = "買い物: りんご";
		} catch (error) {
			message.value = error instanceof DeviceError ? error.message : "処理に失敗しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void unlock(); }}>メモを開く</Button>
			<Text>{message.value}</Text>
		</View>
	);
}
```

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `Biometrics.isAvailable()` | 起動した時点で、生体認証を設定済みの端末か |
| `await Biometrics.authenticate(reason)` | 本人と確かめられたら完了する。`reason` は OS の画面に出す 256 バイトまでの一行 |

`onPress` などの処理の中で、最初の `await` より前に呼びます。押下一回につき一度、撮影や共有と合わせて同時に一件です。

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | 対応していない、または生体認証を設定していない |
| `denied` | 本人と確かめられない、失敗が続いて止められた、または押下の外で呼んだ |
| `cancelled` | 利用者か OS が画面を閉じた、またはアプリが中止した |
| `busy`、`invalid`、`too_large`、`io` | 別の画面が開いている、理由の指定が不正、その他の失敗 |

## 対応状況と制限

- 画面の前の操作を確かめる機能です。保存した値の暗号化や、サーバーへの本人の証明には使えません。
- Web とヘッドレスでは `isAvailable()` が `false` です。Android は 10 (API 29) 以降で OS の `BiometricPrompt` を使い、使うアプリにだけ USE_BIOMETRIC を入れます。
- iOS と macOS では Touch ID か Face ID を使い、パスワードでの確認には切り替えません。`isAvailable()` は起動した時点の値です。その後の設定の変化は `authenticate()` の失敗で分かります。
- 使えない端末のために、別の方法を用意してください。

[設計判断](../decisions/services.md) ・ [機密情報の保存](secure-storage.md)
