# Canvas

四角形、円、楕円、線、多角形、曲線、文字、画像を座標で置きます。グラフや図のように、レイアウトの部品では作りにくい表示に使います。

```tsx
import { Canvas } from "ruvo";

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
| `rect` | `x`、`y`、`width`、`height`、`radius`、塗りと線 |
| `circle` | 中心の `x` と `y`、`radius`、塗りと線 |
| `ellipse` | 中心の `x` と `y`、`radiusX`、`radiusY`、塗りと線 |
| `line` | `x1`、`y1`、`x2`、`y2`、線 |
| `polygon` | `points`（`[x, y]` の並び）、`closed`（`false` で折れ線）、`fillRule`、塗りと線 |
| `path` | `d`（SVG の `d` 属性の書き方）、`fillRule`、塗りと線 |
| `text` | `x`、1 行目の上端の `y`、`text`、`fill`、`size`、`weight`、`align`（`"start"`、`"center"`、`"end"`） |
| `image` | `src`、`x`、`y`、`width`、`height`、`radius`。指定した大きさに伸ばす |

塗りと線には、次の指定を使います。

| 指定 | 内容 |
|---|---|
| `fill`、`stroke` | 色かグラデーション。どちらもなければ、要素の文字の色で塗る |
| `lineWidth` | 線の太さ。省略すると 1 |
| `dash` | 線と隙間の長さの繰り返し。`[6, 4]` は 6px の線と 4px の隙間 |
| `cap` | 線の端。`"butt"`、`"round"`、`"square"` |
| `join` | 線の角。`"miter"`、`"round"`、`"bevel"` |
| `fillRule` | 重なる部分の塗り方。`"nonzero"` か `"evenodd"` |

- 後の命令ほど手前に描きます。どの命令にも `opacity` を指定できます。
- 原点は余白と枠線の内側の左上で、単位は CSS の px です。はみ出した部分は見えません。
- 大きさは CSS で決めます。省略すると 300 × 150 です。
- 色は `#2563eb`、`red`、`rgb()`、`hsl()`、`currentColor` のように書きます。CSS の `var(--名前, 代わりの色)` も使え、`canvas` の要素の値になります。
- 描き直すときは、新しい配列を渡します。同じ配列の中身だけを変えても更新されません。
- 描けない命令は飛ばし、最初の 1 件の理由を警告に出します。1 つの Canvas で描けるのは 20,000 件までです。

## 曲線とグラデーション

```tsx
<Canvas
	aria-label="気温の変化。朝から昼にかけて上がる"
	style={{ width: 240, height: 120 }}
	commands={[
		{
			type: "path",
			d: "M0 90 C60 90 80 20 140 30 S220 60 240 40 V120 H0 Z",
			fill: {
				type: "linear",
				x1: 0,
				y1: 20,
				x2: 0,
				y2: 120,
				stops: [
					{ offset: 0, color: "#2563eb99" },
					{ offset: 1, color: "#2563eb00" },
				],
			},
		},
		{ type: "polygon", points: [[140, 16], [148, 4], [132, 4]], fill: "#dc2626" },
	]}
/>;
```

- `d` では `M`、`L`、`H`、`V`、`C`、`S`、`Q`、`T`、`A`、`Z` と、相対座標の小文字を使えます。円グラフの扇形は `A` で描けます。
- 円形のグラデーションは `{ type: "radial", x, y, radius, stops }` と書きます。
- グラデーションの座標は、図形ではなく Canvas の左上を原点とします。
- `stops` の `offset` は 0 から 1 で、昇順に 2 つ以上並べます。
- 文字の `fill` に使えるのは色だけです。

## 操作と読み上げ

押した位置は `onPointerDown` などの `event.offsetX` と `event.offsetY` で分かります。この値は枠の外側の左上からの位置なので、余白や枠線があれば、その分を引きます。図形ごとのイベントはありません。

中の文字と図形は支援技術に伝わりません。内容を `aria-label` で伝えてください。OS の文字サイズの設定も掛からないため、必要なら `useViewport().fontScale` を使って大きさを計算します。

## 対応していないもの

図形の回転、パスでの切り抜き、扇状に色が変わるグラデーション、画素の読み取りには対応していません。
