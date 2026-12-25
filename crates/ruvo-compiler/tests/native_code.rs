//! ネイティブコードの宣言を、各言語で普段使う書き方のまま読めることを検証する。

use std::fs;

use ruvo_compiler::{NativeShape, NativeSource, NativeUnit};

/// `src/N.拡張子` だけのプロジェクトを読む。失敗は診断の文にする。
fn load(extension: &str, source: &str) -> Result<NativeSource, String> {
	let root = tempfile::tempdir().unwrap();
	let id = format!("src/N.{extension}");

	// 実際の呼び出し元と同じく実体のパスを渡す。macOS の一時フォルダーはリンクの先にある。
	let path = root.path().canonicalize().unwrap();

	fs::create_dir(path.join("src")).unwrap();
	fs::write(path.join(&id), source).unwrap();
	NativeUnit::load(&path, &id)
		.map(|mut unit| unit.sources.remove(0))
		.map_err(|error| error.to_string())
}

/// 読めた関数を `名前(引数の型): 戻り値の型` で並べる。
fn functions(extension: &str, source: &str) -> Vec<String> {
	load(extension, source)
		.unwrap()
		.functions
		.iter()
		.map(|function| {
			let kinds: Vec<&str> = function
				.parameters
				.iter()
				.map(|item| item.ts.as_str())
				.collect();

			format!(
				"{}({}): {}",
				function.name,
				kinds.join(", "),
				function.result_ts
			)
		})
		.collect()
}

/// 読めた型を `名前{項目: 型}` か `名前[値]` で並べる。
fn types(extension: &str, source: &str) -> Vec<String> {
	load(extension, source)
		.unwrap()
		.types
		.iter()
		.map(|item| match &item.shape {
			NativeShape::Record(fields) => {
				let list: Vec<String> = fields
					.iter()
					.map(|field| format!("{}: {}", field.name, field.ts))
					.collect();

				format!("{}{{{}}}", item.name, list.join(", "))
			}
			NativeShape::Choice(names) => format!("{}[{}]", item.name, names.join(", ")),
		})
		.collect()
}

/// 引数のある注釈が、メソッドと型を隠さない。
#[test]
fn java_annotations_are_ignored() {
	let source = r#"public class N {
		@RequiresApi(api = 26)
		public String a(@Size(min = 1) final String x) { return x; }
		@SuppressWarnings({"unchecked"})
		public int b() { return 1; }
		@Throws(Error.class) @java.lang.Deprecated (since = "1")
		public int c() { return 1; }
		public @interface Mark { int v(); }
		public record P(@NonNull String name) {}
		public P d() { return null; }
	}"#;

	assert_eq!(
		functions("java", source),
		["a(string): string", "b(): number", "c(): number", "d(): P"]
	);
	assert_eq!(types("java", source), ["P{name: string}"]);
}

/// 引数や本体のある列挙型も、名前の一覧になる。
#[test]
fn enums_with_arguments_are_read() {
	let java = r#"public class N {
		public enum M implements Runnable {
			A(1), B(2) { public void run() { go(); } }, C;
			M(int v) {}
			public void run() {}
		}
		public M a(M m) { return m; }
	}"#;
	let kotlin = r#"enum class M(val v: Int = 0) { A(1), B(2); fun q() = 1 }
		class N { fun a(m: M): M = m }"#;

	assert_eq!(types("java", java), ["M[A, B, C]"]);
	assert_eq!(functions("java", java), ["a(M): M"]);
	assert_eq!(types("kt", kotlin), ["M[A, B]"]);
	assert_eq!(functions("kt", kotlin), ["a(M): M"]);
}

/// `fun interface` と無名関数は、公開する関数ではない。
#[test]
fn kotlin_fun_interface_is_not_a_function() {
	let source = r#"fun interface L { fun on(x: Int) }
		class N(private val c: android.content.Context) {
			@Suppress("a") val f = @Mark fun (x: Int): Int { return x }
			@Throws(Error::class) fun hello(then: @Mark (Int) -> Unit): Int = 1
		}"#;

	assert_eq!(
		functions("kt", source),
		["hello((value: number) => void): number"]
	);
}

/// `@file:JvmName` は、クラスの外の関数が入るクラスの名前を変える。
#[test]
fn kotlin_file_class_name_is_read() {
	let source = "@file:JvmName(\"Tools\")\npackage a.b\n\nfun hello(): Int = 1\n";

	assert_eq!(
		load("kt", source).unwrap().file_class.as_deref(),
		Some("Tools")
	);
	assert_eq!(load("kt", "fun hello() {}").unwrap().file_class, None);
}

/// 同じ関数を `#if` の枝ごとに書ける。条件は受け口に写すために残す。
#[test]
fn swift_conditional_functions_do_not_collide() {
	let source = r#"public final class N {
	#if os(iOS)
		public func hello() -> String { "i" }
	#elseif os(macOS)
		public func hello() -> String { "m" }
	#else
		public func hello() -> String { "x" }
		#if DEBUG
		public func only() {}
		#endif
	#endif
		public func both() {}
	}"#;
	let conditions: Vec<(String, Option<String>)> = load("swift", source)
		.unwrap()
		.functions
		.into_iter()
		.map(|function| (function.name, function.condition))
		.collect();
	let find = |text: &str| Some(text.to_owned());

	assert_eq!(
		conditions,
		[
			("hello".into(), find("(os(iOS))")),
			("hello".into(), find("!(os(iOS)) && (os(macOS))")),
			("hello".into(), find("!(os(iOS)) && !(os(macOS))")),
			("only".into(), find("!(os(iOS)) && !(os(macOS)) && (DEBUG)")),
			("both".into(), None),
		]
	);
}

/// 条件が同時に成り立つ二つの関数は、今までどおり知らせる。
#[test]
fn functions_that_can_coexist_are_still_reported() {
	let plain = "public func a() {}\npublic func a() {}\n";
	let mixed = "#if os(iOS)\npublic func a() {}\n#endif\npublic func a() {}\n";
	let nested =
		"#if X\npublic func a() {}\n#if Y\npublic func a() {}\n#endif\n#endif\npublic func b() {}";

	for source in [plain, mixed, nested] {
		assert!(load("swift", source).unwrap_err().contains("There are two"));
	}
}

/// C++ も、OS ごとに同じ関数を書ける。
#[test]
fn cpp_conditional_functions_do_not_collide() {
	let source = "#ifdef _WIN32\nRUVO_EXPORT int a() { return 1; }\n#else\n\
		RUVO_EXPORT int a() { return 2; }\n#endif\nRUVO_EXPORT int b() { return 3; }\n";
	let found = load("cpp", source).unwrap().functions;

	assert_eq!(found[0].condition.as_deref(), Some("(defined(_WIN32))"));
	assert_eq!(found[1].condition.as_deref(), Some("!(defined(_WIN32))"));
	assert_eq!(found[2].condition, None);
}

/// 生文字列の中の引用符と括弧は、後の宣言に影響しない。
#[test]
fn swift_raw_strings_are_masked() {
	let source = "public func a() -> String { #\"a \" { b\"# }\n\
		public func b() -> String { ##\"x \"# { \"## }\n\
		public func c() -> String { #\"\"\"\n { \" \"\"\" {\n\"\"\"# }\n\
		public func d() -> String { #\"\"\"# }\n\
		public func e() -> Int { 1 }\n";

	assert_eq!(
		functions("swift", source),
		[
			"a(): string",
			"b(): string",
			"c(): string",
			"d(): string",
			"e(): number"
		]
	);
}

/// Codable が使うのは名前ではなく、生の値である。
#[test]
fn swift_enums_use_raw_values() {
	let source = r#"enum C: String, Codable {
			case Red, Blue = "bl" // "コメント"
			case green = "g,1",
				last
			var next: Self { switch self { case .Red: return .Blue; default: return .Red } }
		}
		enum D: String, Codable { case a = "\n" }
		public func f(_ c: C) -> D { .a }"#;

	assert_eq!(types("swift", source), ["C[Red, bl, g,1, last]"]);
	assert_eq!(functions("swift", source), ["f(C): any"]);
}

/// CodingKeys で変えた名前と、受け渡さない項目を型に反映する。
#[test]
fn swift_coding_keys_rename_fields() {
	let source = r#"struct P: Codable {
			let userName: String
			var x, y: Double
			var skipped: Int = 0 { didSet { } }
			var size = 3
			enum CodingKeys: String, CodingKey { case userName = "user-name", x, y }
		}
		struct Q: Codable { var a: Int = 1 { didSet { } }; let b: Int, c: String; var d: Int { 3 } }
		public func f(_ p: P) -> Q { }"#;

	assert_eq!(
		types("swift", source),
		[
			"P{user-name: string, x: number, y: number}",
			"Q{a: number, b: number, c: string}"
		]
	);
}

/// 既定値の書き方によって、C++ の項目が消えない。
#[test]
fn cpp_fields_with_initializers_are_kept() {
	let source = r#"#include <ruvo.h>
		struct P {
			int size{3};
			int a{1}, b = 2, c;
			std::string name = std::string("x");
			[[maybe_unused]] std::vector<int> list{1, 2};
			using Other = int;
			static constexpr int LIMIT{4};
			P() = default;
			bool operator==(const P& other) const { return size == other.size; }
			int twice() const { return size * 2; } bool on{true};
		};
		[[nodiscard]] RUVO_EXPORT P hello([[maybe_unused]] const P& p) { return p; }"#;

	assert_eq!(
		types("cpp", source),
		[
			"P{size: number, a: number, b: number, c: number, name: string, list: number[], \
			 on: boolean}"
		]
	);
	assert_eq!(functions("cpp", source), ["hello(P): P"]);
}

/// 読めない型を使う型も対象外にし、宣言のない名前を TS に残さない。
#[test]
fn types_using_unreadable_types_are_dropped() {
	let java = "public class N {\n\trecord Bad(Thread t) {}\n\trecord Mid(Bad b) {}\n\
		\trecord Top(Mid m) {}\n\trecord Ok(int a) {}\n\tpublic Ok a() { return null; }\n}";
	let swift = "enum Bad: String, Codable { case a = \"\\n\" }\n\
		struct Top: Codable { let b: Bad }\npublic func f() -> Top { }";

	assert_eq!(types("java", java), ["Ok{a: number}"]);
	assert_eq!(types("swift", swift), ["Top{b: any}"]);
}

/// 値の中の `<<` は、型引数の括弧ではない。
#[test]
fn shifted_enum_values_keep_every_name() {
	let cpp = "enum class F { A = 1 << 0, B = 1 << 1, C };\nRUVO_EXPORT F f() { return F::A; }";
	let kotlin = "enum class F(val v: Int) { A(1 shl 0), B(if (2 < 3) 1 else 2), C(3) }\n\
		fun f(): F = F.A";

	assert_eq!(types("cpp", cpp), ["F[A, B, C]"]);
	assert_eq!(types("kt", kotlin), ["F[A, B, C]"]);
}
