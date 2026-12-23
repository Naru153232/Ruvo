// 仕様書14章の書き方が型検査を通ることを確かめる。実行はしない。

import { Text, View } from "velix";

/** 仕様書の例。 */
export function Example(): unknown {
	return (
		<View center gap={16} padding={24}>
			<Text size={32} weight="bold">
				Hello Velix
			</Text>
		</View>
	);
}
