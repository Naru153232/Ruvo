# Image

画像を表示します。画像を背景にして子を重ねるときは `ImageBackground` を使います。

```tsx
import { Image, ImageBackground, Text } from "ruvo";
import logo from "./logo.png";

export default function App() {
	return (
		<ImageBackground src="https://example.com/sky.jpg" style={{ height: 200 }}>
			<Text>背景の上の文字</Text>
			<Image src={logo} alt="Ruvo のロゴ" width={64} height={64} resizeMode="contain" />
		</ImageBackground>
	);
}
```

- 画像ファイル（png、jpg、jpeg、webp、gif、svg）を `import` すると、識別子の文字列が得られます。その文字列を `src` に渡します。
- `https://` の URL も渡せます。`http://` には設定の [`allowHttp`](network.md#http-で通信する) が必要です。ヘッダーの指定はできません。
- ネイティブでは同じ URL の画像をまとめて取得します。画面ごとに同時に 6 件、順番待ちは 1,024 件までです。待ち行列がいっぱいのときに新しい URL を指定すると `onError` が呼ばれます。大量の画像は [VirtualList](virtual-list.md) で必要な分だけ表示してください。
- 最近取得した画像は合計 32 MiB、256 件までメモリに残し、メモリ警告で手放します。Web はブラウザのキャッシュに任せます。
- 1 枚は 8 MiB までです。
- ネイティブでは、表示する大きさに合わせて画像を縮めて持ちます。拡大したときは元のファイルから長い辺 4,096 画素まで展開し直します。展開した画素の合計が上限 (iOS と Android は 96 MiB、ほかは 256 MiB) を超えると画面外の画像から手放し、また見えるときに戻します。配置に使う大きさと `onLoad` の値は変わりません。Web はブラウザに任せます。
- 撮影した写真は、[カメラ](../api/camera.md) の `src` を渡します。
- [View の props](view.md) も使えます。

## 配布版での機能選択

`Image`、`ImageBackground`、`image` の `src` と `source`、`Avatar` の `src` を調べます。タブの `icon` と `selectedIcon` に直接書いた URL も対象です。説明文に書いた URL や外部ブラウザに渡すリンクは対象外です。URL を組み立てる式や、実行時まで出所の分からない値には、外部からの取得と PNG・JPEG・GIF・WebP の展開を含めます。

間接的な呼び出しなどで自動判定が合わないときには、[設定](../api/configuration.md) の `remoteImages` に `true` を指定できます。動的に選ぶ画像がすべて同梱素材や撮影した写真の場合は `false` で追加を省けます。通信 API や動画など別の機能が必要とする権限と、同梱素材の展開はそのまま残ります。`ruvo inspect --json` で選ばれた機能を確認できます。

## Props

### `alt`

読み上げと代替の文字です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `blurRadius`

ぼかしの強さ(px)です。ぼかしは枠の外側にも少し広がります。指定すると CSS の `filter` より後に書いた扱いになり、`style` の `filter` があればそちらが勝ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number` | なし | すべて |

### `imageStyle`

`ImageBackground` だけの属性です。背景の画像に当てる CSS を指定します。`style` は全体の箱に当たります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Style` | なし | すべて |

### `onError`

読み込みに失敗したときに呼びます。理由は記録に出ます。親の要素には伝わりません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onLoad`

表示できるようになったときに、画像の大きさを受け取ります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(event: { width: number; height: number }) => void` | なし | すべて |

### `onLoadEnd`

成功でも失敗でも、読み込みが終わったら呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `onLoadStart`

読み込みを始めるときに呼びます。`src` が変わるたびに呼びます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `() => void` | なし | すべて |

### `resizeMode`

枠への合わせ方です。`cover` は枠を埋めてはみ出しを切り、`contain` は全体を収め、`stretch` は引き伸ばし、`center` は大きいときだけ縮めて中央に置きます。CSS の `object-fit` でも指定できます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `"cover" \| "contain" \| "stretch" \| "center"` | CSS に従う(`ImageBackground` は `cover`) | すべて |

### `source`

React Native の書き方です。`src` があれば `src` が勝ちます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string \| { uri: string; width?: number; height?: number }` | なし | すべて |

### `src`

画像の場所です。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `tintColor`

透けていない部分を、指定の色一色で塗ります。単色のアイコンの色を変えるのに使います。CSS では `tint-color` と書きます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `string` | なし | すべて |

### `width`、`height`

縦横の大きさです。数値は px です。`className` や `style` でも指定できます。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `number \| string` | 画像の大きさ | すべて |

## React Native との違い

- `resizeMode` の既定値は `cover` ではなく、CSS と同じ引き伸ばしです。
- `resizeMode="repeat"`、`capInsets`、`resizeMethod`、`resizeMultiplier`、`progressiveRenderingEnabled`、`fadeDuration` はありません。
- `defaultSource` と `loadingIndicatorSource` はありません。`onLoad` と `useState` で代わりの表示を切り替えます。
- `onProgress`、`onPartialLoad`、`Image.getSize`、`Image.prefetch` はありません。取得は一括で、途中の量を通知しません。
- `srcSet`、`crossOrigin`、`referrerPolicy` はありません。画面の密度ごとの切り替えとヘッダーの指定に対応していません。
- 対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
