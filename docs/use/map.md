# MapView

地図を、画面の中の要素の位置に表示します。すべての OS で使えます。iOS と macOS は OS の地図 (MapKit)、ほかは OpenStreetMap のタイル画像が既定です。

```tsx
import { Text } from "ruvo";
import { MapView } from "ruvo/map";

export default function App() {
	return (
		<MapView
			style="height: 320px"
			center={{ latitude: 35.6812, longitude: 139.7671 }}
			zoom={14}
			markers={[{ id: "tokyo", latitude: 35.6812, longitude: 139.7671, title: "東京駅" }]}
			onMarkerPress={(id) => console.log(id)}
			fallback={<Text>東京駅: 千代田区丸の内</Text>}
		/>
	);
}
```

[View の props](view.md) も使えます。子は置けません。高さを省くと 300px です。

- 利用者が動かした後の範囲は `onRegionChange` で届きます。`region` か `center` の値を変えると、地図がそこへ移ります。
- `showsUserLocation` は、`ruvo/location` で[位置の許可](permissions.md)を得た後だけ効きます。地図が許可を求めることはありません。許可はおおよその位置なので、点もおおよその場所に出ます。
- 範囲の外の座標は無視します。
- 地図だけに意味を持たせず、住所などの文字も画面に置いてください。

## 提供元を選ぶ

`provider` で選びます。Apple でも、OS の地図のほかを選べます。

```tsx
// どの OS でも Google。鍵は Google Cloud で Map Tiles API を有効にして作ります。
<MapView provider={{ google: import.meta.env.RUVO_PUBLIC_MAPS_KEY! }} center={at} />

// Apple は MapKit、ほかは Google
<MapView provider={Platform.select({ ios: "native", macos: "native", default: { google: key } })} center={at} />

// ほかのタイルの提供元
<MapView provider={{ tiles: "https://example.com/{z}/{x}/{y}.png", attribution: "© 提供元" }} center={at} />
```

| `provider` | 内容 |
|---|---|
| `"native"` (既定) | iOS と macOS は MapKit。ほかは OpenStreetMap |
| `"openstreetmap"` | どの OS でも OpenStreetMap。鍵は不要。航空写真はありません |
| `{ google, language?, region? }` | Google の Map Tiles API。自分の鍵と料金、利用条件で使います |
| `{ tiles, attribution, satelliteTiles?, maxZoom? }` | `{z}` `{x}` `{y}` を含む 256px のタイル |

- OpenStreetMap の公開タイルは無償の共有サーバーで、[利用条件](https://operations.osmfoundation.org/policies/tiles/)があります。大量の利用やオフライン保存はできず、予告なく止められることがあります。公開するアプリでは `google` か `tiles` を勧めます。
- タイルの取得では、見ている場所が提供元に伝わります。アプリの説明やプライバシーの記載に含めてください。
- Google の鍵はアプリに含まれて配られます。Google Cloud で、使える API と使用量を制限してください。[publicEnv](public-env.md) で渡せます。
- 提供元の表示は地図の隅に出ます。消したり隠したりしないでください。

## Props

### `region`

見せる範囲 `{ latitude, longitude, latitudeDelta, longitudeDelta }`。`center` より優先します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `MapRegion` | なし | すべて |

### `center` `zoom`

中心と段階。0 で世界全体、1 増えるごとに 2 倍。0 から 20 で、省略すると 12。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Coordinate` / `number` | `zoom`: `12` | すべて |

### `markers`

目印 `{ id, latitude, longitude, title, color }` の配列。`id` は重ねません。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `MapMarker[]` | なし | すべて |

### `polylines`

線 `{ points, color, width }` の配列。色は `#rrggbb`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `MapPolyline[]` | なし | すべて |

### `mapType`

`"standard"` `"satellite"` `"hybrid"`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `MapType` | `"standard"` | すべて |

### `showsUserLocation`

OS の地図で今の位置を出します。タイル画像の地図では `userLocation` を使います。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | iOS、macOS の `"native"` |

### `provider`

地図の提供元。上の[提供元を選ぶ](#提供元を選ぶ)を参照してください。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `MapProvider` | `"native"` | すべて |

### `userLocation`

タイル画像の地図に出す現在地。`ruvo/location` で得た座標を渡します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Coordinate` | なし | タイル画像の地図 |

### `interactive`

`false` で、利用者が動かせなくなります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `true` | すべて |

### `onRegionChange`

動きが止まったときの範囲と `zoom`。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(region) => void` | なし | すべて |

### `onMarkerPress(id)` `onPress({ latitude, longitude })`

目印を押したとき、ほかの場所を押したとき。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `(id: string) => void` / `(at: Coordinate) => void` | なし | すべて |

### `fallback`

Google の鍵が空か使えないなど、地図を出せないときに表示するもの。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

## 表示の違い

- iOS と macOS の `"native"` は MapKit です。API キーはいりません。
- タイル画像の地図は、指かマウスで動かし、2本の指か右上の `+` `−` で拡大します。マウスのホイールでの拡大と、回転、傾きはありません。
- タイル画像の地図の目印は丸で表示し、押すと `title` を出します。
- MapKit の地図は、Modal などが重なる間は隠れます。タイル画像の地図は、ほかの要素と同じように重なります。
- 画面と実機では確認していません。
