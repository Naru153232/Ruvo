/** 許可の確認と投稿を別々の押下に分ける、ローカル通知のサンプル。 */
import { Button, Text, View, state, useEffect } from "velix";
import { DeviceError } from "velix/device";
import type { DeviceTask } from "velix/device";
import { Notifications, Permissions } from "velix/notifications";
import type { PermissionState } from "velix/notifications";
import "./App.css";

const message = { title: "お茶の時間", body: "温かい一杯で、ひと息つきませんか。" };
const labels = {
	prompt: "未設定", denied: "オフ", granted: "オン", unavailable: "非対応", loading: "確認中", unknown: "未確認",
};
type Status = PermissionState | "unavailable" | "loading" | "unknown";

/** 茶碗と湯気を共通の描画命令で描く。読み上げでは装飾を省く。 */
function Tea() {
	return (
		<View className="art" aria-hidden={true}>
			<View className="sun" />
			<View className="tray" />
			<View className="foot" />
			<View className="bowl">
				<View className="pattern">
					{[0, 1, 2, 3, 4, 5, 6].map((i) => <View key={i} className="stripe" />)}
				</View>
			</View>
			<View className="rim" />
			<View className="tea" />
			<View className="steam one" />
			<View className="steam two" />
			<View className="steam three" />
			<View className="sweet" />
			<View className="cut" />
		</View>
	);
}

/** 初回は状態を読み取るだけ。許可されてから利用者が選んだ一件だけを投稿する。 */
export default function App() {
	const supported = Permissions.isAvailable("notifications") && Notifications.isAvailable();
	const status = state<Status>(supported ? "loading" : "unavailable");
	const note = state("");
	const pending = state<DeviceTask<PermissionState | void> | null>(null);

	/** 画面を閉じたら、完了待ちの操作と画面への反映を中止する。 */
	function stop() {
		const job = pending.value;

		pending.value = null;
		job?.cancel();
	}

	/** 画面が残っている間だけ、番号の一致する返答を反映する。 */
	async function run(action: "query" | "request" | "show") {
		if (pending.value || !supported) {
			return;
		}

		const retry = action === "query" && status.value === "unknown";
		const job = action === "show" ? Notifications.show(message)
			: action === "request" ? Permissions.request("notifications")
				: Permissions.query("notifications");

		pending.value = job;
		note.value = "";

		try {
			const result = await job;

			if (pending.value !== job) {
				return;
			}

			if (result === undefined) {
				note.value = "通知を送信しました";
			} else {
				status.value = result;
			}
		} catch (error) {
			if (pending.value !== job) {
				return;
			}

			if (error instanceof DeviceError && error.code === "denied") {
				status.value = "denied";
			} else if (error instanceof DeviceError && error.code === "unavailable") {
				status.value = "unavailable";
			} else {
				status.value = "unknown";
				note.value = retry ? "通知の設定を取得できません。少し待って再確認してください"
					: "処理できませんでした。再確認してください";
			}
		} finally {
			if (pending.value === job) {
				pending.value = null;
			}
		}
	}

	useEffect(() => {
		void run("query");
		return stop;
	}, []);

	const value = status.value;
	const busy = !!pending.value;
	const blocked = value === "unavailable";
	const granted = value === "granted";
	const hint = busy ? "処理しています…"
		: blocked ? "この環境では通知を利用できません"
			: value === "denied" ? "通知を許可するには端末の設定を開いてください"
				: granted ? "この端末に今すぐ一件だけ送ります"
					: "許可しただけでは通知は届きません";

	return (
		<View className="page">
			<View className="content">
				<View className="preview">
					<Tea />
					<Text className="title">{message.title}</Text>
					<Text className="body">{message.body}</Text>
				</View>
				<View className="controls">
					<View className="row">
						<Text className="label">この端末の通知</Text>
						<Text className={granted ? "allowed" : "status"}>{labels[value]}</Text>
					</View>
					<Text className="hint">{note.value || hint}</Text>
					{!blocked && (granted || value === "prompt") && (
						<Button className="primary" disabled={busy}
							onPress={() => { void run(granted ? "show" : "request"); }}>
							{granted ? "通知を送る" : "通知の許可を求める"}
						</Button>
					)}
					{!blocked && (
						<Button className="refresh" disabled={busy}
							onPress={() => { void run("query"); }}>設定を再確認</Button>
					)}
				</View>
			</View>
		</View>
	);
}
