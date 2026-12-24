/** 本棚を行き来して、タブごとに検索語と入力欄が残ることを試す。 */
import { Button, Input, Text, View, state, useEffect } from "velix";
import { DeviceError, FileSystem, Platform, createMemoryFileSystem } from "velix/device";
import { Router, Screen, router } from "velix/router";
import type { Route } from "velix/router";
import "./App.css";

const books = [
	{ id: "light", title: "光の地図", author: "日向 はる", number: "01", color: "blue" },
	{ id: "sea", title: "波の手紙", author: "水野 あお", number: "02", color: "green" },
	{ id: "forest", title: "森の時計", author: "小枝 りつ", number: "03", color: "rust" },
];
type Book = (typeof books)[number];

// URL と履歴には本の ID だけを載せる。保存先のない環境では編集前に制限を表示する。
const temporary = Platform.is("headless") || !FileSystem.isAvailable();
const files = temporary ? createMemoryFileSystem() : FileSystem;
const notes = state<Record<string, string>>({});
const loaded = state(temporary);
const readError = state("");
const attempts = state(0);
const saving = state(false);

/** 検索語や下書きを使わず、あらかじめ決めた本の ID だけで名前を作る。 */
function filename(book: Book): string {
	return "note-" + book.id + ".txt";
}

/** アプリの起動時に既知の本だけを復元する。読込失敗後の上書きを防ぐ。 */
function useNotes(): void {
	useEffect(() => {
		if (loaded.value) {
			return;
		}

		let current = true;
		const jobs = books.map((book) => files.readText(filename(book)));

		Promise.all(jobs).then((values) => {
			if (!current) {
				return;
			}

			const saved: Record<string, string> = {};

			books.forEach((book, index) => {
				const value = values[index];

				if (value !== null) {
					saved[book.id] = value;
				}
			});
			notes.value = saved;
			loaded.value = true;
		}, (error: unknown) => {
			if (!current) {
				return;
			}

			readError.value = error instanceof DeviceError ? error.message : "メモを読み込めませんでした";
		});
		return () => {
			current = false;

			for (const job of jobs) {
				job.cancel();
			}
		};
	}, [attempts.value]);
}

/** 復元が終わるまでは空の入力欄を表示しない。復元に失敗したときだけ再試行できる。 */
function Loading() {
	/** 現在の読み込みを終えてから次の試行を開始する。 */
	function retry() {
		readError.value = "";
		attempts.value++;
	}
	return (
		<>
			<Text className="hint">{readError.value || "メモを読み込み中…"}</Text>
			{readError.value && <Button className="plain" onPress={retry}>もう一度読み込む</Button>}
		</>
	);
}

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
						value={search.value} onChange={(event) => { search.value = event.value; }} />
				)}
				<View className="list">
					{memo && !loaded.value && <Loading />}
					{items.map((book) => <BookRow key={book.id} book={book} memo={memo} />)}
					{items.length === 0 && (!memo || loaded.value) && (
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
	if (!router.back()) {
		router.replace("/");
	}
}

/** ファイル操作の完了後にだけ一覧を更新する。途中で戻った場合は元の画面を保つ。 */
async function change(book: Book, value: string | null): Promise<void> {
	const name = filename(book);
	const updated = { ...notes.value };

	if (value === null) {
		await files.remove(name);
		delete updated[book.id];
	} else {
		await files.writeText(name, value, { overwrite: updated[book.id] !== undefined });
		updated[book.id] = value;
	}

	notes.value = updated;
}

/** 編集中の下書きは確定するまで一覧に反映しない。 */
function Editor({ book }: { book: Book; }) {
	const draft = state(notes.value[book.id] ?? "");
	const confirming = state(false);
	const error = state("");
	const mounted = state(false);
	const hint = temporary ? "この環境では終了するとメモが消えます。" : "この端末のアプリ内に保存します。";

	useEffect(() => {
		mounted.value = true;
		return () => { mounted.value = false; };
	}, []);

	/** 不成功なら下書きを残す。削除には別の確認操作を必要とする。 */
	async function submit(value: string | null) {
		if (saving.value || value === "" || (value === null && !confirming.value)) {
			return;
		}

		saving.value = true;
		error.value = "";
		const page = router.current;

		try {
			await change(book, value);

			if (mounted.value && page === router.current && !router.dismiss()) {
				returnToList();
			}
		} catch (e) {
			error.value = e instanceof DeviceError ? e.message : "メモを更新できませんでした";
		} finally {
			saving.value = false;
		}
	}

	return (
		<View className="content">
			<Text className="heading">メモを編集</Text>
			<Text className="title">{book.title}</Text>
			<Input className="field" aria-label="読書メモ" placeholder="心に残った一文"
				disabled={saving.value || confirming.value} value={draft.value}
				onChange={(event) => { draft.value = event.value; }} />
			<Text className={error.value ? "error" : "hint"}>
				{error.value || (saving.value ? "更新中…" : confirming.value ? "この本のメモを削除しますか？" : hint)}
			</Text>
			{confirming.value ? (
				<>
					<Button className="danger" disabled={saving.value}
						onPress={() => { void submit(null); }}>削除する</Button>
					<Button disabled={saving.value}
						onPress={() => { confirming.value = false; error.value = ""; }}>編集に戻る</Button>
				</>
			) : (
				<>
					<Button className="primary" disabled={saving.value || !draft.value.trim()}
						onPress={() => { void submit(draft.value.trim()); }}>保存する</Button>
					<Button disabled={saving.value} onPress={returnToList}>キャンセル</Button>
					{notes.value[book.id] !== undefined && (
						<Button className="remove" disabled={saving.value}
							onPress={() => { confirming.value = true; error.value = ""; }}>メモを削除</Button>
					)}
				</>
			)}
		</View>
	);
}

/** パスの引数から本を探す。外から未知の ID を指定されても操作できるようにする。 */
function BookPage({ params, pattern }: Route<"/books/:id" | "/edit/:id">) {
	const book = books.find((item) => item.id === params.id);

	if (book && pattern === "/edit/:id") {
		if (loaded.value) {
			return <View className="page"><Editor book={book} /></View>;
		}

		return (
			<View className="page">
				<View className="content">
					<Loading />
					<Button onPress={returnToList}>キャンセル</Button>
				</View>
			</View>
		);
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
						{loaded.value ? (
							<>
								<Text className="memo">{notes.value[book.id] ?? "メモはまだありません。"}</Text>
								<Button className="primary" disabled={saving.value}
									onPress={() => router.present("/edit/:id", { id: book.id })}>
									{notes.value[book.id] ? "メモを修正" : "メモを書く"}
								</Button>
							</>
						) : <Loading />}
					</>
				) : <Text className="title">この本は見つかりません。</Text>}
			</View>
		</View>
	);
}

/** 同じ画面の登録を Web とネイティブの両方で利用する。 */
export default function App() {
	useNotes();
	return (
		<Router animation="enter 150ms ease-out" linkPrefixes={["velix://library"]}>
			<Screen path="/" component={Library} />
			<Screen path="/notes" component={Library} />
			<Screen path="/books/:id" component={BookPage} />
			<Screen path="/edit/:id" component={BookPage} animation="rise 180ms ease-out" />
		</Router>
	);
}
