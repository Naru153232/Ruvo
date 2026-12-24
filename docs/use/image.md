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

## 注意

- 1 ファイルは 8 MiB までです。
- SVG は Web で表示できます。ほかの環境での表示は未確認です。
- 撮影した写真などの実行時の画像は、[カメラ](../api/camera.md) の `src` を渡します。

## 対応状況

対応する環境は [プラットフォーム対応表](../platform-support.md) を参照してください。
