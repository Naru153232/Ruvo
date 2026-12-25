//! CLI のコマンド一覧、引数とヘルプ。

use crate::platform::{LaunchOptions, Platform};
use crate::{cache, verification};
use clap::{Parser, Subcommand};
use std::path::PathBuf;

/// コマンドライン全体。
#[derive(Parser)]
#[command(name = "ruvo", version, about = "Ruvo の開発ツール")]
pub struct Cli {
	#[command(subcommand)]
	pub command: Command,
	/// Ruvo のソースの場所（省略時は、この ruvo をビルドした場所）
	#[arg(long, env = "RUVO_SOURCE", global = true)]
	pub source: Option<PathBuf>,
	/// 足りないツールの導入を、確認せずに許可する
	#[arg(short, long, global = true)]
	pub yes: bool,
}

/// サブコマンド。
#[derive(Subcommand)]
pub enum Command {
	/// 新しいフォルダーに Hello Ruvo のプロジェクトを作成する
	Create { name: PathBuf },
	/// Hello Ruvo のプロジェクトを作成する。名前を省くと今いるフォルダーに作る
	Init {
		/// 作成するフォルダー。既にある場合はその中に作る
		#[arg(conflicts_with = "root")]
		name: Option<PathBuf>,
		#[arg(long, default_value = ".")]
		root: PathBuf,
	},
	/// 型検査後、ウィンドウを開かずに画面を描いてボタンや表示をテストする
	Test(verification::Test),
	/// 変換したファイルと配布用 JavaScript の容量を表示する
	Inspect {
		#[command(flatten)]
		project: verification::Project,
		#[arg(long)]
		json: bool,
	},
	/// 型検査と描画を除いたアプリの変換時間を計測する
	Benchmark {
		#[command(flatten)]
		project: verification::Project,
		#[arg(long, default_value_t = 30, value_parser = clap::value_parser!(u32).range(1..=10000))]
		iterations: u32,
		#[arg(long)]
		json: bool,
	},
	/// 標準の配布先 dist のうち、生成後に変更されていないものを削除する
	Clean {
		platform: Option<Platform>,
		#[arg(long, default_value = ".")]
		root: PathBuf,
		/// 削除せず、対象を表示する
		#[arg(long)]
		dry_run: bool,
	},
	/// キャッシュ済みホストの一覧、使用量または古い世代の整理候補を表示する
	Cache(cache::Options),
	/// TypeScript の言語サービスで src の TS / JS と ruvo.config.ts を整形する
	Format {
		#[arg(long, default_value = ".")]
		root: PathBuf,
		/// 変更せずに整形の要否を調べる
		#[arg(long)]
		check: bool,
	},
	/// 生成したプロジェクトの SDK（node_modules/ruvo）をこの CLI の版に合わせる
	Upgrade {
		#[arg(long, default_value = ".")]
		root: PathBuf,
	},
	/// 未使用の宣言や戻り値の漏れも含めて TypeScript を検査する
	Lint {
		#[command(flatten)]
		project: verification::Project,
		/// 結果と診断を JSON で出力する
		#[arg(long)]
		json: bool,
	},
	/// 利用可能な仮想端末の名前と識別子を表示する
	Devices {
		platform: Option<Platform>,
		#[arg(long)]
		json: bool,
	},
	/// 開発ツールと SDK を診断する
	Doctor {
		platform: Option<Platform>,
		#[arg(long)]
		json: bool,
	},
	/// TypeScript の型、TSX と CSS、依存ファイルを検査する
	Check {
		#[arg(long, default_value = ".")]
		root: PathBuf,
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
		/// 結果と診断を JSON で出力する
		#[arg(long)]
		json: bool,
	},
	/// 開発サーバーに接続しないアプリを作成する
	Build {
		platform: Platform,
		#[arg(long, default_value = ".")]
		root: PathBuf,
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
		/// プロジェクト内の出力ディレクトリ（省略時は dist/<platform>）
		#[arg(long)]
		out_dir: Option<PathBuf>,
		#[arg(long, value_enum)]
		optimize: Option<cache::Optimization>,
		/// 出力形式（Android は apk、macOS と iOS Simulator は app、Web は html）
		#[arg(long)]
		format: Option<String>,
		/// ストアに提出する形式（Android は AAB、iOS は IPA）を、指定の鍵で署名して作る
		#[arg(long)]
		release: bool,
		/// 結果と診断を JSON で出力する
		#[arg(long)]
		json: bool,
	},
	/// ruvo などの道具を、許可を得て端末の PATH に追加する
	Path,
	/// CLI のバージョンを表示する
	Version,
	/// エンジンを事前コンパイルしてキャッシュに保存する
	Setup { platforms: Vec<Platform> },
	/// キャッシュのエンジンを起動し、保存のたびに画面を更新する
	Dev {
		/// 複数指定すると、1回の保存を全部に反映する
		platforms: Vec<Platform>,
		/// アプリのプロジェクト
		#[arg(long, default_value = ".")]
		root: PathBuf,
		/// 最初に実行するファイル（プロジェクトからの相対パス）
		#[arg(long, default_value = "src/App.tsx")]
		entry: String,
		/// 初回ビルドを禁止し、setup 済みの成果物だけを使う
		#[arg(long)]
		frozen: bool,
		#[command(flatten)]
		options: LaunchOptions,
	},
}

impl Command {
	/// 失敗も JSON で返すコマンドなら、その名前。
	pub fn json_name(&self) -> Option<&'static str> {
		match self {
			Command::Check { json: true, .. } => Some("check"),
			Command::Lint { json: true, .. } => Some("lint"),
			Command::Build { json: true, .. } => Some("build"),
			Command::Test(test) if test.json => Some("test"),
			_ => None,
		}
	}
}
