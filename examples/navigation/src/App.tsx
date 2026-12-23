/** 本棚を行き来して、タブごとに検索語と入力欄が残ることを試す。 */
import { Button, Input, Text, View, state } from "velix";
import { Router, Screen, router } from "velix/router";
import type { Route } from "velix/router";
import "./App.css";

const books = [
	{ id: "light", title: "光の地図", author: "日向 はる", number: "01", color: "blue" },
	{ id: "sea", title: "波の手紙", author: "水野 あお", number: "02", color: "green" },
	{ id: "forest", title: "森の時計", author: "小枝 りつ", number: "03", color: "rust" },
];
type Book = (typeof books)[number];

// メモはこのサンプルを終了すると消える。URL と履歴には本の ID だけを載せる。
const notes = state<Record<string, string>>({});

/** 表紙と書名をまとめて押せる本の行。 */
function BookRow({ book, memo }: { book: Book; memo: boolean; }) {
	/** 同じ本でも別のタブから開くと独立した画面になる。 */
	function openBook() {
		router.push("/books/:id", { id: book.id });
	}

	return (
		<Button className="book" aria-label={book.title} onPress={openBook}>
			<View className={"cover " + book.color} aria-hidden={true}>
				<Text className="number">{book.number}</Text>
				<View className="stripe" />
			</View>
			<View className="info">
				<Text className="title">{book.title}</Text>
				<Text className="detail">{memo ? notes.value[book.id] : book.author}</Text>
			</View>
			<Text className="arrow" aria-hidden={true}>›</Text>
		</Button>
	);
}

/** 両方のタブで同じ一覧を使い、検索語は本棚の画面にだけ持たせる。 */
function Library({ path }: Route) {
	const search = state("");
	const memo = path.split("?")[0] === "/notes";
	const items = books.filter((item) =>
		memo ? !!notes.value[item.id] : item.title.includes(search.value.trim()),
	);

	return (
		<View className="page">
			<View className="content">
				<Text className="heading">読書ノート</Text>
				<View className="tabs">
					<Button className={memo ? "tab" : "tab selected"} disabled={!memo}
						onPress={() => router.select("/")}>本棚</Button>
					<Button className={memo ? "tab selected" : "tab"} disabled={memo}
						onPress={() => router.select("/notes")}>メモ</Button>
				</View>
				{!memo && (
					<Input className="field" aria-label="本を検索" placeholder="タイトルで検索"
						value={search.value} onInput={(event) => { search.value = event.value; }} />
				)}
				<View className="list">
					{items.map((book) => <BookRow key={book.id} book={book} memo={memo} />)}
					{items.length === 0 && (
						<Text className="empty">
							{memo ? "本を開いて、最初のメモを書きましょう。" : "一致する本がありません。"}
						</Text>
					)}
				</View>
			</View>
		</View>
	);
}

/** 外部リンクで直接開いたときにも本棚へ移れるようにする。 */
function returnToList() {
	if (!router.back()) router.replace("/");
}

/** 編集中の下書きは確定するまで一覧に反映しない。 */
function Editor({ book }: { book: Book; }) {
	const draft = state(notes.value[book.id] ?? "");

	/** メモをメモリ上に残し、開いていた詳細へ戻す。 */
	function save() {
		if (!draft.value.trim()) return;
		notes.value = { ...notes.value, [book.id]: draft.value.trim() };
		if (!router.dismiss()) returnToList();
	}

	return (
		<View className="content">
			<Text className="heading">メモを編集</Text>
			<Text className="title">{book.title}</Text>
			<Input className="field" aria-label="読書メモ" placeholder="心に残った一文"
				value={draft.value} onInput={(event) => { draft.value = event.value; }} />
			<Text className="hint">アプリを終了するとメモは消えます。</Text>
			<Button className="primary" onPress={save} disabled={!draft.value.trim()}>保存する</Button>
			<Button className="plain" onPress={returnToList}>キャンセル</Button>
		</View>
	);
}

/** パスの引数から本を探す。外から未知の ID を指定されても操作できるようにする。 */
function BookPage({ params, pattern }: Route<"/books/:id" | "/edit/:id">) {
	const book = books.find((item) => item.id === params.id);
	if (book && pattern === "/edit/:id") {
		return <View className="page"><Editor book={book} /></View>;
	}

	return (
		<View className="page">
			<View className="content">
				<Button className="back" aria-label="一覧に戻る" onPress={returnToList}>‹  一覧に戻る</Button>
				{book ? (
					<>
						<View className={"large cover " + book.color} aria-hidden={true}>
							<Text className="number">{book.number}</Text>
							<View className="stripe" />
						</View>
						<Text className="heading">{book.title}</Text>
						<Text className="author">{book.author}</Text>
						<Text className="memo">{notes.value[book.id] ?? "メモはまだありません。"}</Text>
						<Button className="primary"
							onPress={() => router.present("/edit/:id", { id: book.id })}>
							{notes.value[book.id] ? "メモを修正" : "メモを書く"}
						</Button>
					</>
				) : <Text className="title">この本は見つかりません。</Text>}
			</View>
		</View>
	);
}

/** 同じ画面の登録を Web とネイティブの両方で利用する。 */
export default function App() {
	return (
		<Router animation="enter 150ms ease-out" linkPrefixes={["velix://library"]}>
			<Screen path="/" component={Library} />
			<Screen path="/notes" component={Library} />
			<Screen path="/books/:id" component={BookPage} />
			<Screen path="/edit/:id" component={BookPage} animation="rise 180ms ease-out" />
		</Router>
	);
}
