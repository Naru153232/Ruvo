# 写真を保存する、選んでもらう (iOS)

`velix/photos` の `Photos` で、作った画像を写真に保存したり、OS の選択画面で写真を選んでもらったりします。

```tsx
import { Button, Image, View, state } from "velix";
import { Photos } from "velix/photos";

/** 選んだ写真を表示する。選択画面は写真の許可なしで使える。 */
export default function App() {
	const source = state("");

	async function choose() {
		const [photo] = await Photos.pick({ limit: 1, maxDimension: 1024 });

		if (photo) {
			source.value = `data:${photo.type};base64,${photo.data}`;
		}
	}

	return (
		<View>
			<Button onPress={() => { void choose(); }}>写真を選ぶ</Button>
			{source.value ? <Image src={source.value} /> : null}
		</View>
	);
}
```

| 呼び出し | 結果 |
|---|---|
| `status(access)` / `requestAccess(access)` | `access` は `"readWrite"` か `"addOnly"` (保存だけ) |
| `save(base64, { kind?, extension? })` | 画像か動画を保存し、`{ id }` を返す |
| `pick({ limit?, maxDimension?, quality? })` | JPEG に変換した画像の配列。`limit` は 1 から 10 (0 は無制限)、長辺の既定は 2048 |

選んだ画像の合計はおよそ 2.8 MB までです。超えると `too_large` になるので、`maxDimension` か `quality` を下げます。動画の選択は未対応です。
