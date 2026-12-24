# ライブアクティビティを出す (iOS 16.2 以降)

`velix/live-activities` の `LiveActivities` で、配達や試合、タイマーなど続いている出来事を、ロック画面と Dynamic Island に表示します。

```tsx
import { Button, View } from "velix";
import { LiveActivities } from "velix/live-activities";

let current = "";

/** 配達の進み具合を表示し、到着したら終える。 */
export default function App() {
	async function start() {
		current = await LiveActivities.start("delivery", {
			title: "配達中", subtitle: "あと 3 件", progress: 0.4, symbol: "bicycle", tint: "#ff7a00",
			endsAt: Date.now() + 20 * 60 * 1000,
		});
	}

	async function arrive() {
		await LiveActivities.update(current, { title: "到着しました", progress: 1, symbol: "checkmark.circle" },
			{ alert: { title: "到着しました" } });
		await LiveActivities.end(current, { dismissal: "default" });
	}

	return (
		<View>
			<Button onPress={() => { void start(); }}>開始</Button>
			<Button onPress={() => { void arrive(); }}>到着</Button>
		</View>
	);
}
```

## 表示の形

表示は決まった形で、内容 (`ActivityContent`) だけを変えます。

| 項目 | ロック画面 | Dynamic Island |
|---|---|---|
| `symbol` (SF Symbols の名前) | 左のアイコン | 左、小さい表示、最小の表示 |
| `title` / `subtitle` | 見出しと説明 | 中央と下 |
| `value` か `endsAt` | 右の値か残り時間 | 右 |
| `progress` (0 から 1) | 下の進み具合 | 下 |
| `tint` (`#rrggbb`) | アイコンと進み具合の色 | 同じ |

## 呼び出し

| 呼び出し | 結果 |
|---|---|
| `enabled()` | 利用者が設定で許しているか |
| `start(name, content, { staleDate?, relevance?, push? })` | 識別子。`push: true` でサーバーから更新するトークンが `onPushToken` に届く |
| `update(id, content, { alert? })` | 表示を変える。`alert` で端末を鳴らす |
| `end(id, { content?, dismissal?, dismissAt? })` | 終える。`"immediate"` ですぐ消す |
| `list()` | 今の活動 |
| `onStateChange` / `onPushToken` / `onPushToStartToken` | 状態の変化とトークン |

- 表示はウィジェットと同じ拡張機能に入ります。`velix build ios` が、使うアプリにだけ入れて Info.plist に `NSSupportsLiveActivities` を書きます。
- 内容は全体で 4 KB までです。自由な部品の組み合わせは未対応です。
