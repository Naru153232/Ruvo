// hello: 動作確認用の小さな画面。default export を SDK が表示する。
import { Button, Text, View, state, useViewport } from "velix";
import "./app.css";

const count = state(0);

// 挨拶と画面の大きさ、押すと増えるボタンを表示する。
export default function App() {
	const { width, height, safeArea } = useViewport();

	return (
		<View
			className="screen"
			style={{ paddingTop: safeArea.top, paddingBottom: safeArea.bottom }}
		>
			<Text className="title">Hello, Velix</Text>
			<Text className="size">
				{width} × {height}
			</Text>
			<Button className="counter" onPress={() => count.value++}>
				Count: {count.value}
			</Button>
		</View>
	);
}
