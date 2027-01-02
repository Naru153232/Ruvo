# ホーム画面のウィジェットを作る

`<WidgetElement>` を返す部品を作り、`ruvo/widgets` の `registerWidget()` で登録すると、ホーム画面のウィジェットに表示します。1 つの部品から、いくつでも返せます。部品は画面と別に動き続け、読んだ state が変わると自動で更新します。押すとアプリが開きます。Android、iOS、macOS の配布版と、iOS の開発版（`ruvo dev ios`）で使えます。

## 最小の例

アプリの画面とウィジェットは、部品の外に置いた state でつなぎます。

```ts
/** src/cups.ts: 画面とウィジェットの両方で使う、飲んだ杯数。 */
import { state } from "ruvo";

export const cups = state(0);
```

```tsx
/** src/App.tsx: アプリのボタンで、ウィジェットと共有する杯数を増やす。 */
import { Button, Text, View } from "ruvo";
import { cups } from "./cups";

/** アプリでも現在の杯数を表示する。 */
export default function App() {
	return (
		<View>
			<Text>{cups.value} 杯</Text>
			<Button onPress={() => { cups.value += 1; }}>飲んだ</Button>
		</View>
	);
}
```

```tsx
/** src/HomeWidgets.tsx: ホーム画面に置けるウィジェットの一覧。 */
import { Text, View } from "ruvo";
import { WidgetElement } from "ruvo/widgets";

import { cups } from "./cups";

/** 小さい杯数の表示と、横長の目標の表示を作る。 */
export function HomeWidgets() {
	const left = Math.max(0, 8 - cups.value);

	return (
		<>
			<WidgetElement name="today" title="今日のお茶" size="small">
				<View style={{ padding: "16px", backgroundColor: "#e8f5e9" }}>
					<Text style={{ fontSize: "14px", color: "#2e7d32" }}>今日のお茶</Text>
					<Text style={{ fontSize: "32px", fontWeight: "700", color: "#1b5e20" }}>{cups.value} 杯</Text>
				</View>
			</WidgetElement>
			<WidgetElement name="goal" title="目標まで" size="medium">
				<View style={{ padding: "16px" }}>
					<Text>{left === 0 ? "達成しました" : `あと ${left} 杯`}</Text>
				</View>
			</WidgetElement>
		</>
	);
}
```

```ts
/** src/index.ts: 画面を表示し、ウィジェットを登録する。 */
import { render } from "ruvo";
import { registerWidget } from "ruvo/widgets";

import App from "./App";
import { HomeWidgets } from "./HomeWidgets";

registerWidget(HomeWidgets);

render(App);
```

どの画面からでも `cups.value += 1` とすれば、ウィジェットも変わります。

`ruvo build android`、`ruvo build ios`、`ruvo build macos` で作ったアプリを入れ、アプリを一度開いてから、OS のウィジェット追加画面から加えます。macOS ではアプリを `/Applications` に置いてください。アプリを開く前に置いた場合は、アプリの名前を表示します。

## `<WidgetElement>` の書き方

| 属性 | 内容 |
|---|---|
| `name` | ウィジェットを区別する名前。英小文字で始まる 40 文字以内の英小文字、数字、`-`。ほかと重ねない |
| `kind` | iOS・macOS の WidgetKit に登録する識別子。省略すると `name` と同じ |
| `title` | ウィジェットを選ぶ画面に出る名前。60 文字まで |
| `size` | 最初の大きさ。`small`（2 × 2 マス、既定）、`medium`（4 × 2）、`large`（4 × 4） |
| 中身 | 一番外側の要素は 1 つ |

- `registerWidget()` は、`render()` を呼ぶ `src/index.ts` に書きます。`src/index.ts` がなければ `src/App.tsx` の直下に書きます。
- 個数の上限はありません。`<WidgetElement>` をまとめた自作の部品や `Provider` で囲んでもかまいません。
- `name`、`kind`、`title`、`size` は固定の文字列で書きます。ビルドのときに OS へ登録するため、変数や `{...props}` は使えません。同じ理由で、配列の `map()` から名前の違うウィジェットを作ることもできません。
- `View` などの要素の中や、別の `<WidgetElement>` の中には書けません。`<WidgetElement>` の外に文字や要素も置けません。
- 条件で返さないようにしても、選ぶ画面からは消えません。置かれているものは、最後の表示のまま残ります。

### Apple のウィジェットを複数の大きさで登録する

同じ `kind` と `title` で、サイズごとに異なる `name` を付けます。同じ種類に同じサイズを二度登録することはできません。既存のウィジェットを引き継ぐときは、以前の拡張機能の Bundle ID と WidgetKit の `kind`、対応サイズを保ってください。

```tsx
<>
	<WidgetElement name="cups-small" kind="Cups" title="今日のお茶" size="small">
		<Text>{cups.value} 杯</Text>
	</WidgetElement>
	<WidgetElement name="cups-medium" kind="Cups" title="今日のお茶" size="medium">
		<Text>今日のお茶は {cups.value} 杯です</Text>
	</WidgetElement>
</>
```

表示データの保存と `Widgets.update` には各サイズの `name` を使います。WidgetKit は表示中のサイズに合うデータを読み、更新依頼は `kind` ごとに届きます。Android は従来どおり `name` ごとに登録します。

## 日時ごとの中身を先に送る

`Widgets.updateTimeline(name, entries)` は、日時と中身の組をまとめて送ります。iOS と macOS では、アプリを閉じていてもその日時に OS が切り替えます。64 件、全体で 256 KiB までです。Android は、送った時点の中身を出し続けます。

```tsx
await Widgets.updateTimeline("today", lessons.map((lesson) => ({
	date: lesson.startsAt,
	content: <View><Text>{lesson.title}</Text></View>,
})));
```

`ruvo.config.ts` の `widgets` に書いた名前で使います。

## 押したときの動き

| 部品 | 動き |
|---|---|
| `<WidgetLink href="...">` (`ruvo/widgets`) | その URL でアプリを開く。iOS と macOS。小さいウィジェットは一番外側のものだけが効く |
| `<WidgetButton action="...">` (`ruvo/widget-actions`) | アプリを開かずに出来事を届ける。iOS 17 以降 |

```ts
import { WidgetActions } from "ruvo/widget-actions";

WidgetActions.onAction(async (event) => {
	await record(event.widget, event.actionId);
	await WidgetActions.completeAction(event.eventId);
});
```

ボタンの出来事はライブアクティビティと同じように端末に保存し、`completeAction` を呼ぶまで残します。表示は、受け取った JS が送り直します。 `ruvo dev` の開発用アプリでは使えません。

## 部品の中で使えるもの

`useState`、`useEffect`、`useRef`、`useMemo`、`useContext`、自作のフックを、画面の部品と同じように使えます。登録した部品に書けばすべてのウィジェットで共有し、`<WidgetElement>` の中の部品に書けばそのウィジェットだけで使います。

```tsx
/** 1 分ごとに在庫を調べ直す。アプリが動いている間だけ続く。 */
function StockWidgets() {
	const [count, setCount] = useState(0);

	useEffect(() => {
		const load = () => fetchStock().then(setCount);
		const timer = setInterval(load, 60_000);

		load();

		return () => clearInterval(timer);
	}, []);

	return (
		<>
			<WidgetElement name="stock" title="在庫">
				<Text>残り {count} 個</Text>
			</WidgetElement>
			<WidgetElement name="order" title="注文の目安" size="medium">
				<Text>{count < 10 ? "注文してください" : "足りています"}</Text>
			</WidgetElement>
		</>
	);
}
```

- 動くのは**アプリが動いている間だけ**です。アプリを閉じている間は、最後に送った内容を表示し続けます。
- 画面の `Provider` の値は届きません。必要なら、登録する部品の中で同じ `Provider` を使います。
- `ref`、`Suspense`、`ErrorBoundary` は使えません。読み込みを待つ間は、前に送った中身を残します。
- 中身に誤りがあればログに出し、そのウィジェットだけ前の中身を残します。アプリの画面と、ほかのウィジェットは止まりません。
- 値が変わると、間引きや待ち時間を入れずに、変わったウィジェットだけの描き直しを OS に頼みます。

## ビルドが必要な変更

| 変更 | 必要なこと |
|---|---|
| 中身の値、文字、色、並べ方が state によって変わる | ビルドは不要。アプリが動いている間、自動で更新する |
| ウィジェットの追加と削除、`name`、`title`、`size` | `ruvo build` で作り直して入れ直す。OS が、アプリを入れるときに種類の一覧を読むため |
| 中身のコード | `ruvo build` で作り直して入れ直す。`ruvo dev ios` では保存するだけで反映する |

## 押したときなどに自分で送る

`Widgets.update()` は、好きな時に中身を送ります。この場合は種類を `ruvo.config.ts` に書きます。同じ名前を `<WidgetElement>` と両方には書けません。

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
| `unavailable` | 対応しない OS、iOS 以外の開発版、または定義がない |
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

`display: grid`、`margin`、枠線、影、グラデーション、変形、透明度、画像、`Button`、入力欄は使えません (押す枠は上の `WidgetLink` と `WidgetButton`)。反映できない CSS の名前はアプリのログに出ます。`justify-content` の `space-around` と `space-evenly` は `space-between` と同じ配置になり、`Text` の中の部分ごとの書式は一番外側にそろいます。iOS 15、macOS 12 以前は対象外です。iOS と macOS のビルドには Xcode が必要です。Android 11 以前では `width`、`height`、`border-radius` も効かず、明暗の切り替えは次の更新で反映されます。

## 制限

- iOS の実機では App Group が必要です。`ruvo build ios --release` の自動署名では `group.<appId>` を自動で使います。自分のプロファイルを使う場合は、アプリと拡張機能の両方に同じ App Group を入れてください（[ストアに送る版](release.md)）。
- iOS と macOS では、描き直しの時機を最後に決めるのは OS です。アプリが前面にある間の更新は 1 日の回数に数えられませんが、すぐに描き直される保証はありません。アプリを離れるときにもう一度頼み、ホーム画面に戻ったときに最後の中身になるようにしています。背面での更新は回数が限られ、遅れることがあります。
- ウィジェットの中では JavaScript が動きません。アプリが動いていない間は、最後に送った内容を表示し続けます。決まった日時の切り替えは `updateTimeline` で先に送れます。
- `name` は公開後に変えないでください。変えると別のウィジェットになり、置かれているものは更新されません。書く順番は変えられます。
- `ruvo dev ios` では、ウィジェットのあるプロジェクトに専用の開発用アプリを作ります（Xcode が必要）。ウィジェットの追加画面には「Ruvo」の名前で出ます。開発用アプリは 1 つを共用するため、別のプロジェクトを起動すると置き換わります。`<WidgetElement>` の追加、削除、`name`、`title`、`size` の変更は、保存すると作り直して起動し直します。`ruvo.config.ts` の `widgets` は、`ruvo dev` の起動し直しで反映します。
- Android と macOS の開発版（`ruvo dev`）では使えません。
- 内容はホーム画面に出ます。他人に見られて困る情報を送らないでください。
- 23 個のウィジェットを持つアプリで、iOS、macOS、Android のビルドを確認しました。ホーム画面での表示と、更新にかかる時間は確認していません。

[設計判断](../decisions/widgets.md) ・ [設定ファイル](../api/configuration.md)
