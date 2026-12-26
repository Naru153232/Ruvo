/** 安全な保存の検査専用の画面。架空の値を使い、値そのものは画面にも記録にも出さない。 */
import { Button, Text, View, state } from "ruvo";
import { DeviceError, SecureStorage } from "ruvo/device";

const KEY = "verify";
const VALUE = "架空の値";

/** 保存、読み出し、削除を一つずつ行い、結果の種類だけを表示する。 */
export default function App() {
	const result = state("待機中");

	/** 操作の間は結果を消し、失敗は固定の種類を表示する。 */
	async function run(operation: () => Promise<string>) {
		result.value = "処理中";

		try {
			result.value = await operation();
		} catch (error) {
			result.value = "失敗: " + (error instanceof DeviceError ? error.code : "unknown");
		}
	}

	return (
		<View>
			<Text>{SecureStorage.isAvailable() ? "使えます" : "使えません"}</Text>
			<Text>{result.value}</Text>
			<Button onPress={() => void run(async () => {
				await SecureStorage.set(KEY, VALUE);
				return "保存しました";
			})}>保存する</Button>
			<Button onPress={() => void run(async () => {
				const found = await SecureStorage.get(KEY);

				return found === null ? "値はありません" : found === VALUE ? "値が一致しました" : "値が違います";
			})}>読み出す</Button>
			<Button onPress={() => void run(async () => {
				await SecureStorage.remove(KEY);
				return "削除しました";
			})}>削除する</Button>
		</View>
	);
}
