# ruvo

Ruvo のアプリで使う TypeScript の SDK と JSX ランタイムです。
TS / TSX / CSS の 1 つのソースから、iOS、Android、macOS、Windows、Linux、Web のアプリを作ります。

```tsx
import { View, Text } from "ruvo";

export default function App() {
	return (
		<View>
			<Text>Hello Ruvo</Text>
		</View>
	);
}
```

このパッケージに入るのは SDK と `ruvo` コマンドの起動役です。
アプリのビルドと実行には、Rust で作った CLI 本体を別に導入する必要があります。
