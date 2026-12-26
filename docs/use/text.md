# Text

文字を表示する部品です。`Text` の中の `Text` は、同じ段落の書式の違う部分になります。

```tsx
import { Text, View } from "ruvo";

export default function App() {
	return (
		<View>
			<Text numberOfLines={2} selectionColor="rgba(255, 200, 0, 0.4)">
				長い説明の文章は、2 行までで切って末尾を「…」にします。
			</Text>
		</View>
	);
}
```

[View の props](view-text-button.md) に加えて、次の props を使えます。

## Props

### `allowFontScaling`

OS の文字サイズの設定を反映するかを指定します。子の文字にも継承します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `ellipsizeMode`

`numberOfLines` で切った所の見せ方です。`tail` は末尾に「…」を付け、`clip` は付けません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"tail" \| "clip"` | `"tail"` | すべて |

### `maxFontSizeMultiplier`

OS の文字サイズの倍率の上限です。1 より小さい値は使いません。子の文字にも継承します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `numberOfLines`

表示する行数の上限です。CSS の `line-clamp` と同じです。0 は上限なしです。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `selectable`

利用者が文字を選べるかを指定します。CSS の `user-select` と同じです。画面の文字は、指定がなくても選べます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | 親に従う | すべて |

### `selectionColor`

選んだ範囲の背景の色です。透ける色を指定してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | 半透明の青 | すべて |

## React Native との違い

- `ellipsizeMode` の `head` と `middle` はまだありません。
- `numberOfLines` で切った `clip` の文字をコピーすると、表示している分だけになります。
- `adjustsFontSizeToFit`、`minimumFontScale`、`onTextLayout`、`dataDetectorType` はまだありません。
- `textBreakStrategy`、`android_hyphenationFrequency`、`dynamicTypeRamp`、`suppressHighlighting` は、OS の文字描画を使う React Native の事情の props なので足していません。Ruvo は全 OS で同じ配置をします。
- `onPress`、`onLongPress`、`disabled`、読み上げの props は View と共通です。
