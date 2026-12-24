# 遅延読み込み(lazy)

画面や部品を、初めて表示するときに読み込みます。読み込む間は [Suspense](suspense.md) の `fallback` を表示します。

```tsx
import { Button, Suspense, Text, View, lazy, useState } from "velix";

const Settings = lazy(() => import("./Settings"));

export default function App() {
	const [open, setOpen] = useState(false);

	return (
		<View>
			<Button onPointerDown={() => void Settings.preload()} onPress={() => setOpen(true)}>
				設定
			</Button>
			{open && (
				<Suspense fallback={<Text>読み込み中</Text>}>
					<Settings />
				</Suspense>
			)}
		</View>
	);
}
```

`src/Settings.tsx` は部品を default export します。`lazy()` はファイルの直下で呼びます。`preload()` で表示する前に読み込めます。

## 分かれるもの

コンパイラは `import()` の先と、そこだけが使うモジュールを分けて扱い、表示するまで評価しません。`velix inspect --json` の `lazyModules` で確認できます。JavaScript の配布ファイルは一つのままで、転送量は減りません([判断](../decisions/lazy.md))。
