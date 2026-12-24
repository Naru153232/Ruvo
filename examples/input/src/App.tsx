/** 入力イベント、状態の更新、支援技術での操作を確認するサンプル。 */
import { Button, Input, Text, View, state, type InputEvent } from "velix";
import "./App.css";

/** 名前を入力すると挨拶が変わる。入力内容は端末に保存しない。 */
export default function App() {
	const name = state("");

	/** 変換中の文字列を含め、入力欄の新しい値を受け取る。 */
	function edit(event: InputEvent) {
		name.value = event.value;
	}

	/** 表示名を初期状態に戻す。 */
	function clearName() {
		name.value = "";
	}

	return (
		<View className="screen">
			<View className="form">
				<Text className="greeting">{name.value ? "こんにちは、" + name.value : "こんにちは"}</Text>
				<Text className="label" aria-hidden={true}>表示名</Text>
				<Input
					aria-label="表示名"
					className="field"
					placeholder="名前を入力"
					value={name.value}
					onChange={edit}
				/>
				<Button className="clear" disabled={!name.value} onPress={clearName}>入力を消す</Button>
			</View>
		</View>
	);
}
