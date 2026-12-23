/**
 * Velixの基本機能を確認するカウンターアプリ。
 *
 * 主な機能
 * - カウンターの表示
 * - 数値の増減
 * - 数値のリセット
 */

import { View, Text, Button, state } from "velix";

import "./App.css";

/**
 * カウンター画面を構築する。
 */
export default function App(): import("velix/jsx-runtime").JSX.Element {
	const count = state(0);

	/**
	 * カウントを1増加させる。
	 */
	function increment(): void {
		count.value++;
	}

	/**
	 * カウントを1減少させる。
	 */
	function decrement(): void {
		count.value--;
	}

	/**
	 * カウントを初期値に戻す。
	 */
	function reset(): void {
		count.value = 0;
	}

	return (
		<View className="container">
			<Text className="title">
				Velix
			</Text>

			<Text className="subtitle">
				My first Velix app
			</Text>

			<Text className="counter">
				{count.value}
			</Text>

			<View className="actions">
				<Button
					className="button"
					onPress={decrement}
				>
					−
				</Button>

				<Button
					className="button"
					onPress={increment}
				>
					＋
				</Button>
			</View>

			<Button
				className="reset-button"
				onPress={reset}
			>
				リセット
			</Button>
		</View>
	);
}
