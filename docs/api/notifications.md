# この端末に通知を出す

[お茶の時間](../../examples/notifications/src/App.tsx) は、通知の状態を調べてから、許可の確認と一件の投稿を別々のボタンで行います。許可に同意しただけで通知が出ることはありません。

```sh
ruvo dev ios android --root examples/notifications
ruvo build macos --root examples/notifications
open examples/notifications/dist/macos/Ruvo.app
```

起動後に「設定を再確認」を押しても確認画面は出ません。状態が「未設定」なら「通知の許可を求める」を選べます。「オン」のときに「通知を送る」を押すと、画面の題名と本文を使ってローカル通知を一件投稿します。外部サーバーとの通信は不要です。ロック画面に出て困る情報は入れないでください。

「未確認」は端末の設定を読み取れなかった場合です。申請と投稿はできません。「設定を再確認」を押し、再び失敗した場合は少し待ってからもう一度確認してください。

## 端末の設定を変えずに試す

次の例は `src/App.tsx` に貼り付けて動かせます。テスト用の代役は許可の状態と投稿の記録をメモリ内に持ち、OS の設定や実際の通知には触れません。`"granted"` を `"denied"` に変えると、拒否後の表示も試せます。

```tsx
/** 検査用の通知サービスを使い、許可と送信を分ける。 */
import { Button, Text, View, state } from "ruvo";
import { createNotificationMock } from "ruvo/testing";

const test = createNotificationMock("granted");

/** 同意したあと、もう一度ボタンを押したときだけ通知を記録する。 */
export default function App() {
	const label = state("許可を確認");

	/** 確認した結果に応じて次の操作を選ぶ。 */
	async function press() {
		if (label.value === "許可を確認") {
			const answer = await test.permissions.request("notifications");
			label.value = answer === "granted" ? "一件送る" : "許可されていません";
		} else if (label.value === "一件送る") {
			await test.notifications.show({ title: "お茶の時間" });
			label.value = "記録しました";
		}
	}

	return (
		<View>
			<Button onPress={() => { void press(); }}>{label.value}</Button>
			<Text>{"記録 " + test.posted.length + " 件"}</Text>
		</View>
	);
}
```

## アプリで使う

```ts
/** 通知機能を明示して、状態を取得する。 */
import { Notifications, Permissions } from "ruvo/notifications";
import type { PermissionState } from "ruvo/notifications";

/** 起動時と設定画面から戻ったときに使える。 */
async function readStatus(): Promise<PermissionState | "unavailable"> {
	if (!Permissions.isAvailable("notifications")) return "unavailable";
	return Permissions.query("notifications");
}

/** 許可を確認するボタンから直接呼び出す。 */
function request() {
	return Permissions.request("notifications");
}

/** 許可を確認した後、別のボタンから直接呼び出す。 */
function send() {
	return Notifications.show({ title: "お茶の時間", body: "温かい一杯で、ひと息つきませんか。" });
}
```

## 予約、取り消し、バッジ、押したときの受け取り

この節の機能はビルドもテストもしていません。

```ts
/** 1 時間後の通知を予約し、押したら在庫の画面を開く。 */
import { Notifications } from "ruvo/notifications";

/** 予約のボタンから直接呼び出す。 */
function reserve() {
	return Notifications.show({
		id: "tea-time",
		title: "お茶の時間",
		link: "teashop://tea/leaf",
		badge: 1,
		at: Date.now() + 60 * 60 * 1000,
	});
}

/** 予約を取りやめ、アイコンの数を消す。 */
async function cancel() {
	await Notifications.cancel("tea-time");
	await Notifications.setBadge(0);
}

/** 押された通知を受け取る。戻り値を呼ぶと解除する。 */
const stop = Notifications.onPress(({ id, link }) => console.log(id, link));
```

| 操作 | 結果 |
|---|---|
| `show({ ..., id, link, badge, at })` | `id` は英数字と `.`、`_`、`-` の 64 文字まで。同じ `id` は置き換えます。`at` は 1 年先まで。過去ならすぐに出します。 |
| `cancel(id)`、`cancelAll()` | 予約中と表示済みの両方を消します。許可画面は出ません。 |
| `setBadge(count)` | 0 から 9999。0 で消します。 |
| `onPress(listener)` | 押されるたびに `{ id, link }` を渡します。アプリを起動した押下は、最初の登録で受け取ります。 |

`link` を付けた通知を押すと、[OS のリンク](router.md#os-のリンクからアプリを開く)と同じ経路で画面が開きます。`Router` の `linkPrefixes` で許可した接頭辞だけが開きます。

- **iOS と macOS**: 予約は最大 64 件です。バッジの変更は iOS 16、macOS 13 以降です。
- **Android**: 予約は最大 64 件で、省電力の扱いにより少し遅れます。再起動とアプリの更新の後は予約し直します。アイコンの数だけを変える標準の API がないので、`setBadge` は `unavailable` です。`badge` は通知の件数表示にだけ使います。
- **Web**: 予約できません(`at` が先の日時なら `unavailable`)。押下はページが開いている間だけ受け取ります。

| 操作 | 結果 |
|---|---|
| `Permissions.isAvailable("notifications")`、`Notifications.isAvailable()` | 実行環境に通知の窓口があるかを返します。利用者の同意は別に調べます。 |
| `Permissions.query("notifications")` | 確認画面を開かずに、未選択の `prompt`、許可済みの `granted`、拒否済みの `denied` のいずれかを返します。 |
| `Permissions.request("notifications")` | 未選択のときにだけ確認画面を要求します。拒否も正常な回答です。再確認する場合は設定を変更した後で `query` を使います。 |
| `Notifications.show({ title, body })` | 現在の許可を再確認し、すぐに一件投稿します。まだ尋ねていなければ確認画面を開きます。成功は OS またはブラウザが受け付けたことを表します。表示や既読の保証はありません。 |

- 許可の要求と `Notifications.show` は、押下か長押しのハンドラーから、処理を待つ前に呼び出します。両方を合わせて一回の操作に一件です。タイマーや画面の起動時に実行すると `denied` になります。
- 題名は一行で UTF-8 の 256 バイト以内、空白だけの題名は無効です。省略できる本文は 1024 バイト以内で、LF で改行できます。制御文字や孤立したサロゲートは使えません。
- 非同期の各操作は `DeviceTask` を返します。`cancel()` は処理待ちを中止します。表示中の OS の確認や受け付け済みの通知は取り消しません。画面の破棄に合わせて中止する例は [サンプル](../../examples/notifications/src/App.tsx) にあります。
- エラーは `ruvo/device` の `DeviceError` です。`unavailable` は非対応、`denied` は操作や許可の不足、`busy` は処理中、`cancelled` は中止、`invalid` と `too_large` は入力の不備、`io` は端末側の失敗です。拒否時は設定の見直しを案内し、自動で再申請しません。

## 環境による違い

- **iOS と macOS** では [Apple の通知設定](https://developer.apple.com/documentation/usernotifications/asking-permission-to-use-notifications) を使います。既定の許可の対象は表示とバッジです。バンドル識別子を持たない Mac の開発用コマンドでは非対応です。`ruvo build macos` が作るアプリで確認してください。暫定的な許可や集中モードでは表示方法が変わります。設定の読み取りで返答がないときは 2 秒後に一度だけ再照会し、8 秒で `io` になります。許可画面で利用者の回答を待つ時間に制限はありません。
- **Android** では [Android 13 以降の実行時権限](https://developer.android.com/develop/ui/compose/notifications/notification-permission) とアプリ、チャンネルの設定を確認します。通知を使う同梱版だけが `POST_NOTIFICATIONS` を宣言します。ユーザーが回答したことをアプリ専用の設定に記録し、許可そのものは毎回 OS に確認します。
- **Web** では [ブラウザの通知 API](https://developer.mozilla.org/en-US/docs/Web/API/Notification/requestPermission_static) を使います。HTTPS またはローカルの安全な環境が必要です。ブラウザが設定を管理し、通知の作成を拒否する場合もあります。サービスワーカーが必要なブラウザでの投稿は未対応です。
- **ヘッドレス** では非対応です。`ruvo/testing` はどの環境でも使えます。代役だけを使う同梱版には OS の通知権限を加えません。

一件の識別子は `ruvo.local` に固定しています。通知の表示方法や同じ識別子の扱いは OS によって異なります。識別子を省いた場合の名前です。サーバーからのプッシュ配信には対応していません。開発ホストはほかのプロジェクトと許可状態を共有し得ます。別々に試すにはアプリごとに識別子を指定してビルドしてください。

[設計判断](../decisions/notifications.md) ・ [仮想端末での検査](../mobile-testing.md) ・ [SDK の実装](../../packages/ruvo/src/device/notifications.ts)

## Windows と Linux

`Notifications.show` と、日時、バッジ、リンクを指定しない投稿に対応します。許可の確認画面はなく、状態は常に許可です。予約、取り消し、バッジ、押したときの受け取りは `Unavailable` です。

## 許可済みの予約をまとめて更新する

iOS、macOS と Android で利用できます。アプリ側で利用者の通知設定を確認し、有効な間だけ予約してください。
音を使う場合、利用者が設定を有効にした操作で `Permissions.request("notifications", { sound: true })` を呼びます。
実際に音が鳴るかは OS と利用者の設定に従います。

```ts
import { Notifications } from "ruvo/notifications";

/** 設定済みの講義のうち、時刻と音が変わった分だけを更新する。 */
async function refresh(at: number) {
    const pending = await Notifications.getScheduled();
    const before = pending.find((item) => item.id === "lecture.1");
    const changed = before?.at !== at || !before.sound;

    await Notifications.updateScheduled({
        cancel: pending.filter((item) => item.id === "lecture.old").map((item) => item.id),
        schedule: changed ? [{ id: "lecture.1", title: "講義", at, sound: true }] : [],
    });
}
```

- 一覧はアプリが識別子を付けた予約の `{ id, at, sound }` です。`at` は UNIX 時刻のミリ秒です。
- `schedule` には `id` と未来の `at` を指定します。日時は 1 年先までです。同じ ID なら置き換えます。
  `sound` は既定で `false` です。タイトルなどの変更時も同じ ID で予約し直します。
- `cancel` は予約だけを消し、表示済みの通知は残します。両方の配列は省略でき、各 64 件までです。
  一度の呼び出しで ID が重複すると、変更前にエラーを返します。
- 予約を含む変更は許可済みの前面のアプリで行います。許可画面は出さず、未許可なら `denied` になります。
  取り消しから順に処理します。途中の失敗や中止で OS が受理済みの変更は残るため、一覧を再取得してください。
