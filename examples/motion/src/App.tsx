/** 時間を指定した補間と、減衰ばねの進み方を同じ距離で比較する。 */
import { animate, Button, spring, state, Text, View } from "velix";
import "./App.css";

/** 行き過ぎた分も見えるように、終点を右端の少し手前に置く。 */
function Track({ label, value, color }: {
	label: string;
	value: number;
	color: string;
}): import("velix/jsx-runtime").JSX.Element {
	return (
		<View className="track">
			<View className="row">
				<Text className="metric">{label}</Text>
				<Text className="metric" style={{ color }}>{Math.round(value) + " %"}</Text>
			</View>
			<View className="rail">
				<View className="bar" style={{ width: value * 0.8 + "%", backgroundColor: color }} />
				<View className="finish" />
			</View>
		</View>
	);
}

/** ボタンを押すと二つの動作をそれぞれの始点から再生する。 */
export default function App(): import("velix/jsx-runtime").JSX.Element {
	const timed = state(0);
	const physical = state(0);

	/** 即時の補間で、実行中の動作も停止して始点に戻す。 */
	function reset(): void {
		animate(timed, 0, { duration: 0 });
		animate(physical, 0, { duration: 0 });
	}

	/** 同じフレームから同じ目標値へ向かう。 */
	function start(): void {
		reset();
		animate(timed, 100, { duration: 800, easing: "easeOut" });
		spring(physical, 100, { stiffness: 120, damping: 10 });
	}

	return (
		<View className="screen">
			<View className="panel">
				<Text className="heading">動きを比べる</Text>
				<Track label="時間指定" value={timed.value} color="#1d4ed8" />
				<Track label="ばね" value={physical.value} color="#b33c10" />
				<View className="row">
					<Button className="secondary" onPress={reset}>リセット</Button>
					<Button className="primary" onPress={start}>再生</Button>
				</View>
			</View>
		</View>
	);
}
