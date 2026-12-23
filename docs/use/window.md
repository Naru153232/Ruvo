# Window

デスクトップのウィンドウの題名、大きさ、全画面を変えます。

```tsx
import { Text, useEffect } from "velix";
import { Window } from "velix/device";

export function Editor({ name }: { name: string }) {
	useEffect(() => Window.apply({ title: name }), [name]);

	return <Text>{name}</Text>;
}
```

`Window.apply(options)` は取り消す関数を返します。`useEffect` から返すと、部品が消えたときに題名と全画面が元へ戻ります。

| 項目 | 値 | 省略時 |
|---|---|---|
| `title` | 改行を含まない、256 バイトまでの題名 | アプリの名前 |
| `width`、`height` | 中身の大きさ。1〜16384 で、両方を一緒に指定する | 変えない |
| `fullscreen` | `true` で全画面にする | `false` |

- 複数の部品が指定したときは、項目ごとに、後から指定したものを使います。
- 指定が変わったときだけ反映します。利用者が後から変えた大きさや全画面は、そのまま残ります。
- 取り消しても、大きさは元に戻しません。全画面の間に指定した大きさも反映しません。
- 全画面へ切り替わる途中で逆の指定をすると、OS が無視することがあります。
- 型に合わない値は `DeviceError`(`invalid`)になります。
- いまの大きさは `useViewport()` で読めます。

## 対応状況

macOS だけが対応します。大きさは 200 × 150 より小さくできません。ほかの環境では `Window.isAvailable()` が `false` で、指定を無視します。複数のウィンドウは作れません。テスト・ビルド・画面での確認は行っていません。

[メニューバー](menu-bar.md) ・ [Screen](screen.md)
