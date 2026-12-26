/** 共通の API キーを持たずに、ログインした利用者としてサービスを使う例。 */
import { Button, Input, Text, View, state, useEffect } from "ruvo";
import { demoCode, network, secrets } from "./demo.ts";
import { createSession, type Restored, type Summary } from "./session.ts";
import "./App.css";

// 接続先は公開してよい値。配布したアプリから誰でも読める。
const session = createSession(network, secrets, "https://api.example.com");

const restored: Record<Restored, string> = {
	ready: "前回のログインを使っています",
	none: "ログインしてください",
	locked: "端末のロックを解除して、開き直してください",
	failed: "保存した情報を読めません。もう一度ログインしてください",
};

const failures: Record<Exclude<Summary["kind"], "done">, string> = {
	expired: "期限が切れました。もう一度ログインしてください",
	forbidden: "この操作は許可されていません",
	limited: "利用上限に達しました。時間をおいてください",
	failed: "サービスに接続できませんでした",
};

/** 確認コードは送信したら入力欄から消し、トークンは画面の状態に入れない。 */
export default function App() {
	const active = state(false);
	const busy = state(false);
	const code = state("");
	const notice = state("読み込み中…");

	/** 操作を一つずつ行い、終わるまでボタンを止める。 */
	async function run(work: () => Promise<string>) {
		if (busy.value) {
			return;
		}

		busy.value = true;
		notice.value = await work();
		busy.value = false;
	}

	useEffect(() => {
		void run(async () => {
			const found = await session.restore();

			active.value = found === "ready";
			return restored[found];
		});
	}, []);

	/** 保存できない環境では、終了するとログアウトになることを伝える。 */
	async function signIn() {
		const entered = code.value;

		code.value = "";

		const { ok, kept } = await session.signIn("nagisa", entered);

		active.value = ok;

		if (!ok) {
			return "ログインできませんでした";
		}

		return kept ? "ログインしました" : "ログインしました。終了するとログアウトします";
	}

	/** 期限切れのときだけログイン画面に戻す。 */
	async function summarize() {
		const result = await session.summarize("波の音を聞きながら本を読んだ。");

		if (result.kind === "done") {
			return result.text;
		}

		active.value = result.kind !== "expired";
		return failures[result.kind];
	}

	/** 画面は必ずログアウトにし、消せなかったときはやり直しを案内する。 */
	async function signOut() {
		const { removed, revoked } = await session.signOut();

		active.value = false;

		if (!removed) {
			return "端末の情報を消せませんでした。もう一度ログアウトしてください";
		}

		return revoked ? "ログアウトしました" : "ログアウトしました。サーバーには接続できませんでした";
	}

	return (
		<View className="screen">
			<View className="form">
				<Text className="title">要約サービス</Text>
				<Text className="notice">{notice.value}</Text>
				{!active.value && (
					<Input
						aria-label="確認コード"
						className="field"
						type="password"
						placeholder={"確認コード（例では " + demoCode + "）"}
						value={code.value}
						onChange={(event) => { code.value = event.value; }}
					/>
				)}
				{!active.value && (
					<Button className="main" disabled={busy.value} onPress={() => { void run(signIn); }}>
						ログイン
					</Button>
				)}
				{active.value && (
					<Button className="main" disabled={busy.value} onPress={() => { void run(summarize); }}>
						要約する
					</Button>
				)}
				<Button className="sub" disabled={busy.value} onPress={() => { void run(signOut); }}>
					ログアウト
				</Button>
			</View>
		</View>
	);
}
