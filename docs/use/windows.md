# Windows だけの機能

`velix/windows` は Windows でだけ使えます。ほかの環境では `Windows.isAvailable()` が `false` で、呼び出しは `unavailable` になります。

```tsx
import { Button, Text, View, state, useEffect } from "velix";
import { Windows } from "velix/windows";

export default function App() {
	const chosen = state("");

	useEffect(() => Windows.onTraySelect((id) => { chosen.value = id; }), []);

	const start = () => {
		if (!Windows.isAvailable()) {
			return;
		}

		void Windows.setTray({ tooltip: "Velix", items: [{ id: "open", title: "開く" }] });
		void Windows.showNotification("完了", "処理が終わりました");
		void Windows.setProgress(0.5);
	};

	return (
		<View>
			<Button onPress={start}>試す</Button>
			<Text>{chosen.value}</Text>
		</View>
	);
}
```

| 呼び出し | 内容 |
|---|---|
| `accentColor()` / `onAccentColorChange` | アクセントカラー (`#rrggbb`) |
| `setBackdrop("mica")` | Mica などの背景。中身は不透明に描くので、見えるのはタイトルバー。Windows 11 だけ |
| `setProgress(0.5, "paused")` | タスクバーの進み具合。`"indeterminate"` は不定、`null` で消す |
| `setJumpList(tasks)` | タスクバーの右クリックに出る項目 (8 件まで)。選ぶと `args` を付けて起動する |
| `showNotification(title, body)` / `onNotificationClick` | トースト通知 |
| `setTray(options)` / `removeTray()` | 通知領域のアイコンとメニュー |
| `onTrayClick` / `onTraySelect` | アイコンの左クリックと、メニューの選択 |
| `setKeepRunning(true)` | 閉じるボタンを押しても終了せず、通知領域に残る。先に `setTray` が必要。アイコンを押すと戻る |
| `showWindow()` / `quit()` | 隠れているか最小化したウィンドウを戻す / アプリを終える |
| `associateFile({ extension, description })` | 「プログラムから開く」の候補に加える。`removeFileAssociation` で消す |
| `launchArguments()` / `readLaunchFile()` | 起動時の引数と、渡されたファイルの内容 (UTF-8、512 KiB まで) |

暗い配色は、どの OS でも使える `SystemTheme` (`velix/device`) か CSS の `prefers-color-scheme` を使います。

## 閉じても動かし続ける

```ts
await Windows.setTray({ tooltip: "Velix", items: [{ id: "quit", title: "終了" }] });
await Windows.setKeepRunning(true);
Windows.onTraySelect((id) => { if (id === "quit") void Windows.quit(); });
```

定期的な処理は [`velix/background-tasks`](background-tasks.md) で予約します。Windows の起動時にアプリを自動で始める機能はまだありません。

## 制限

- ジャンプリストやファイルから開くと、アプリがもう一つ起動します。起動中のアプリには渡しません。
- 通知は通知領域のアイコンから出すので、通知を出すとアイコンが残ります (`removeTray()` で消せます)。
- アイコンは OS の標準の絵柄です。
- 関連付けとジャンプリストは、起動した実行ファイルを登録します。`velix build windows` の配布版で使ってください。
- ビルド、テスト、Windows での実行はまだしていません。
