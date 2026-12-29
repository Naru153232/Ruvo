# ruvo

The TypeScript SDK and JSX runtime for Ruvo apps.
Build apps for iOS, Android, macOS, Windows, Linux and the web from a single TS / TSX / CSS source.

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

## Installation

Apps import the SDK as `ruvo`, so install it under that alias. Apps created with `ruvo init` already have this set up.

```sh
npm install ruvo@npm:@ruvodev/core
```

This package contains only the SDK. To get the `ruvo` command, run `npm install -g @ruvodev/cli`.

See [ruvodev.com](https://ruvodev.com) for guides.
