# ComboBox

候補から選ぶことも、候補にない文字を入力することもできる欄です。入力した文字を含む候補だけが残ります。大文字と小文字は区別しません。値が候補の1つに一致すると、別の候補に選び直せるよう一覧にすべての候補が戻ります。

```tsx
import { ComboBox, state } from "ruvo";

const city = state("");

export default function App() {
	return (
		<ComboBox
			aria-label="都市"
			options={["Tokyo", "Toronto", "Osaka"]}
			value={city.value}
			placeholder="都市を選ぶか入力"
			onChange={(next) => (city.value = next)}
		/>
	);
}
```

## 表示と操作

- 入力欄と候補の面は [GlassView](glass-view.md) です。iOS 26 以降など OS のガラスが使える環境では OS の効果を使い、それ以外は Ruvo が背景をぼかします。
- 入力欄を押すと開きます。右端の矢印で開閉し、行を押すと確定します。キーボードでは上下の矢印で移動、Enter で確定、Escape または戻る操作で閉じます。
- ソフトウェアキーボードを避け、欄の上か下に候補を出します。一番近い縦の [ScrollView](scroll-view.md) の動きに合わせて、開いている候補が移動します。
- 長い一覧は [VirtualList](virtual-list.md) を使い、見えている範囲とその前後を描きます。標準の高さで最大6行分の領域を使い、候補ごとの高さは中身に合わせます。

## 閉じる時の動き

標準では、候補はすぐに消えます。閉じる候補の面には `ruvo-leaving` クラスが付くので、アプリの CSS で動き、時間、遅延を指定できます。

```css
.ruvo-combo-list.ruvo-leaving {
	animation: city-out 180ms ease-in 40ms forwards;
}

@keyframes city-out {
	to {
		opacity: 0;
		translate: 0 -8px;
	}
}
```

指定をやめるか `animation: none` にすると、すぐに消えます。退場中の候補は押せず、読み上げもしません。閉じきる前に開き直すと、そのまま表示に戻ります。動きの軽減が有効な環境と、動きの終了を通知できない古いホストでは、指定があってもすぐに消えます。

## Props

[View の props](view.md) も使えます。

| 名前 | 型 | 動作 |
|---|---|---|
| `value` | `string` | 現在の文字。必須です。 |
| `options` | `readonly string[]` | 候補。必須です。 |
| `onChange` | `(value: string) => void` | 文字を入力したときと別の候補を選んだときに呼びます。 |
| `placeholder` | `string` | 空のときに出す案内です。 |
| `disabled` | `boolean` | 操作を止めて候補を閉じます。既定は `false` です。 |
| `glass` | `boolean \| "regular" \| "clear"` | 既定は `"regular"` です。`true` でも同じです。`"clear"` は背景がより透け、`false` は従来の表示です。 |
| `tint` | `string` | ガラスに重ねる半透明の色です。 |
| `native` | `boolean` | `true` を明示し `glass` を省くと、対応するホストでは OS 標準の入力候補部品を優先します。`false` で Ruvo の入力欄と候補を使います。 |
| `renderIndicator` | `(open: boolean) => Child` | ガラスの欄にある矢印の中身を置き換えます。 |
| `renderOption` | `(option: string, state: ComboBoxOptionState) => Child` | 1行の文字と選択印を置き換えます。行の選択操作と読み上げ名は残ります。 |

`glass={false}` は従来どおり、対応ホストでは OS の入力候補部品を使います。どの OS でも従来の Ruvo の入力欄を使うには `glass={false} native={false}` にします。部分のスタイルや独自の描画を指定したときは Ruvo が描きます。`native` は入力候補部品の指定で、ガラス自体は [GlassView](glass-view.md) と同じ扱いです。

## 部分ごとに見た目を変える

外枠には `style` と `className`、中の部分には [styles と classNames](parts.md) を使います。

| 部分 | 名前 |
|---|---|
| ガラスの入力枠、文字入力欄 | `field`、`input` |
| 開閉ボタン、矢印または独自の矢印を包む枠 | `toggle`、`indicator` |
| 候補の面、各行 | `list`、`option` |
| 現在の値と同じ行、上下キーで移動中の行 | `selectedOption`、`activeOption` |
| 既定の候補の文字、選択印 | `label`、`mark` |

```tsx
<ComboBox
	value={city.value}
	onChange={(next) => (city.value = next)}
	options={["Tokyo", "Toronto", "Osaka"]}
	glass="clear"
	tint="rgba(0, 122, 255, 0.12)"
	classNames={{ input: "city-input", indicator: "city-arrow" }}
	styles={{
		field: { borderRadius: 18 },
		indicator: { color: "#135cbe" },
		list: { borderRadius: 20 },
		option: { padding: 12 },
		selectedOption: { backgroundColor: "rgba(0, 122, 255, 0.12)" },
		activeOption: { backgroundColor: "#135cbe", color: "#fff" },
		label: { fontSize: 17 },
		mark: { fontWeight: 700 },
	}}
/>;
```

OS のガラスの色は `tint`、角の丸みは `borderRadius` を使って調整します。OS の効果が有効な面には、CSS の塗り、枠線、影の指定は反映されません。

## 行や矢印を置き換える

`ComboBoxOptionState` の `index` は絞り込んだあとの0始まりの番号、`selected` は現在の値との一致、`active` は上下キーで移動中かどうかです。描画する行はスクロールで入れ替わるため、`renderOption` の中では状態を更新しません。

```tsx
import { ComboBox, Text } from "ruvo";

<ComboBox
	value={city.value}
	onChange={(next) => (city.value = next)}
	options={["Tokyo", "Toronto", "Osaka"]}
	renderIndicator={(open) => <Text>{open ? "−" : "+"}</Text>}
	renderOption={(name, { selected, active }) => (
		<Text style={{ fontWeight: active ? 700 : 400 }}>
			{selected ? "✓ " : ""}{name}
		</Text>
	)}
/>;
```
