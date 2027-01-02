# アプリのアイコン

正方形の PNG を 1 枚用意して、`ruvo.config.ts` に書きます。192 画素以上が必要で、1024 画素をおすすめします。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	appId: "com.example.myapp",
	icon: "icon.png",
});
```

`ruvo build` が、対象ごとの形を作ります。

| 対象 | 入る場所 |
|---|---|
| iOS、macOS | アプリのアイコン (`--release` の iOS は透過のない PNG が必要) |
| Android | ランチャーのアイコン |
| Windows | `Ruvo.exe` のアイコン、ウィンドウと通知領域 |
| Linux | `icon.png` とウィンドウ。`install.sh` を実行すると、アプリの一覧に登録する |
| Web | favicon、ホーム画面のアイコン、`manifest.webmanifest` |

## OS ごとに変える

`ios`、`android`、`macos`、`windows`、`linux`、`web` の欄の `icon` は、その対象だけで共通の `icon` より優先します。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	icon: "icon.png",
	ios: { icon: "icon-ios.png" },
	android: { icon: "icon-android.png" },
});
```

`ruvo dev` の開発用アプリには反映しません。

## アプリ内から切り替える (iOS、Android)

既定の `icon` と、切り替え先の `alternateIcons` を `ruvo.config.ts` に書きます。
名前は英小文字で始め、英小文字、数字、`_` の 40 文字以内にします。登録できるのは 10 個までです。
`ios` や `android` の欄に `alternateIcons` を書くと、その OS では共通の一覧を丸ごと置き換えます。

```ts
import { defineConfig } from "ruvo/config";

export default defineConfig({
	icon: "icon.png",
	alternateIcons: { dark: "icon-dark.png", gold: "icon-gold.png" },
});
```

設定や画像を変更したら、`ruvo build ios` または `ruvo build android` で作り直します。
`ruvo dev` の開発用アプリには切り替え用の画像が入りません。

| 呼び出し | 結果 |
|---|---|
| `await System.appIcon()` | `supported` は切り替えられるか、`name` は現在の登録名。既定の画像なら `null` |
| `await System.setAppIcon("dark")` | `dark` に登録した画像に変更 |
| `await System.setAppIcon(null)` | 既定の `icon` に戻す |

```tsx
import { Button, Text, View, useEffect, useState } from "ruvo";
import { System } from "ruvo/system";
import type { AppIconState } from "ruvo/system";

/** 切り替えた後に OS から現在の名前を読み直す。 */
export default function App() {
	const [icon, setIcon] = useState<AppIconState | null>(null);
	const [busy, setBusy] = useState(false);
	const [error, setError] = useState("");

	useEffect(() => {
		System.appIcon().then(setIcon, () => setError("アイコンを確認できませんでした"));
	}, []);

	/** 変更中は次の操作を待つ。 */
	async function change(name: string | null) {
		setBusy(true);
		setError("");

		try {
			await System.setAppIcon(name);
			setIcon(await System.appIcon());
		} catch {
			setError("アイコンの変更結果を確認できませんでした");
		} finally {
			setBusy(false);
		}
	}

	if (!icon) {
		return <Text>{error || "確認中…"}</Text>;
	}

	if (!icon.supported) {
		return <Text>このアプリではアイコンを変えられません</Text>;
	}

	return (
		<View>
			<Text>現在のアイコンは {icon.name ?? "既定"}</Text>
			<Button disabled={busy} onPress={() => change("dark")}>暗い色</Button>
			<Button disabled={busy} onPress={() => change("gold")}>金色</Button>
			<Button disabled={busy} onPress={() => change(null)}>元に戻す</Button>
			{error && <Text>{error}</Text>}
		</View>
	);
}
```

- 登録がない場合や macOS、Windows、Linux、Web では、`appIcon()` が `{ supported: false, name: null }` を返し、変更は `unavailable` で失敗します。
- 切り替え先には画像のパスではなく登録名を指定します。切り替えに対応するアプリでの未登録名や、引数の省略、空文字は `invalid` で失敗します。
- iOS は切り替えたときに OS の通知が出ます。`--release` では、別のアイコンも透過のない PNG にします。
- Android では、切り替えたときにアプリの画面が閉じてホーム画面に戻る場合があります。
  入力中の内容は切り替え前に保存してください。
  反映までに少し時間がかかり、ホーム画面によってはショートカットが消えることもあります。
- Android では、アプリを更新しても選択中の登録名が残っていれば、そのアイコンを使い続けます。
  登録名がなくなってホーム画面から開けなくなった場合は、OS から更新の通知を受けると既定のアイコンに戻します。

## 制限

- 角丸や余白は付けません。画像をそのまま縮小します。
