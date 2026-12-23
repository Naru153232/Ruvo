/** 同時に触れた点を押した順につなぎ、指を動かすと星座の形が変わる。 */
import { Button, Text, View, state, useViewport, type PointerEvent } from "velix";
import type { JSX } from "velix/jsx-runtime";
import "./App.css";

type Point = { id: number; x: number; y: number; };

const stars = [
	[8, 23], [12, 68], [23, 87], [41, 15], [72, 23], [76, 81], [91, 71], [85, 38],
	[13, 42], [32, 26], [34, 76], [60, 73], [64, 32], [88, 14], [53, 91], [47, 83],
];

/** 初めて開いたときの手本。画面中央に収まる範囲に五つの星を置く。 */
function guide(width: number, height: number): Point[] {
	const scale = Math.min(1.4, width / 370, height / 550);

	return [[-115, 20], [-56, -48], [0, 14], [70, -13], [108, 40]].map(([x, y], id) => ({
		id, x: width / 2 + x * scale, y: height / 2 + y * scale - 20,
	}));
}

/** 直前の点を起点に、二点間の距離と角度から線を引く。 */
function Line({ from, to }: { from: Point; to: Point; }): JSX.Element {
	const dx = to.x - from.x;
	const dy = to.y - from.y;

	return <View className="line" style={{
		left: from.x, top: from.y - 1, width: Math.hypot(dx, dy),
		transform: "rotate(" + Math.atan2(dy, dx) * 180 / Math.PI + "deg)",
	}} />;
}

/** 操作の対象にならない装飾をまとめる。指を離したら残りの点をつなぎ直す。 */
function Constellation({ points }: { points: Point[]; }): JSX.Element {
	return (
		<View className="sky" aria-hidden={true}>
			{points.slice(1).map((to, i) => <Line key={to.id} from={points[i]} to={to} />)}
			{points.map(({ id, x, y }) => (
				<View key={"star-" + id} className="star" style={{ left: x - 24, top: y - 24 }}>
					<View className="glow" />
					<View className="light" />
					<View className="ray" />
					<View className="ray vertical" />
				</View>
			))}
		</View>
	);
}

/** マウスやペンでも同じ入力経路を使う。画面に触れていない移動は無視する。 */
export default function App(): JSX.Element {
	const points = state<Point[]>([]);
	const peak = state(0);
	const { width, height } = useViewport();
	const count = points.value.length;

	/** 押した順序は移動しても維持し、同じ番号を二度は記録しない。 */
	function update({ type, pointerId: id, x, y }: PointerEvent): void {
		const current = points.value;
		const index = current.findIndex((point) => point.id === id);

		if (index < 0 && type !== "pointerdown") {
			return;
		}

		const next = current.slice();

		next[index < 0 ? current.length : index] = { id, x, y };
		points.value = next;
		peak.value = Math.max(peak.value, next.length);
	}

	/** 操作の終了と OS からの取り消しを同じように扱う。 */
	function release({ pointerId }: PointerEvent): void {
		points.value = points.value.filter((point) => point.id !== pointerId);
	}

	/** 記録はこの画面だけで使い、端末には保存しない。 */
	function reset(): void {
		peak.value = 0;
	}

	return (
		<View className="screen">
			<View className="pad" onPointerDown={update} onPointerMove={update}
				onPointerUp={release} onPointerCancel={release}>
				<View className="heading">
					<Text className="title">星を結ぶ</Text>
					<Text className="hint">画面に触れて星を動かしましょう。</Text>
				</View>
				<View className="sky" aria-hidden={true}>
					{stars.map(([x, y], i) => (
						<View key={i} className="distant" style={{ left: x + "%", top: y + "%" }} />
					))}
				</View>
				<Constellation points={count ? points.value : guide(width, height)} />
				{!count && <Text className="tip">2 本の指で星をつなげます</Text>}
			</View>
			<View className="stats">
				<Text className="now">{"接触中 " + count + " 点"}</Text>
				<Text className="peak">{"最大 " + peak.value + " 点"}</Text>
				<Button className="reset" onPress={reset} disabled={!peak.value || count > 0}>リセット</Button>
			</View>
		</View>
	);
}
