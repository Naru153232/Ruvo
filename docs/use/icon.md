# Icon

iOS と macOS の SF Symbols は [SymbolView](symbol-view.md) で表示します。

import した画像を、決まった大きさで表示します。`size` の省略時は 24px です。

```tsx
import { Icon } from "ruvo";
import search from "./search.png";

<Icon src={search} label="検索" />;
```

`color` を指定すると、絵柄の透けていない部分をその色で塗ります（`Image` の `tintColor` と同じ、すべての OS）。`label` を省略すると飾りとして扱い、支援技術には伝えません。組み込みの絵柄はありません。[npm のアイコン集](icon-libraries.md) は、この部品を使わずにそのまま表示できます。拡大してもぼけない [SVG](svg.md) も渡せます。ほかに [Image の props](image.md) を使えます。
