# npm のアイコン

npm のアイコン集を入れて import すると、iOS、Android、macOS、Windows、Linux、Web で同じ絵柄を表示します。SVG ファイルの配置や、OS ごとのアイコン名の対応付けは要りません。

```sh
npm install lucide-react
```

```tsx
import { View } from "ruvo";
import { Camera, Heart } from "lucide-react";

<View gap={8}>
	<Camera size={32} color="#2563eb" />
	<Heart size={32} strokeWidth={1.5} aria-label="お気に入り" />
</View>;
```

SVG を部品として配る、React、Preact、Solid 向けのパッケージが対象です。次のパッケージは、配布されているコードを読んで合わせました。

`lucide-react` `lucide-preact` `lucide-solid` `react-icons` `solid-icons` `@heroicons/react` `solid-heroicons` `@tabler/icons-react` `@tabler/icons-solidjs` `@phosphor-icons/react` `@radix-ui/react-icons` `react-feather` `react-bootstrap-icons` `@fortawesome/react-fontawesome`

- 色は部品の `color` か CSS の `color`、大きさは部品の `size` か `style` の `width` と `height` で指定します。`fill` と `stroke` は属性で渡します。CSS ファイルに書いても効きません。
- 大きさを持たないアイコン（Font Awesome、Heroicons など）には、`style={{ width: 24, height: 24 }}` を付けます。`width="100%"` の属性は無視するので、割合も `style` で指定します。
- 名前のないアイコンは飾りとして扱います。内容を伝えるときは `aria-label` を付けます。
- アプリに入るのは、名前を書いて import した絵柄だけです。`import * as Icons` はすべてを含めます。
- `<svg>` と `<path>` は TSX に直接書くこともできます。描ける機能は [SVG のファイル](svg.md) と同じです。
- ウィジェットの中では表示しません。
- React と Solid の本体は入りません。DOM を操作する UI 部品やクラスで書いた部品は動きません。

## 以前に作ったプロジェクト

`ruvo init` で作ったプロジェクトは、そのままで使えます。`types/ruvo` がある以前のプロジェクトは、先に次のコマンドで型を更新します。

```sh
ruvo update
```

続けて、`tsconfig.json` の `compilerOptions` に次を足します。

```json
{
	"skipLibCheck": true,
	"paths": {
		"ruvo": ["./types/ruvo/index.ts"],
		"ruvo/*": ["./types/ruvo/*.ts"],
		"react": ["./types/ruvo/react.ts"],
		"react/jsx-runtime": ["./types/ruvo/jsx-runtime.ts"],
		"preact": ["./types/ruvo/react.ts"],
		"solid-js": ["./types/ruvo/solid.ts"],
		"solid-js/web": ["./types/ruvo/solid.ts"]
	}
}
```

ビルド、テスト、画面の確認は行っていません。

関連: [Icon](icon.md) ・ [SVG の表示の判断](../decisions/svg.md)
