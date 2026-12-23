# Screen

ステータスバーの表示、画面の向き、自動消灯を、表示している間だけ変えます。

```tsx
import { View, useEffect } from "velix";
import { Screen } from "velix/device";

export function Player() {
	useEffect(() => Screen.apply({ statusBarHidden: true, orientation: "landscape", keepAwake: true }), []);

	return <View />;
}
```

`Screen.apply(options)` は取り消す関数を返します。`useEffect` から返すと、部品が消えたときに元へ戻ります。

| 項目 | 値 | 省略時 |
|---|---|---|
| `statusBarHidden` | `true` でステータスバーを隠す | `false` |
| `statusBarContent` | 文字の色。`"auto"`(OS の配色)、`"light"`(明るい文字)、`"dark"`(暗い文字) | `"auto"` |
| `orientation` | `"auto"`、`"portrait"`、`"landscape"` | `"auto"` |
| `keepAwake` | `true` で、操作がなくても画面を消さない | `false` |

- 複数の部品が指定したときは、項目ごとに、後から指定したものを使います。
- 型に合わない値は `DeviceError`(`invalid`)になります。
- `Screen.supports("orientation")` のように、項目ごとに対応を調べられます。対応しない項目の指定は無視されます。
- Android と iOS は全項目、Web は `orientation` と `keepAwake` に対応します。ほかの環境は未対応です。

## Android

- 隠したステータスバーは、端から指を滑らせると一時的に出ます。
- 横向きと縦向きの中での上下の反転は、端末の自動回転の設定に従います。
- 画面分割の間や、Android 16 以降の大きな画面(短い辺が 600 dp 以上)では、OS が向きの指定を無視します。
- 権限は追加しません。

## iOS

- ステータスバーは、省略時も OS の規則に従います。横向きの iPhone では、指定がなくても隠れます。
- iOS 15 では、向きを指定しても画面はすぐに回りません。次に端末を回したときから、指定した向きに限られます。
- iPad では、画面分割やウィンドウ表示ができるアプリの向きの指定を OS が無視します。Velix のアプリはこれに当たります。
- 縦向きの上下の反転は iPad だけです。
- 権限は追加しません。

## Web

- `keepAwake` は、HTTPS か localhost のページで、対応するブラウザだけが使えます。タブを隠すと一時的に止まり、戻ると再開します。
- `orientation` は、ホーム画面に追加したアプリか全画面表示で起動したときだけ使えます。通常のタブと iOS のブラウザでは未対応です。

[SafeAreaView](safe-area-view.md) ・ [端末の操作](../api/device.md)
