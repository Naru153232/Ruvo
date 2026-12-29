# 画面遷移

React Navigation の native-stack と同じ書き方は [native-stack](../use/native-stack.md) を参照してください。

`ruvo/router` の `Router` をアプリに一つ置き、`Screen` で画面を登録します。`ruvo init` で作成したプロジェクトの `src/App.tsx` に次の例を入れると、書名を押して詳細を開けます。既存プロジェクトでは新しい CLI を導入してから、次のコマンドで SDK を更新してください。

```sh
ruvo update
```

```tsx
/** 本棚と詳細を行き来する最小の例。 */
import { Button, Text, View, type JSXElement } from "ruvo";
import { Router, Screen, router } from "ruvo/router";
import type { Route } from "ruvo/router";

/** 書名をパスの一つの区間として渡す。 */
function Home(): JSXElement {
	/** 履歴に詳細を追加する。 */
	function open(): void {
		router.push("/books/:title", { title: "光の地図" });
	}

	return <Button onPress={open}>本を開く</Button>;
}

/** 復号済みの書名を表示する。直接開いた場合にも本棚に戻れる。 */
function Book({ params }: Route<"/books/:title">): JSXElement {
	/** 直前の画面がない場合は表示中の画面を本棚で置き換える。 */
	function close(): void {
		if (!router.back()) router.replace("/");
	}

	return (
		<View>
			<Text>{params.title}</Text>
			<Button onPress={close}>本棚へ</Button>
		</View>
	);
}

/** 画面の構成。 */
export default function App(): JSXElement {
	return (
		<Router>
			<Screen path="/" component={Home} />
			<Screen path="/books/:title" component={Book} />
		</Router>
	);
}
```

## 移動の選び方

| 操作 | 結果 |
|---|---|
| `router.push("/settings")` | 現在のタブに画面を追加。同じパスを二度開いても別の画面になる |
| `router.replace("/")` | 一番上の画面を取り除き、指定した画面を同じ位置に置く |
| `router.back()` | 一つ前の画面に戻る。タブの先頭なら `false` |
| `router.select("/notes")` | 指定した開始パスのタブへ移動。初回だけ新しいタブを作る |
| `router.present("/edit/:id", { id: "sea" })` | 全画面のモーダルを開く |
| `router.dismiss()` | 直近のモーダルと、その中で開いた画面をまとめて閉じる。モーダルがなければ `false` |
| `router.open(url)` | 登録した画面に一致するリンクだけを開く。不正な入力や未登録のリンクは `false` |
| `router.current`、`router.canGoBack` | 表示が確定した画面のパスと、一つ前の画面があるかどうか |
| `router.snapshot()`、`router.restore(data)` | 履歴の複製と復元。復元できなければ `false` を返して現在の表示を保つ |

[読書ノート](../../examples/navigation/src/App.tsx) はタブの切り替え、[メモの保存と削除](files.md)、編集のキャンセル、入力値の保持、[CSS の画面遷移](../../examples/navigation/src/App.css) を組み合わせた例です。

## 画面の宣言と引数

- 初期画面は `/` です。別の画面を開く場合は `initialPath="/books/sea"` のように具体的なパスを渡します。`Router` の子には `Screen`、その配列やフラグメントを置けます。
- `Route<"/books/:id">` は文字列の `params.id`、実際のパス `path`、宣言したパス `pattern`、クエリの辞書 `query`、表示中かを表す `active`、下に戻れる画面があるかを表す `canGoBack` を受け取ります。`RouteParams<"/books/:id">` で引数の型だけを得られます。
- パスの引数名は英字または `_` で始まる英数字と `_` です。型検査はリテラルの引数名と値を検査します。画面が登録されているかは実行時に確認します。未登録のパスを `push` などに渡すとエラーが発生します。
- `/books/new` と `/books/:id` は固定の `new` を優先します。`/books/:id` と `/books/:title` のように同じ位置で区別できない宣言はエラーです。
- 引数の文字列は区間単位で符号化されます。外から受け取ったリンクはクエリを分けてから復号し、同名のクエリは最後の値を採用します。空の区間、`.`、`..`、制御文字、不正なパーセント符号化や 4096 文字を超えるパスは受け付けません。

## Web の履歴と外部リンク

Web では `#/books/sea` のように URL の `#` 以降を使います。静的なファイルサーバーで直接開けます。タブ選択と置換は現在位置のみを更新します。ブラウザで戻る・進む操作をしたときと再読み込みしたときは、パスと履歴の両方が有効な場合に復元します。ブラウザの履歴を使うときは `back()` の受け付け後、ブラウザの通知で画面が変わります。戻り終わる前の `push` などの移動は、順番待ちになり、通知の後で行います。

`history={false}` でアプリ内だけの履歴にでき、ネイティブでの自動保存も止まります。履歴への書き込みをブラウザが拒否した場合もアプリ内の操作を続けられます。

外部リンクを渡すときは `<Router linkPrefixes={["ruvo://library"]}>` のように許可する接頭辞を宣言します。`router.open("ruvo://library/books/sea")` は `/books/sea` に移動します。接頭辞付きのリンクは、末尾の `/` と `#...` を読み飛ばします。パスがなくクエリだけなら `/` の画面です。リンクや履歴に秘密や個人情報を含めないでください。

### OS のリンクからアプリを開く

`ruvo.config.ts` の `links` と `Router` の `linkPrefixes` に同じ接頭辞を書きます。アプリ専用の `appId` も必要です。

```ts
/** 本棚のリンクで開けるアプリの設定。 */
import { defineConfig } from "ruvo/config";

export default defineConfig({
	appId: "com.example.library",
	links: ["mylibrary://books"],
});
```

`<Router linkPrefixes={["mylibrary://books"]}>` とすると、`mylibrary://books/sea` で `/sea` の画面が開きます。停止中なら起動してから、起動中なら今の画面の上に追加します。同じ画面を表示中なら追加しません。前のリンクで開いた画面が手前にあれば、重ねずに置き換えます。許可していない接頭辞や、登録していない画面のリンクは無視します。

- 対象は `ruvo build` で作る iOS、macOS、Android のアプリです。開発用のアプリは複数のプロジェクトで共有するため、リンクを登録しません。Web は上の `#` のリンクを使います。
- 接頭辞は小文字のスキームとホストで始め、必要ならパスを続けます。16 件まで指定できます。`https` はサイトの所有の確認と本番の署名が必要なため未対応です。`file` や `javascript` などの共通のスキームも使えません。
- 同じスキームをほかのアプリも登録できます。リンクは誰でも送れるので、開いただけで削除や送信をする画面を作らないでください。
- `onAppEvent("link", ({ url }) => { ... })` で、届いたリンクの文字列をそのまま受け取れます。
- iOS 27.2 のシミュレーターで、停止中のアプリがリンクで開き、`onAppEvent` に URL が届くことを確認しました。ほかの OS と、画面の追加や置き換えの端末での動作は未検証です。

## 状態、戻る操作、動き

非表示の画面は `display: none` で描画、読み上げとフォーカスの対象から外し、コンポーネントとその状態を保持します。購読やタイマーは残るので、必要なものだけ `active` を使って止めてください。最大 128 画面をタブ全体で保持できます。戻る、置換やモーダルを閉じる操作で外れた画面の後始末は `useEffect` の解除処理で行います。

Android の戻る操作は一画面戻り、先頭ではホストに処理を返します。iOS では、戻り先がある画面の左端から内側へスワイプし、指を離すと一画面戻ります。右から左へ読むレイアウトでは右端から操作します。短い移動や引き返しで画面は変わりません。モーダル以外の画面は指に追従します。

どちらも `GoBack` キーとしてアプリに届きます。画面側でキーに `preventDefault()` や `stopPropagation()` を指定した場合はルーターに渡りません。iOS の読み上げ要素に対する「閉じる」操作も一画面戻ります。キーボードの Escape は直近のモーダルを閉じます。[端末の戻る操作の設計](../decisions/back.md)に、非表示の画面の扱いをまとめています。

## 画面の出し方

`Screen` の `animation` に名前を1つ書くと、その画面の出し方が変わります。`Router` に指定すると全画面の既定になり、`Screen` の指定が優先します。`animationDuration` で時間（ミリ秒）も変えられます。

```tsx
<Router animation="push-right">
	<Screen path="/" component={Home} />
	<Screen path="/photo/:id" component={Photo} animation="zoom" animationDuration={400} />
	<Screen path="/menu" component={Menu} animation="slide-bottom" />
</Router>
```

名前の `left`、`right`、`top`、`bottom` は、新しい画面が現れる側です。`slide-right` なら右から入ります。

| 値 | 動き |
|---|---|
| `"default"` | 指定がないときの動き。右から滑り込む。モーダルは下から |
| `"none"` | 動かさない |
| `"fade"` | 薄く現れる |
| `"fade-left"` `"fade-right"` `"fade-top"` `"fade-bottom"` | その側から少し動きながら薄く現れる |
| `"slide-left"` `"slide-right"` `"slide-top"` `"slide-bottom"` | その側から画面全体が入り、前の画面の上に重なる |
| `"push-left"` `"push-right"` `"push-top"` `"push-bottom"` | その側から入り、前の画面を反対側へ押し出す |
| `"zoom"` / `"zoom-out"` | 小さい状態から広がる / 大きい状態から縮む |
| `"pop"` | 少し行き過ぎて弾むように広がる |
| `"flip"` / `"flip-up"` | 縦の軸 / 横の軸で回って現れる |
| `"rotate"` | 傾いた小さい状態から回りながら現れる |

`slide_from_right` や `fade_from_bottom` などの React Native の名前も、同じ動きとして使えます。

画面を追加する間は前の画面が下に残り、戻るときは戻る画面が逆向きに動いて消えます。移り変わる間、背景が透明な画面は後ろの色（祖先の背景色、なければ白）で塗るので、下の画面は透けません。色を決めたい場合は、CSS の `--ruvo-screen-background` に指定してください。`replace` で置き換えられる画面は、消える動きをせずにすぐ消えます。

iOS では、画面の端から指を動かすと画面が指に付いて動き、下の前の画面が見えます。画面の半分を超えるか、弾いて離すと戻ります。`gestureEnabled={false}` で止められ、`gestureEnabled` を `true` にすると iOS 以外の指の操作でも使えます。モーダルは指で戻せません。Android のジェスチャー操作の戻るは OS が受けるため、指には追従せず、離すと戻る動きになります。

表にない1語はアプリの CSS のクラス名（`animation="lift"` なら `.ruvo-screen-lift`）、空白を含む値は CSS の `animation` として扱います。TS では `screenAnimation` で作れます。[独自の動きの作り方](../use/screen-animation.md)を参照してください。動きを減らす設定はホストとエンジンに従います。

`onChange` で受け取る `NavigationSnapshot` は JSON に変換できます。履歴に含まれるのはバージョン、タブ、パスとモーダルの区別です。入力欄や画面内の `state` を永続化する場合は、アプリで別途保存してください。

iOS、macOS、Android では、画面を移動するたびに履歴を端末に保存し、次の起動で自動的に戻します。読み終えるまでの短い間は初期画面を表示します。その間に移動した場合やリンクで起動した場合は、そちらを優先します。記録が壊れている、画面の登録がなくなった、大きすぎて保存できないときは初期画面から始めます。ログイン前の画面から必ず始めたい場合などは、`history={false}` で保存と復元を止められます。表示中に `true` から `false` へ変えると、保存した履歴も消します。`false` から `true` へ変えた場合は、いまの画面から保存を始め、以前の履歴は戻しません。履歴は `Storage` のキー `ruvo.router.history` に入ります（未検証）。
