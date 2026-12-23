# 画面遷移

`velix/router` の `Router` をアプリに一つ置き、`Screen` で画面を登録します。`velix create` で作成したプロジェクトの `src/App.tsx` に次の例を入れると、書名を押して詳細を開けます。既存プロジェクトでは新しい CLI を導入し、`velix upgrade` で型定義を更新してください。

```tsx
/** 本棚と詳細を行き来する最小の例。 */
import { Button, Text, View } from "velix";
import { Router, Screen, router } from "velix/router";
import type { Route } from "velix/router";
import type { JSX } from "velix/jsx-runtime";

/** 書名をパスの一つの区間として渡す。 */
function Home(): JSX.Element {
	/** 履歴に詳細を追加する。 */
	function open(): void {
		router.push("/books/:title", { title: "光の地図" });
	}

	return <Button onPress={open}>本を開く</Button>;
}

/** 復号済みの書名を表示する。直接開いた場合にも本棚に戻れる。 */
function Book({ params }: Route<"/books/:title">): JSX.Element {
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
export default function App(): JSX.Element {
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
- `Route<"/books/:id">` は文字列の `params.id`、実際のパス `path`、宣言したパス `pattern`、クエリの辞書 `query`、表示中かを表す `active` を受け取ります。`RouteParams<"/books/:id">` で引数の型だけを得られます。
- パスの引数名は英字または `_` で始まる英数字と `_` です。型検査はリテラルの引数名と値を検査します。画面が登録されているかは実行時に確認します。未登録のパスを `push` などに渡すとエラーが発生します。
- `/books/new` と `/books/:id` は固定の `new` を優先します。`/books/:id` と `/books/:title` のように同じ位置で区別できない宣言はエラーです。
- 引数の文字列は区間単位で符号化されます。外から受け取ったリンクはクエリを分けてから復号し、同名のクエリは最後の値を採用します。空の区間、`.`、`..`、制御文字、不正なパーセント符号化や 4096 文字を超えるパスは受け付けません。

## Web の履歴と外部リンク

Web では `#/books/sea` のように URL の `#` 以降を使います。静的なファイルサーバーで直接開けます。タブ選択と置換は現在位置のみを更新します。ブラウザで戻る・進む操作をしたときと再読み込みしたときは、パスと履歴の両方が有効な場合に復元します。ブラウザの履歴を使うときは `back()` の受け付け後、ブラウザの通知で画面が変わります。

`history={false}` でアプリ内だけの履歴にできます。履歴への書き込みをブラウザが拒否した場合もアプリ内の操作を続けられます。

外部リンクを渡すときは `<Router linkPrefixes={["velix://library"]}>` のように許可する接頭辞を宣言します。`router.open("velix://library/books/sea")` は `/books/sea` に移動します。OS への URL スキーム登録や、未起動のアプリをリンクで開く設定は別途必要です。リンクや履歴に秘密や個人情報を含めないでください。

## 状態、戻る操作、動き

非表示の画面は `display: none` で描画、読み上げとフォーカスの対象から外し、コンポーネントとその状態を保持します。購読やタイマーは残るので、必要なものだけ `active` を使って止めてください。最大 128 画面をタブ全体で保持できます。戻る、置換やモーダルを閉じる操作で外れた画面の後始末は `useEffect` の解除処理で行います。

Android の戻る操作は一画面戻り、先頭ではホストに処理を返します。iOS では、戻り先がある画面の左端から内側へスワイプし、指を離すと一画面戻ります。右から左へ読むレイアウトでは右端から操作します。短い移動や引き返しで画面は変わりません。指に追従する画面のプレビューはありません。

どちらも `GoBack` キーとしてアプリに届きます。画面側でキーに `preventDefault()` や `stopPropagation()` を指定した場合はルーターに渡りません。iOS の読み上げ要素に対する「閉じる」操作も一画面戻ります。キーボードの Escape は直近のモーダルを閉じます。[端末の戻る操作の設計](../decisions/back.md)に、非表示の画面の扱いをまとめています。

`animation="enter 150ms ease-out"` を `Router` または個別の `Screen` に指定すると、アプリの CSS に定義した `@keyframes enter` を画面の表示時に適用します。個別の設定が優先されます。動きを減らす設定はホストとエンジンに従います。

`onChange` で受け取る `NavigationSnapshot` は JSON に変換できます。履歴に含まれるのはバージョン、タブ、パスとモーダルの区別です。入力欄や画面内の `state` を永続化する場合は、アプリで別途保存してください。ネイティブでは起動後にアプリが履歴を読み取り、`router.restore` に渡せます。
