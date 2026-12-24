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
| `useReducer(reducer, 初期値)` | `[値, dispatch]` |
| `useEffect(fn, deps?)` | 描画の後の処理。戻り値で後片付け |
| `useRef(初期値)` | `{ current }`。書き換えても描き直さない |
| `useMemo(fn, deps)` / `useCallback(fn, deps)` | `deps` が変わるまで同じ結果 |
| `useContext(context)` | 一番近い `Provider` の値。なければ `createContext` の初期値 |

## 注意

- フックはコンポーネントか別のフックの中で、毎回同じ順序で呼びます。
- `value` が前と違うと、`useContext` で読んでいる部品が描き直されます。オブジェクトは描画のたびに別の値になります。抑えるときは `useMemo` でまとめます。
- `createContext` はファイルの直下で呼びます。
