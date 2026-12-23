# Progress と Spinner

`Progress` は終わった割合を棒で示し、`Spinner` は終わりの分からない処理中を示します。どちらも `aria-label` で内容を伝えてください。

```tsx
import { Progress, Spinner } from "velix";

<Progress value={3} max={10} aria-label="送信" />;
<Spinner aria-label="読み込み中" />;
```

`value` は 0 から `max` の範囲に収めます。`max` の省略時と、正の数でないときは 1 です。
