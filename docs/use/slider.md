# Slider

範囲の中の値を選びます。値はアプリが持ちます。

```tsx
import { Slider, state } from "velix";

const volume = state(30);

<Slider aria-label="音量" value={volume.value} onChange={(next) => (volume.value = next)} />;
```

- `min`(省略時 0)、`max`(100)、`step`(1)を指定できます。
- 押す、ドラッグする、矢印キー、Home、End で値が変わります。支援技術の増減も届きます。
- スライダーの上の指のドラッグは、スクロールにしません。
