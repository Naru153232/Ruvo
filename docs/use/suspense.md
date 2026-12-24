# 読み込み中の表示(Suspense)

子の読み込みが終わるまで `fallback` を表示します。読み込み中かどうかを部品ごとに調べる必要はありません。

```tsx
import { Button, Suspense, Text, View, createResource } from "velix";

const names = createResource(async (id: number) => `利用者${id}`);

function Name(props: { id: number }) {
	return <Text>{names.read(props.id)}</Text>;
}

export default function App() {
	return (
		<View>
			<Suspense fallback={<Text>読み込み中</Text>}>
				<Name id={1} />
			</Suspense>
			<Button onPress={() => names.reload(1)}>読み直す</Button>
		</View>
	);
}
```

`Suspense` が待てるのは次の三つです。

| 読み方 | 用途 |
|---|---|
| `createResource(load)` の `read(key)` | key ごとに結果を保存して共有する。ファイルの直下で作る |
| `useResource(load, deps)` の `read()` | 部品の中で読み込み、下の部品で値を読む |
| [`lazy()`](lazy.md) で作った部品 | 画面や部品を初めて表示するときに読み込む |

## useResource と使う

```tsx
function Profile(props: { user: Resource<string> }) {
	return <Text>{props.user.read()}</Text>;
}

function Page() {
	const user = useResource(async () => "Sora", []);

	return (
		<Suspense fallback={<Spinner aria-label="読み込み中" />}>
			<Profile user={user} />
		</Suspense>
	);
}
```

`read()` は `useResource` を呼んだ部品では使えません。待つ間にその部品ごと外れ、読み込みが始まらないためです。

## 失敗

読み込みの失敗は [ErrorBoundary](error-boundary.md) が受け止めます。`Suspense` の外側に置きます。やり直すときは `reload(key)` を呼んでから `reset()` を呼びます。

## 制限

- 表示中の子が読み込みを待ち始めると、`fallback` に切り替わり、子の state は残りません。`reload()` の間は前の値を表示するので切り替わりません。
- 画面の根が `Suspense` の場合、`fallback` と子は一つの要素にします。
- `createResource` は読んだ key の結果を保持し続けます。

`createResource` の保存は、`remove(key)` で捨てます。`remove()` はすべて捨てます。検索語などを `key` にするときは、使い終わったものを捨ててください。表示中の部品は読み直します。
