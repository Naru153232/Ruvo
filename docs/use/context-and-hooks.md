# 自分で作るフックとプロバイダー

React と同じ書き方で、処理をまとめたフックと、値を配るプロバイダーを作れます。テストと画面確認は行っていません。

```tsx
import { Button, createContext, useContext, useState } from "velix";
import type { Child } from "velix";

const Theme = createContext({ dark: false, toggle: () => {} });

/** 配色を持ち、中の部品に配る。 */
function ThemeProvider({ children }: { children?: Child }) {
	const [dark, setDark] = useState(false);
	const value = { dark, toggle: () => setDark((now) => !now) };

	return <Theme.Provider value={value}>{children}</Theme.Provider>;
}

/** 自分で作るフック。 */
function useTheme() {
	return useContext(Theme);
}

function ThemeButton() {
	const theme = useTheme();

	return <Button onPress={theme.toggle}>{theme.dark ? "暗い" : "明るい"}</Button>;
}

export default function App() {
	return (
		<ThemeProvider>
			<ThemeButton />
		</ThemeProvider>
	);
}
```

## 使えるフック

| 名前 | 内容 |
|---|---|
| `useState` | `[値, 更新する関数]` |
| `useReducer(reducer, 初期値, init?)` | `[値, dispatch]`。`dispatch` は描画をまたいで同じ関数。`init` があれば `init(初期値)` が最初の値 |
| `useEffect(fn, deps?)` | 描画の後の処理。戻り値で後片付け。React と同じく子から順に実行し、更新では後片付けをすべて先に済ませる |
| `useRef(初期値)` | `{ current }`。書き換えても描き直さない |
| `useMemo(fn, deps)` / `useCallback(fn, deps)` | `deps` が変わるまで同じ結果 |
| `useContext(context)` | 一番近い `Provider` の値。なければ `createContext` の初期値 |

## 注意

- フックはコンポーネントか別のフックの中で、毎回同じ順序で呼びます。
- `value` が前と違うと、`useContext` で読んでいる部品が描き直されます。オブジェクトは描画のたびに別の値になります。抑えるときは `useMemo` でまとめます。
- `createContext` はファイルの直下で呼びます。
- ルートの部品は `null`、文字列、複数の子も返せます。その間は、画面と同じ大きさの `view` が自動で全体を囲みます。

## 子の再評価を減らす

親を描き直しても、同じ文字、数、真偽値と、同じ参照の関数だけを受け取る子は評価し直しません。`onPress` などの関数は `useCallback` で固定します。配列やオブジェクトも受け取る子は `memo` で包むと、属性がすべて同じ参照の間は省きます。

```tsx
import { Button, memo, Text, useCallback, useState, View } from "velix";

const Row = memo(function Row({ item, onRemove }: { item: { id: number; name: string }; onRemove: (id: number) => void }) {
	return <Button onPress={() => onRemove(item.id)}>{item.name}</Button>;
});

export default function App() {
	const [items, setItems] = useState([{ id: 1, name: "りんご" }]);
	const [count, setCount] = useState(0);
	const remove = useCallback((id: number) => setItems((all) => all.filter((item) => item.id !== id)), []);

	return (
		<View>
			<Button onPress={() => setCount(count + 1)}>{count}</Button>
			{items.map((item) => <Row key={item.id} item={item} onRemove={remove} />)}
		</View>
	);
}
```

## npm の部品向けのフック

`velix/react` は、`useSyncExternalStore` と `useImperativeHandle` も用意します。npm の状態管理のライブラリや、`ref` で操作を公開する部品が使います。`useImperativeHandle` と `useLayoutEffect` は、どの部品の `useEffect` よりも先に実行します。
