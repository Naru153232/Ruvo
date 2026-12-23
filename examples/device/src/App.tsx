/** 色選びには短い触覚を添え、明示的に頼まれたときだけ色コードをコピーする。 */
import { Button, Text, View, state, useEffect } from "velix";
import { Clipboard, DeviceError, Haptics } from "velix/device";
import type { DeviceTask } from "velix/device";
import "./App.css";

const colors = [
	{ name: "藍色", reading: "あいいろ", code: "#214E69" },
	{ name: "茜色", reading: "あかねいろ", code: "#AC3546" },
	{ name: "常磐色", reading: "ときわいろ", code: "#24634F" },
	{ name: "藤紫", reading: "ふじむらさき", code: "#695282" },
];

/** 同心円を重ね、色と一緒に変わる波の模様を描く。 */
function Waves() {
	return (
		<View className="waves" aria-hidden={true}>
			{[22, 48, 74, 100, 126, 152, 178, 204, 230, 256, 282].map((size) => (
				<View className="wave" key={size} style={{
					width: size, height: size, left: 141 - size / 2, top: 141 - size / 2,
				}} />
			))}
		</View>
	);
}

/** 表示中の色を数値で示す。閉じた画面に非同期の結果を書き込まない。 */
function Values({ code }: { code: string; }) {
	const result = state<ReturnType<typeof import("./values").values> | null>(null);
	const error = state(false);

	useEffect(() => {
		let current = true;

		error.value = false;
		result.value = null;
		import("./values").then(({ values }) => {
			if (current) {
				result.value = values(code);
			}
		}).catch(() => {
			if (current) {
				error.value = true;
			}
		});
		return () => { current = false; };
	}, [code]);

	if (error.value) {
		return <Text>変換できませんでした</Text>;
	}

	if (!result.value) {
		return <Text>計算中…</Text>;
	}

	return (
		<View className="values">
			<Text className="kana">RGB</Text>
			<Text className="channels">{result.value.rgb}</Text>
			<Text className="kana">HSL</Text>
			<Text className="channels">{result.value.hsl}</Text>
		</View>
	);
}

/** 手元の配色を眺め、選んだ文字列をコピーする。 */
export default function App() {
	const index = state(0);
	const numeric = state(false);
	const status = state("");
	const pending = state<DeviceTask<void> | null>(null);
	const canCopy = Clipboard.isAvailable();
	const current = colors[index.value];

	useEffect(() => () => {
		const job = pending.value;

		pending.value = null;
		job?.cancel();
	}, []);

	/** 触覚が無効でも色選びは完了する。 */
	function select(next: number) {
		if (pending.value || next === index.value) {
			return;
		}

		index.value = next;
		status.value = "";

		if (Haptics.isAvailable()) {
			void Haptics.impact("light").catch(() => { });
		}
	}

	/** コピー結果を確認し、許可が得られなかったときはコードを残す。 */
	async function copy() {
		if (!canCopy || pending.value) {
			return;
		}

		const job = Clipboard.writeText(current.code);

		pending.value = job;
		status.value = "コピー中…";

		try {
			await job;

			if (pending.value === job) {
				status.value = current.code + " をコピーしました";
			}
		} catch (error) {
			if (pending.value !== job) {
				return;
			}

			status.value = error instanceof DeviceError && error.code === "denied"
				? "コピーが許可されていません" : "コピーできませんでした";
		} finally {
			if (pending.value === job) {
				pending.value = null;
			}
		}
	}

	return (
		<View className="page">
			<View className="content">
				<View className="heading">
					<Text className="title">和の色見本</Text>
					<Text className="counter">{"0" + (index.value + 1) + "  /  04"}</Text>
				</View>
				<View className="sample" style={{ backgroundColor: current.code }}>
					<Waves />
					{numeric.value ? <Values key={current.code} code={current.code} /> : (
						<View className="caption">
							<Text className="name">{current.name}</Text>
							<Text className="kana">{current.reading}</Text>
						</View>
					)}
					<View className="code-row">
						<Text className="code">{current.code}</Text>
						<Button className="toggle" onPress={() => { numeric.value = !numeric.value; }}>
							{numeric.value ? "色名に戻す" : "数値を見る"}
						</Button>
					</View>
				</View>
				<View className="palette">
					{colors.map(({ name, code }, n) => {
						const active = index.value === n;

						return (
							<Button key={code} className={active ? "choice selected" : "choice"}
								aria-label={active ? name + "、選択中" : name}
								disabled={!!pending.value || active} onPress={() => select(n)}>
								<View className="swatch" style={{ backgroundColor: code }} aria-hidden={true} />
								<Text className="label">{name}</Text>
								<View className="mark" aria-hidden={true} />
							</Button>
						);
					})}
				</View>
				<View className="actions">
					<Button className="copy" disabled={!canCopy || !!pending.value}
						onPress={() => { void copy(); }}>色コードをコピー</Button>
					<Text className="status">{canCopy ? status.value : "この環境ではコピーを利用できません"}</Text>
				</View>
			</View>
		</View>
	);
}
