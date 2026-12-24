# ホーム画面のウィジェットを作る

`velix/widgets` の `Widgets.update()` は、アプリの部品と CSS で書いた内容をホーム画面のウィジェットに表示します。押すとアプリが開きます。Android、iOS シミュレーター、macOS の同梱版で使えます。ビルドと表示の確認は行っていません。

## 設定

`velix.config.ts` に、ウィジェットの種類を 8 個まで書きます。

```ts
import { defineConfig } from "velix/config";

export default defineConfig({
	name: "お茶の時間",
	appId: "com.example.tea",
	widgets: [{ name: "today", title: "今日のお茶", size: "small" }],
});
```

| 項目 | 内容 |
|---|---|
| `name` | コードで指定する名前。英小文字で始まる 40 文字以内の英小文字、数字、`-` |
| `title` | ウィジェットを選ぶ画面に出る名前。60 文字まで |
| `size` | 最初の大きさ。`small`（2 × 2 マス、既定）、`medium`（4 × 2）、`large`（4 × 4）。利用者は後から変えられる |

## 最小の例

```tsx
/** 飲んだ杯数を、アプリの画面とウィジェットの両方に表示する。 */
import { Button, Text, View, effect, state } from "velix";
import { Widgets } from "velix/widgets";

const cups = state(0);

/** ウィジェットの中身。渡された値だけで決まるようにする。 */
function Today({ count }: { count: number }) {
	return (
		<View style={{ padding: "16px", backgroundColor: "#e8f5e9" }}>
			<Text style={{ fontSize: "14px", color: "#2e7d32" }}>今日のお茶</Text>
			<Text style={{ fontSize: "32px", fontWeight: "700", color: "#1b5e20" }}>{count} 杯</Text>
		</View>
	);
}

// 杯数が変わるたびに送る。使えない環境では何もしない。
effect(() => {
	const content = <Today count={cups.value} />;

	if (Widgets.isAvailable()) {
		Widgets.update("today", content).catch((error) => console.error(error));
	}
});

/** 杯数を増やす画面。 */
export default function App() {
	return (
		<View>
			<Text>{cups.value} 杯</Text>
			<Button onPress={() => { cups.value += 1; }}>飲んだ</Button>
		</View>
	);
}
```

`velix build android`、`velix build ios`、`velix build macos` で作ったアプリを入れ、アプリを一度開いてから、OS のウィジェット追加画面から加えます。macOS ではアプリを `/Applications` に置いてください。アプリを開く前に置いた場合は、アプリの名前を表示します。

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `Widgets.isAvailable()` | このアプリにウィジェットがあり、端末も対応するか |
| `await Widgets.update(name, content)` | 中身を保存し、置かれているものを描き直したら完了する |

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | 対応しない OS、開発版、または設定がない |
| `invalid` | 設定にない名前、`View` と `Text` 以外の要素、または一番外側の要素が 1 つでない |
| `too_large` | 64 要素、8 段の入れ子、64 KiB のどれかを超えた |
| `io` | 保存できない |

## 使える部品とスタイル

`View`、`Text` と、それらだけを組み合わせた自作の部品を使えます。CSS のクラスとメディアクエリも効き、`prefers-color-scheme` の明るい色と暗い色を両方送ります。

| 種類 | 使える指定 |
|---|---|
| 並べ方 | `display: flex`、`flex-direction`、`justify-content`、`align-items`、`align-self`、`flex-grow`、`gap` |
| 大きさ | `padding`、px などの `width` と `height`、`100%` |
| 見た目 | `background-color`、`border-radius` |
| 文字 | `color`、`font-size`、`font-weight`（600 以上を太字にする）、`text-align`、`white-space: nowrap` |
| 読み上げ | `aria-label` |

`display: grid`、`margin`、枠線、影、グラデーション、変形、透明度、画像、ボタン、入力欄は使えません。反映できない CSS の名前はアプリのログに出ます。`justify-content` の `space-around` と `space-evenly` は `space-between` と同じ配置になり、`Text` の中の部分ごとの書式は一番外側にそろいます。iOS 15、macOS 12 以前は対象外です。iOS と macOS のビルドには Xcode が必要です。Android 11 以前では `width`、`height`、`border-radius` も効かず、明暗の切り替えは次の更新で反映されます。

## 制限

- iOS の実機には対応していません。iOS と macOS では、WidgetKit が描き直しの時機を決めるため、表示が遅れることがあります。
- ウィジェットの中では JavaScript が動きません。アプリが動いていない間は、最後に送った内容を表示し続けます。時計のように自分で変わる表示は作れません。
- 種類を増やすときは `widgets` の末尾に加えます。公開後に並べ替えたり途中を消したりすると、置かれているウィジェットが別の種類に変わります。
- 開発版（`velix dev`）では使えません。開発用のアプリをすべてのプロジェクトで共有しているためです。
- 内容はホーム画面に出ます。他人に見られて困る情報を送らないでください。

[設計判断](../decisions/widgets.md) ・ [設定ファイル](../api/configuration.md)
