# state（状態）

画面の値を入れて、変わったときに必要な部分だけ再描画するための箱です。

```tsx
import { View, Text, Button, state } from "velix";

const count = state(0);

export default function App() {
	return (
		<View>
			<Text>{count.value}</Text>
			<Button onPress={() => count.value++}>＋</Button>
		</View>
	);
}
```

## 使い方

- `state(初期値)` で作ります。モジュールの直下でも、コンポーネントの中でも使えます。
- 読むときと書くときは `.value` を使います。
- 値を変えると、読んでいる画面の部分だけが更新されます。
- `computed` を通して読む部品は、計算の結果が変わったときだけ更新されます。
- 保存して再読み込みしたとき、変数名などで対応が取れる状態は値を引き継ぎます。型が変わった状態は初期値に戻ります。

## コンポーネントの中で使う関数

`useState` は、コンポーネントの中で使えます。戻り値は `[値, 更新する関数]` の組です。

```tsx
const [count, setCount] = useState(0);
setCount((previous) => previous + 1);
```

## 関連

- 自分で作るフックと `createContext` は [フックとプロバイダー](context-and-hooks.md) を参照してください。
- 計算された値と副作用は [computed と effect](computed-and-effect.md) を参照してください。
- 入力欄の値の例は [入力](input.md) を参照してください。

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
