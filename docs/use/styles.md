# スタイル（CSS）

見た目は、`.css` ファイルに書きます。TSX の `className` で指定します。

```css
/* src/App.css */
:root {
	--primary: #2563eb;
}

.card {
	display: flex;
	flex-direction: column;
	gap: 12px;
	padding: 16px;
	border-radius: 12px;
	background-color: #ffffff;
}

.action {
	color: #ffffff;
	background-color: var(--primary);
}
```

```tsx
import { View, Text, Button } from "velix";

import "./App.css";

export default function App() {
	return (
		<View className="card">
			<Text>こんにちは</Text>
			<Button className="action">押す</Button>
		</View>
	);
}
```

## 使えること

- クラス名での指定（`className`）
- CSS 変数（`:root` で定義し、`var(--名前)` で使う）
- Flexbox の基本（`display: flex`、`gap`、`justify-content`、`align-items`）
- 角丸（`border-radius`）、余白、色、文字の大きさ

## CSS モジュール

`*.module.css` の名前で読み込むと、クラス名が重ならないように変わります。

```tsx
import styles from "./App.module.css";

<View className={styles.card} />;
```

## 端末ごとの見た目

`@media (platform: ios)` の条件か、`App.ios.css` のような端末別のファイルで切り替えます。[端末ごとに切り替える](platform.md) を見てください。

## 注意

- 対応している CSS の一覧は [CSS 対応表](../css-compatibility.md) にあります。
- `display: grid` と Grid の各プロパティは使えます。`position: sticky` も使えます（[CSS 対応表](../css-compatibility.md)）。
- `style` 属性でも指定できます。繰り返し使う見た目は、CSS にまとめてください。
