# 文字列のコピーと触覚

`velix/device` で色コードをコピーしたり、色を選んだ指に短い反応を返したりできます。まず [和の色見本](../../examples/device/src/App.tsx) を `velix dev macos --root examples/device` で開きます。色の変更だけではコピーされません。

## 最小の例

次の例を `src/App.tsx` に貼り付けます。「色コードをコピー」を押すとシステムのクリップボードの内容を置き換えます。既存の内容は読み取りません。

```tsx
/** その場で対応状況を確かめ、押した操作だけを実行する。 */
import { Button, Text, View, state } from "velix";
import { Clipboard, DeviceError, Haptics } from "velix/device";

/** 非対応の環境でもカラーコード自体は読めるようにする。 */
export default function App() {
	const message = state("");

	/** 端末が利用できない場合や処理に失敗した場合は、その理由を表示する。 */
	async function perform(copy: boolean) {
		if (copy ? !Clipboard.isAvailable() : !Haptics.isAvailable()) {
			message.value = copy ? "コピーには対応していません" : "触覚には対応していません";
			return;
		}
		try {
			if (copy) await Clipboard.writeText("#214E69");
			else await Haptics.impact("light");
			message.value = copy ? "コピーしました" : "触覚を要求しました";
		} catch (error) {
			message.value = error instanceof DeviceError ? error.message : "処理に失敗しました";
		}
	}

	return (
		<View>
			<Text>藍色 #214E69</Text>
			<Button onPress={() => { void perform(true); }}>色コードをコピー</Button>
			<Button onPress={() => { void perform(false); }}>触覚を試す</Button>
			<Text>{message.value}</Text>
		</View>
	);
}
```

## 操作の条件

| API | 戻り値 | 動作 |
|---|---|---|
| `Clipboard.isAvailable()` | `boolean` | 文字列の書き込みを提供するか。権限の最終判定は書き込み時 |
| `Clipboard.writeText(text)` | `DeviceTask<void>` | UTF-8 で 65,536 バイトまでの文字列を渡す。空文字も可。NUL と対にならないサロゲートは不可 |
| `Haptics.isAvailable()` | `boolean` | ホストと機器が短い触覚に対応するか。ユーザー設定による抑制はあり得る |
| `Haptics.impact(style)` | `DeviceTask<void>` | `"light"`、`"medium"`、`"heavy"` のいずれかを指定する。強さと波形の決定は OS に委ねる |
| `Haptics.selection()` | `DeviceTask<void>` | 選択している項目が変わったことを伝える |
| `Haptics.notification(style)` | `DeviceTask<void>` | `"success"`、`"warning"`、`"error"` のいずれかで結果を伝える |

- `onPress`、`onClick`、`onLongPress` の処理の中で、最初の `await` より前に呼び出します。押下 1 回につきコピーと触覚をそれぞれ 1 回だけ使えます。両方を使うときは 2 つの処理を開始してから結果を待ちます。片方の拒否で他方を取り消すことはありません。
- 起動時、タイマーや非同期処理の完了後には要求できません。機密情報はクリップボードに入れないでください。貼り付けは各入力欄の編集操作で扱います。
- `DeviceTask` は `await` できる Promise です。直後の `cancel()` は実行を中止します。OS に渡った後は結果の受け取りを中止できますが、確定した書き込みや触覚を取り消すことはできません。
- `DeviceError.code` で `unavailable`（非対応）、`denied`（押下の条件を満たさない、または拒否）、`invalid`（引数）、`too_large`（容量）、`busy`（要求の混雑）、`cancelled`（中止）、`io`（処理の失敗）を判定できます。[設定 API](storage.md) でも同じ型を使います。

## 環境ごとの差

| 環境 | コピー | 触覚 |
|---|---|---|
| macOS | 一般ペーストボードに書き込む | 未対応 |
| iOS | `UIPasteboard` に書き込む | [機器の対応状況](https://developer.apple.com/documentation/corehaptics/chhapticengine/capabilitiesforhardware%28%29) を確認し、[UIKit](https://developer.apple.com/documentation/uikit/uiimpactfeedbackgenerator) に要求。シミュレーターは非対応 |
| Android | `ClipboardManager` へ文字列を渡す | [View のフィードバック](https://developer.android.com/develop/ui/views/haptics/haptics-apis) を使用。端末設定を尊重し、`VIBRATE` 権限を追加しない |
| Web | [Clipboard.writeText](https://developer.mozilla.org/en-US/docs/Web/API/Clipboard/writeText) のあるセキュアコンテキストで、ブラウザが許可したときのみ | タッチ画面があり、[vibrate](https://developer.mozilla.org/en-US/docs/Web/API/Navigator/vibrate) を持つブラウザで短く振動させる。強さは長さで表す。iOS の Safari は非対応 |
| ヘッドレス | 非対応 | 非対応 |

成功は OS が要求を受け付けたことを示します。振動を実際に感じたかどうかは判定できません。[SDK のテスト](../../packages/velix/test/device.test.ts) と [ホストのテスト](../../crates/velix-engine/tests/device.rs) は、システムのクリップボードや実機の振動に触れずに、許可・拒否・中止を確かめます。

[テキストファイル](files.md) ・ [端末情報](storage.md) ・ [配布する機能の選択](../decisions/features.md) ・ [API 一覧](README.md)
- macOS は感圧トラックパッドの感触に置き換えます。トラックパッドがない Mac では何も起きませんが、`isAvailable()` は `true` です。
