/** おおよその緯度と経度を一度だけ表示し、利用者の操作で消去する。 */
import { Button, Text, View, state, useEffect } from "velix";
import { DeviceError, Location } from "velix/device";
import type { DeviceTask, Position } from "velix/device";
import "./App.css";

/** 経度と緯度を経緯線上に置く。取得前は測定点を描かない。 */
function Chart({ point }: { point: Position | null; }) {
	const x = point ? (point.longitude + 180) / 3.6 : 50;
	const y = point ? (90 - point.latitude) / 1.8 : 50;

	return (
		<View className="chart" aria-hidden={true}>
			<View className="grid">
				{Array.from({ length: 13 }, (_, i) => (
					<View className="line meridian" key={i} style={{ left: i / 12 * 100 + "%" }} />
				))}
				{Array.from({ length: 7 }, (_, i) => (
					<View className="line parallel" key={i} style={{ top: i / 6 * 100 + "%" }} />
				))}
				<View className="axis meridian" />
				<View className="axis parallel" />
				{point && <View className="meridian sight" style={{ left: x + "%" }} />}
				{point && <View className="parallel sight" style={{ top: y + "%" }} />}
				{point && (
					<View className="pin" style={{ left: x + "%", top: y + "%" }}>
						<View className="dot" />
					</View>
				)}
			</View>
			<Text className="north">N</Text>
			<Text className="south">S</Text>
			<Text className="west">W</Text>
			<Text className="east">E</Text>
		</View>
	);
}

/** 符号から方角を決め、丸めた度数を二桁の小数で表示する。 */
function Reading({ point }: { point: Position | null; }) {
	return (
		<View className="reading">
			<View className="field">
				<Text className="label">{!point ? "緯度" : point.latitude < 0 ? "南緯" : "北緯"}</Text>
				<Text className="number">{point ? Math.abs(point.latitude).toFixed(2) + "°" : "—"}</Text>
			</View>
			<View className="rule" />
			<View className="field">
				<Text className="label">{!point ? "経度" : point.longitude < 0 ? "西経" : "東経"}</Text>
				<Text className="number">{point ? Math.abs(point.longitude).toFixed(2) + "°" : "—"}</Text>
			</View>
		</View>
	);
}

/** ブラウザや OS から受け取った生のエラーは表示しない。 */
function reason(error: unknown): string {
	if (error instanceof DeviceError) {
		switch (error.code) {
			case "denied": return "位置情報の利用が許可されていません";
			case "cancelled": return "取得を中止しました";
			case "timeout": return "時間内に取得できませんでした";
			case "unavailable": return "現在地を取得できません";
			case "busy": return "前の操作を終えてください";
		}
	}

	return "もう一度お試しください";
}

/** 完了前の消去と画面の差し替えは、古い結果が届いても表示しない。 */
export default function App() {
	const point = state<Position | null>(null);
	const pending = state<DeviceTask<Position> | null>(null);
	const message = state("");
	const supported = Location.isAvailable();

	/** 先に古い測定点を消し、一件だけ受け付ける。 */
	async function locate() {
		if (!supported || pending.value) {
			return;
		}

		const next = Location.current();

		pending.value = next;
		point.value = null;
		message.value = "";

		try {
			const value = await next;

			if (pending.value === next) {
				point.value = value;
			}
		} catch (error) {
			if (pending.value === next) {
				message.value = reason(error);
			}
		} finally {
			if (pending.value === next) {
				pending.value = null;
			}
		}
	}

	/** 待機と座標を解放する。アプリ内の記録や外部への送信は行わない。 */
	function clear() {
		const task = pending.value;

		pending.value = null;
		task?.cancel();
		point.value = null;
		message.value = "";
	}
	useEffect(() => clear, []);

	const value = point.value;
	const task = pending.value;
	const hint = !supported ? "この環境では利用できません"
		: task ? "位置を確認しています…"
			: value ? `精度の目安　約 ${value.accuracy} m` : "必要に応じて許可画面が開きます";

	return (
		<View className="page">
			<View className="content">
				<View className="instrument">
					<Chart point={value} />
					<Reading point={value} />
				</View>
				<View className="controls">
					<Text className="title">いまの座標</Text>
					<Text className="body">おおよその現在地を一度だけ表示します。</Text>
					<Text className="body">このアプリは位置を保存・送信しません。</Text>
					<Text className={message.value ? "notice" : "hint"}>{message.value || hint}</Text>
					{supported && (
						<Button className="primary" onPress={() => {
							if (task) {
								task.cancel();
							} else {
								void locate();
							}
						}}>
							{task ? "中止する" : value ? "もう一度確認" : "現在地を確認"}
						</Button>
					)}
					{value ? <Button className="clear" onPress={clear}>座標を消す</Button>
						: supported && <View className="space" aria-hidden={true} />}
				</View>
			</View>
		</View>
	);
}
