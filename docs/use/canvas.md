# Canvas

四角形、円、線、文字、画像を座標で置きます。グラフや図のように、レイアウトの部品では作りにくい表示に使います。

```tsx
import { Canvas } from "velix";

const values = [40, 90, 65];

<Canvas
	aria-label="売上の推移。40、90、65"
	style={{ width: 240, height: 120 }}
	commands={[
		{ type: "line", x1: 0, y1: 110, x2: 240, y2: 110, stroke: "#9ca3af" },
		...values.map((value, index) => ({
			type: "rect" as const,
			x: 20 + index * 72,
			y: 110 - value,
			width: 48,
			height: value,
			radius: 4,
			fill: "#2563eb",
		})),
	]}
/>;
```

| `type` | 指定 |
|---|---|
| `rect` | `x`、`y`、`width`、`height`、`radius`、`fill`、`stroke`、`lineWidth` |
| `circle` | 中心の `x` と `y`、`radius`、`fill`、`stroke`、`lineWidth` |
| `line` | `x1`、`y1`、`x2`、`y2`、`stroke`、`lineWidth`、`cap`（`"butt"` か `"round"`） |
| `text` | `x`、1 行目の上端の `y`、`text`、`fill`、`size`、`weight`、`align`（`"start"`、`"center"`、`"end"`） |
| `image` | `src`、`x`、`y`、`width`、`height`、`radius`。指定した大きさに伸ばす |

- 後の命令ほど手前に描きます。どの命令にも `opacity` を指定できます。
- 原点は余白と枠線の内側の左上で、単位は CSS の px です。はみ出した部分は見えません。
- 大きさは CSS で決めます。省略すると 300 × 150 です。
- 色は `#2563eb`、`red`、`rgb()`、`hsl()`、`currentColor` のように書きます。CSS の `var()` は使えません。
- 描き直すときは、新しい配列を渡します。同じ配列の中身だけを変えても更新されません。
- 描けない命令は飛ばし、最初の 1 件の理由を警告に出します。1 つの Canvas で描けるのは 20,000 件までです。

## 操作と読み上げ

押した位置は `onPointerDown` などの `event.offsetX` と `event.offsetY` で分かります。この値は枠の外側の左上からの位置なので、余白や枠線があれば、その分を引きます。図形ごとのイベントはありません。

中の文字と図形は支援技術に伝わりません。内容を `aria-label` で伝えてください。OS の文字サイズの設定も掛からないため、必要なら `useViewport().fontScale` を使って大きさを計算します。

## 対応していないもの

曲線、多角形、グラデーション、図形の回転、画素の読み取りには対応していません。
