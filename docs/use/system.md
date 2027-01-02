# 端末とアプリの状態を使う

`ruvo/system` の `System` で、電池や通信状態を調べたり、設定画面やほかのアプリを開いたりします。

```tsx
import { Text, View, state, useEffect } from "ruvo";
import { System } from "ruvo/system";

/** オフラインになったら知らせる。 */
export default function App() {
	const online = state(true);

	useEffect(() => System.onConnectivityChange((value) => { online.value = value.connected; }), []);

	return <View><Text>{online.value ? "オンライン" : "オフライン"}</Text></View>;
}
```

| 呼び出し | 結果 |
|---|---|
| `device()` | 機種、OS の版、言語、時間帯、シミュレーターか。分からない項目は空 |
| `app()` | 識別子、版、ビルド番号 |
| `battery()` / `onBatteryChange` | 残量 (0 から 1、電池がなければ null) と充電の状態 |
| `power()` / `onPowerChange` | 省電力モードと端末の温度の段階 |
| `connectivity()` / `onConnectivityChange` | つながっているか、通信料のかかる回線か、省データモードか |
| `brightness()` / `setBrightness(value)` | 画面の明るさ (0 から 1) |
| `openSettings()` | このアプリの設定画面を開く |
| `openURL(url)` | https、http、mailto、tel、sms、facetime、maps、itms-apps を OS で開く。押下の処理の中で呼ぶ。空白や日本語は `encodeURI` で符号化する |
| `appIcon()` | [アイコンの切り替え](app-icon.md)の可否と現在の名前。既定なら名前は `null` |
| `setAppIcon(name)` | `alternateIcons` の登録名に切り替える。`null` で既定に戻す |
| `setIdleTimerDisabled(disabled)` | 自動ロックや画面の消灯を止める |

## 通信状態の取得と復帰

`System.connectivity()` は一度だけ現在の状態を調べます。`System.onConnectivityChange` は監視を始めたときの値と、その後の変化を知らせます。ネイティブ版は `Device.on("connectivity", ...)` と監視を共有し、最後の購読が解除されるまで監視を続けます。前面に戻ると再取得し、同じ状態なら重ねて通知しません。

iOS と macOS の `connected` は [NWPath の状態](https://developer.apple.com/documentation/network/nwpath/status-swift.enum/satisfied) から決まります。個別のサーバーへの到達や要求の成功は、実際の通信結果で判断してください。

## OS ごとの対応

○ は使える、△ は制限つき、× は `unavailable` です。

| 呼び出し | iOS | Android | macOS | Windows | Linux | Web |
|---|---|---|---|---|---|---|
| `device` | ○ | ○ | ○ | ○ | ○ | △ 機種と OS の版は空 |
| `app` | ○ | ○ | ○ | △ build は版と同じ | △ build は版と同じ | × ブラウザのアプリには識別子と版がない |
| `battery` と通知 | ○ | ○ | ○ | ○ | ○ | △ Battery Status があるブラウザだけ |
| `power` と通知 | ○ | ○ | ○ | △ 温度は unknown | △ 温度は unknown | × API がない |
| `connectivity` と通知 | ○ | ○ | ○ | △ つながりの有無だけ | △ つながりの有無だけ | △ 回線の種類は Network Information があるときだけ |
| `brightness` / `setBrightness` | ○ | △ このアプリの画面だけを変える | × 公開の API がない | △ 内蔵の画面だけ | △ 内蔵の画面と logind があるときだけ | × API がない |
| `openSettings` | ○ | ○ | △ プライバシーの設定を開く | △ アプリの一覧を開く | △ GNOME か KDE の設定を開く | × ページから開けない |
| `openURL` | ○ | △ 開けるアプリがない種類は unavailable | ○ | ○ | △ `xdg-open` が必要 | △ ブラウザが扱える種類だけ |
| `appIcon` | ○ | ○ | × `supported: false` | × `supported: false` | × `supported: false` | × `supported: false` |
| `setAppIcon` | ○ | ○ | × | × | × | × |
| `setIdleTimerDisabled` | ○ | ○ | ○ | ○ | △ `gnome-session-inhibit` か `systemd-inhibit` が必要 | △ Wake Lock があるブラウザだけ |

- アプリごとの設定画面がある OS は iOS と Android だけです。
- macOS、Windows、Linux には、アプリの実行中にアイコンを別の登録済みアイコンへ切り替える共通の仕組みがないため、`setAppIcon` は使えません。
- Windows と Linux の通知は、2 秒ごとに読み直して変わったときに届きます。
- Web では、`onPowerChange` は何も届きません。
- `ruvo dev` の開発用アプリでは、`app()` はアプリの設定ではなく開発用アプリの値を返します。
