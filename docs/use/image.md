# Image（画像）

画像を表示する部品です。

```tsx
import { Image } from "velix";

import logo from "./logo.png";

export default function App() {
	return <Image className="logo" src={logo} alt="Velix のロゴ" />;
}
```

## 使い方

- 画像ファイル（png、jpg、jpeg、webp、gif、svg）を `import` すると、識別子の文字列が得られます。その文字列を `src` に渡します。
- `alt` は読み上げと代替の文字です。省略できますが、意味のある画像には付けてください。
- 大きさは `className` か `style` で指定します。

## サーバーの画像

`src` に `https://` の URL を渡すと、取得して表示します。

```tsx
<Image className="photo" src="https://example.com/photo.jpg" alt="商品の写真" />
```

- 取得した中身はメモリに合計 32 MiB まで残し、同じ URL は取得し直しません。終了すると消えます。Web はブラウザのキャッシュに任せます。
- 1 枚は 8 MiB までです。`http://` と、ヘッダーの指定はできません。
- コードに `https://` があるアプリには、通信と画像の展開の機能を自動で入れます。URL をサーバーから受け取るだけの場合は `velix/network` を使っていれば入ります。

## 注意

- 1 ファイルは 8 MiB までです。
- SVG はすべての環境で表示します。`viewBox` があれば、枠の比が違っても引き伸ばさず、中央に収めます。詳しくは [SVG](svg.md) を参照してください。
- 撮影した写真などの実行時の画像は、[カメラ](../api/camera.md) の `src` を渡します。

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。

## 読み込みの通知

`onLoad` は表示できるようになったときに画像の `width` と `height` を受け取ります。`onError` は読み込みに失敗したときに呼びます。理由は記録に出ます。親の要素には伝わりません。
