# 端末とアプリの状態を使う (iOS)

`velix/system` の `System` で、電池や通信状態を調べたり、設定画面やほかのアプリを開いたりします。

```tsx
import { Text, View, state, useEffect } from "velix";
import { System } from "velix/system";

/** オフラインになったら知らせる。 */
export default function App() {
	const online = state(true);

	useEffect(() => System.onConnectivityChange((value) => { online.value = value.connected; }), []);

	return <View><Text>{online.value ? "オンライン" : "オフライン"}</Text></View>;
}
```

| 呼び出し | 結果 |
|---|---|
| `device()` | 機種、OS の版、言語、時間帯、シミュレーターか |
| `app()` | 識別子、版、ビルド番号 |
| `battery()` / `onBatteryChange` | 残量 (0 から 1) と充電の状態 |
| `power()` / `onPowerChange` | 省電力モードと端末の温度の段階 |
| `connectivity()` / `onConnectivityChange` | つながっているか、通信料のかかる回線か、省データモードか |
| `brightness()` / `setBrightness(value)` | 画面の明るさ (0 から 1) |
| `openSettings()` | このアプリの設定画面を開く |
| `openURL(url)` | https、mailto、tel、sms、facetime、maps、itms-apps を OS で開く。押下の処理の中で呼ぶ |
| `appIcon()` / `setAppIcon(name)` | 別のアイコンへの切り替え (アイコンの登録は未対応) |
| `setIdleTimerDisabled(disabled)` | 自動ロックを止める |
