# FormSection、LabeledContent、GroupBox

設定画面の形を作る部品です。どの OS でも Ruvo が描きます。

```tsx
import { FormSection, GroupBox, LabeledContent, Switch, Text, View, state } from "ruvo";

const notify = state(true);

export default function App() {
	return (
		<View gap={16} padding={16}>
			<FormSection title="通知" footer="夜は届きません。">
				<Switch checked={notify.value} onChange={(next) => (notify.value = next)}>受け取る</Switch>
				<LabeledContent label="版" value="1.2.0" />
			</FormSection>
			<GroupBox title="保存"><Text>この端末に保存します。</Text></GroupBox>
		</View>
	);
}
```

`FormSection` は子を 1 行ずつ角の丸い面に並べ、間に線を引きます。開閉する見出しは [Accordion](display.md)、長い一覧は [SectionList](section-list.md) を使います。[View の props](view.md) も使えます。

## Props

### `title`

面や枠の上の見出し。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `footer`

`FormSection` の面の下の説明。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

### `label`

`LabeledContent` の左の名前。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `value`

`LabeledContent` の右の値。部品を置くときは子に書きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| number` | なし | すべて |
