# 引いて更新(RefreshView)

```tsx
import { RefreshView, Text, View, state } from "ruvo";

const loading = state(false);
const count = state(0);

/** 読み直す。 */
async function reload() {
	loading.value = true;
	count.value += 1;
	loading.value = false;
}

export default function App() {
	return (
		<View>
			<RefreshView refreshing={loading.value} onRefresh={() => void reload()}>
				<Text>{count.value} 回更新</Text>
			</RefreshView>
		</View>
	);
}
```

上端より下へ引いて離すと `onRefresh` が届きます。

[ScrollView](scroll-view.md) のスクロールの props も使えます。中身が収まっていても引けます。

## 制限

- 端より先へ引ける環境(iOS、macOS、Android)だけで届きます。Web と「動きを減らす」設定では届かないので、更新ボタンも用意してください。
