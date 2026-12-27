# MapView

OS の地図を、画面の中の要素の位置に表示します。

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

今の位置を出します。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `boolean` | `false` | すべて |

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

使えない環境で表示するもの。`isMapAvailable()` で分かります。

| 型 | 既定値 | 対応 OS |
|---|---|---|
| `Child` | なし | すべて |

## OS ごとの表示

- iOS と macOS は MapKit です。API キーはいりません。使わないアプリには組み込みません。`ruvo dev` でも使えます。
- Android、Web、Windows、Linux は `fallback` を表示します。Android の OS には地図の部品がなく、外部のライブラリと API キーが要るためです。
- 重ねた地図は、Modal などが重なる間は隠れます。
