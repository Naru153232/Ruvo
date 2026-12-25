/**
 * Hello Ruvo を表示する最初の画面。
 */

import { View, Text } from "ruvo";

import "./App.css";

/**
 * 画面を構築する。
 */
export default function App(): import("ruvo/jsx-runtime").JSX.Element {
	return (
		<View className="container">
			<Text className="title">
				Hello Ruvo
			</Text>
		</View>
	);
}
