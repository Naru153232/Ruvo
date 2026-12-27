# ホーム画面のウィジェットを作る

`ruvo/widgets` の `<Widget>` で囲んだ部品を、ホーム画面のウィジェットに表示します。中身が読む state が変わると、アプリの画面と同じように自動で更新します。押すとアプリが開きます。Android、iOS、macOS の配布版で使えます。

## 最小の例

```tsx
/** 飲んだ杯数を、アプリの画面とウィジェットの両方に表示する。 */
import { Button, Text, View, state } from "ruvo";
import { Widget } from "ruvo/widgets";

const cups = state(0);

/** 杯数を増やす画面と、ホーム画面のウィジェット。 */
export default function App() {
	return (
		<>
			<View>
				<Text>{cups.value} 杯</Text>
				<Button onPress={() => { cups.value += 1; }}>飲んだ</Button>
			</View>

			<Widget name="today" title="今日のお茶" size="small">
				<View style={{ padding: "16px", backgroundColor: "#e8f5e9" }}>
					<Text style={{ fontSize: "14px", color: "#2e7d32" }}>今日のお茶</Text>
					<Text style={{ fontSize: "32px", fontWeight: "700", color: "#1b5e20" }}>{cups.value} 杯</Text>
				</View>
			</Widget>
		</>
	);
}
```

`ruvo build android`、`ruvo build ios`、`ruvo build macos` で作ったアプリを入れ、アプリを一度開いてから、OS のウィジェット追加画面から加えます。macOS ではアプリを `/Applications` に置いてください。アプリを開く前に置いた場合は、アプリの名前を表示します。

## `<Widget>` の書き方

| 属性 | 内容 |
|---|---|
| `name` | ウィジェットを区別する名前。英小文字で始まる 40 文字以内の英小文字、数字、`-` |
| `title` | ウィジェットを選ぶ画面に出る名前。60 文字まで |
| `size` | 最初の大きさ。`small`（2 × 2 マス、既定）、`medium`（4 × 2）、`large`（4 × 4） |
| `children` | 表示する中身。一番外側の要素は 1 つ |

- `<Widget>` も普通の JSX の要素ですが、画面には何も出しません。`App` が返す `<>…</>` の直下か、`render()` に渡す一番外側に書きます。`View` などの要素の中に書くと、ビルドがエラーで止まります。
- 個数の上限はありません。種類ごとに `<Widget>` を 1 つ書きます。
- `name`、`title`、`size` は固定の文字列で書きます。ビルドのときに OS へ登録するため、変数や `{...props}` は使えません。
- 中身の部品では `useContext` で外側の Provider の値を読めます。`useState` の値は更新のたびに最初へ戻り、`useEffect` は実行しません。値は外側の state に置いてください。
- 中身に誤りがあればログに出し、前の中身を残します。アプリの画面は止まりません。

## ビルドが必要な変更

| 変更 | 必要なこと |
|---|---|
| 中身の値、文字、色、並べ方が state によって変わる | ビルドは不要。アプリが動いている間、自動で更新する |
| ウィジェットの追加と削除、`name`、`title`、`size` | `ruvo build` で作り直して入れ直す。OS が、アプリを入れるときに種類の一覧を読むため |
| 中身のコード | `ruvo build` で作り直して入れ直す。開発版ではウィジェットを使えない |

## 押したときなどに自分で送る

`Widgets.update()` は、好きな時に中身を送ります。この場合は種類を `ruvo.config.ts` に書きます。同じ名前を `<Widget>` と両方には書けません。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	name: "お茶の時間",
	appId: "com.example.tea",
	widgets: [{ name: "today", title: "今日のお茶", size: "small" }],
});
```

| 呼び出し | 結果 |
|---|---|
| `Widgets.isAvailable()` | このアプリにウィジェットがあり、端末も対応するか |
| `await Widgets.update(name, content)` | 中身を保存し、置かれているものを描き直したら完了する |

| `DeviceError.code` | 意味 |
|---|---|
| `unavailable` | 対応しない OS、開発版、または定義がない |
| `invalid` | 定義にない名前、`View` と `Text` 以外の要素、または一番外側の要素が 1 つでない |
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

- iOS の実機では、アプリと拡張機能の両方のプロファイルに同じ App Group が必要です（[ストアに送る版](release.md)）。iOS と macOS では、WidgetKit が描き直しの時機を決めるため、表示が遅れることがあります。
- ウィジェットの中では JavaScript が動きません。アプリが動いていない間は、最後に送った内容を表示し続けます。時計のように自分で変わる表示は作れません。
- `name` は公開後に変えないでください。変えると別のウィジェットになり、置かれているものは更新されません。書く順番は変えられます。
- 開発版（`ruvo dev`）では使えません。開発用のアプリをすべてのプロジェクトで共有しているためです。
- 内容はホーム画面に出ます。他人に見られて困る情報を送らないでください。
- `<Widget>` と 9 個以上のウィジェットは、Xcode と Android SDK でのビルドと画面を確認していません。

[設計判断](../decisions/widgets.md) ・ [設定ファイル](../api/configuration.md)
