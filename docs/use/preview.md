# ファイルのプレビュー

`previewFile()` は、画像、PDF、文書、表計算などのファイルを iOS 標準の画面 (Quick Look) で開きます。

```tsx
import { Button, Text } from "ruvo";
import { isPreviewAvailable, previewFile } from "ruvo/preview";
import guide from "./guide.pdf";

export default function App() {
	if (!isPreviewAvailable()) {
		return <Text>この環境では開けません</Text>;
	}

	return (
		<Button
			onPress={async () => {
				try {
					await previewFile(guide, { name: "案内.pdf", title: "使い方の案内" });
				} catch (error) {
					console.log(error);
				}
			}}
		>
			案内を開く
		</Button>
	);
}
```

| 引数 | 意味 |
|---|---|
| 1 つ目 | `import` した素材、[ruvo/files](../api/files.md) の `{ file: "名前" }`、`{ data, name }` (`data` は `Uint8Array`) のどれか |
| `name` | 拡張子を含む名前。OS は拡張子で種類を決めます。省略すると素材かファイルの名前 |
| `title` | 画面の上に出す題名。省略すると名前 |

- 押下の処理の中で、最初の `await` より前に呼びます。利用者が閉じると完了します。
- 失敗は `DeviceError` です。拡張子のない名前と、OS が開けない種類は失敗します。ほかの画面を開いている間は `busy` です。
- URL は渡せません。先に [Network](network.md) で読み、`{ data, name }` で渡します。
- 大きさは 8MiB まで、`{ file }` は 4MiB までです。
- 画面には OS の共有ボタンが出ます。見せたくない内容には使わないでください。

iOS だけで使えます。`ruvo dev ios` でも使えます。Swift はコンパイルしておらず、実機と画面では未確認です。
画面の中に PDF を置くには [PdfView](pdf-view.md) を使います。
