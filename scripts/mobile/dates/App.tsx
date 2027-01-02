/** iOS の日時選択とスクロールの回帰を調べる画面。XCTest が名前で操作する。 */
import {
	Button, MenuButton, MultiDatePicker, ScrollView, Select, Text, View, WheelPicker,
	DateTimePicker, useRef, useState,
} from "ruvo";
import type { ElementHandle, JSXElement } from "ruvo";

/** 1回の計測の長さ (ミリ秒)。XCTest が3回払う時間より長くする。 */
const WATCH = 12000;
/** 遅れとみなす描画の間隔 (ミリ秒)。60Hz で2コマ以上の欠け。 */
const LATE = 50;

/** 調べる場面を切り替え、場面ごとの部品を出す。 */
export default function App(): JSXElement {
	const [scene, setScene] = useState("menu");
	const [moment, setMoment] = useState<string | undefined>(undefined);
	const [days, setDays] = useState<string[]>(["2026-04-15"]);
	const [choice, setChoice] = useState("b");
	const [wheel, setWheel] = useState("項目10");
	const [frames, setFrames] = useState("未計測");
	const scroller = useRef<ElementHandle | null>(null);
	const options = Array.from({ length: 30 }, (_, at) => `項目${at + 1}`);

	/** 画面の更新の間隔を調べる。終わるまで状態を変えず、計測が描画を増やさないようにする。 */
	function watch(): void {
		let first: number | undefined;
		let last = 0;
		let worst = 0;
		let late = 0;

		/** 1回の更新の間隔を控える。 */
		const step = (now: number): void => {
			if (first === undefined) {
				first = now;
			} else {
				const gap = now - last;

				worst = Math.max(worst, gap);

				if (gap > LATE) {
					late += 1;
				}
			}

			last = now;

			if (now - first < WATCH) {
				requestAnimationFrame(step);
			} else {
				setFrames(`計測結果 最大=${Math.round(worst)} 遅れ=${late}`);
			}
		};

		setFrames("計測中");
		requestAnimationFrame(step);
	}

	return (
		<View style={{ height: "100%", padding: "70px 16px 0", gap: 8 }}>
			<View style={{ flexDirection: "row", gap: 8 }}>
				<Button onPress={() => setScene("default")}>既定の日時</Button>
				<Button onPress={() => setScene("styled")}>装飾の日時</Button>
				<Button onPress={() => setScene("menu")}>暦とメニュー</Button>
				<Button onPress={() => setScene("wheel")}>輪と外側</Button>
			</View>
			{scene === "default" && (
				<DateTimePicker value={moment} onChange={setMoment} />
			)}
			{/* 見た目の指定だけで、OS の部品から長い一覧に変わる再現。 */}
			{scene === "styled" && (
				<DateTimePicker value={moment} onChange={setMoment}
					styles={{ trigger: { borderRadius: 16 }, band: { background: "#eee" } }} />
			)}
			{scene === "menu" && (
				<View style={{ gap: 8 }}>
					<View style={{ flexDirection: "row", gap: 8 }}>
						<MenuButton items={[{ label: "メニュー項目", onPress: () => {} }]}>
							操作メニュー
						</MenuButton>
						<Select aria-label="選択肢" value={choice} onChange={setChoice}
							options={[{ value: "a", label: "甲" }, { value: "b", label: "乙" }]} />
						<Button onPress={watch}>計測開始</Button>
					</View>
					<Text>{frames}</Text>
					<Text>暦の上端</Text>
					<MultiDatePicker value={days} onChange={setDays} />
				</View>
			)}
			{scene === "wheel" && (
				<View style={{ gap: 8 }}>
					<View style={{ flexDirection: "row", gap: 8 }}>
						<Button onPress={() => scroller.current?.scrollTo({ y: 160, animated: true })}>
							外側を送る
						</Button>
						<Button onPress={() => scroller.current?.scrollTo({ y: 0, animated: true })}>
							外側を戻す
						</Button>
					</View>
					<Text>{`輪の値 ${wheel}`}</Text>
					<ScrollView ref={scroller} style={{ height: 560 }}>
						<View style={{ height: 240 }}>
							<Text>外側の上端</Text>
						</View>
						<WheelPicker aria-label="項目" options={options} value={wheel} onChange={setWheel} />
						<View style={{ height: 900 }} />
					</ScrollView>
				</View>
			)}
		</View>
	);
}
