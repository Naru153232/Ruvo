/** 影と角丸のあるカードを並べた、長い一覧。スクロールの描画を調べる。 */
import { state, Text, View } from "velix";
import "./App.css";

const names = Array.from({ length: 60 }, (_, index) => "項目 " + (index + 1));

/** 上の見出しは固定し、押すと数だけが変わる。 */
export default function App(): import("velix/jsx-runtime").JSX.Element {
	const count = state(0);

	return (
		<View className="screen">
			<View className="header">
				<Text className="title">一覧</Text>
				<button className="count" onClick={() => count.value++}>{count.value}</button>
				<View className="spinner" />
			</View>
			<View className="list">
				{names.map((name) => (
					<View className="card" key={name}>
						<Text className="name">{name}</Text>
						<Text className="note">The quick brown fox jumps over the lazy dog</Text>
					</View>
				))}
			</View>
		</View>
	);
}
