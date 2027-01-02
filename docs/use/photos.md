# 写真を保存する、選んでもらう

`ruvo/photos` の `Photos` で、作った画像を写真に保存したり、OS の選択画面で写真を選んでもらったりします。

```tsx
import { Button, Image, View, state } from "ruvo";
import { Photos } from "ruvo/photos";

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

## OS ごとの動き

| OS | `pick` | `save` | 許可 |
|---|---|---|---|
| iOS | OS の写真選択画面 | 写真ライブラリ | 保存に必要 |
| macOS | ファイルの選択画面 (サイドバーの「写真」も選べる) | 写真ライブラリ | 保存に必要 |
| Android | 写真選択画面 (Android 12 以前は書類の選択画面) | MediaStore。Android 9 以前は保存先を選ぶ画面 | 不要 |
| Windows、Linux | ファイルの選択画面 | 「ピクチャ」フォルダ。`id` はファイル名 | 不要 |
| Web | ブラウザのファイル選択 | ダウンロード。`id` は null | 不要 |

許可が不要な OS では、`status` と `requestAccess` は `"authorized"` を返します。

## 制限

- `Image` の `src` に `data:image/jpeg;base64,...` または `data:image/png;base64,...` を渡せます。
  base64 を戻したファイルは 1 件 4 MiB までです。種類と中身が一致しない場合は読み込まず、
  失敗時のログにデータ URL は含めません。headless では展開後の画素数も 16,777,216 までです。
- 選んだ画像の合計はおよそ 2.8 MB までです。超えると `too_large` になるので、`maxDimension` か `quality` を下げます。
- iOS と macOS の `pick` は 1 枚ずつ調べます。1 枚でも画像を読み込めない、または JPEG に変換できない場合は、選択全体が `corrupt` で失敗します。途中まで変換した画像は返しません。
- `save` で保存できる画像や動画は、1 件 8 MiB までです。超えると `too_large` になります。
- 動画の選択は未対応です。
- Windows と Linux で選べるのは PNG、JPEG、GIF、WebP です (HEIC は未対応)。
- macOS と iOS の開発用アプリ (`ruvo dev`) では使えません。`ruvo build` で作ったアプリで使います。
