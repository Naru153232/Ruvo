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

## 導入

アプリからは `ruvo` の名前で読み込むので、別名を付けて入れます（`ruvo init` で作ったアプリは設定済みです）。

```sh
npm install ruvo@npm:@ruvodev/core
```

このパッケージに入るのは SDK だけです。`ruvo` コマンドは `npm install -g @ruvodev/cli` で入ります。
