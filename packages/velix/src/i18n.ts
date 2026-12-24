// velix/i18n。文言を言語ごとに持ち、表示する言語を切り替える。Intl がない環境でも動く。
import { state } from "velix/state";

/** `count` で使い分ける文言。`count` が 1 なら `one`、それ以外は `other`。 */
export type Plural = { one?: string; other: string };

export type Messages = Record<string, string | Plural>;

export type I18nOptions<T extends Messages> = {
	/** 言語のタグ(`ja`、`en-US` など)ごとの文言。 */
	messages: Record<string, T>;
	/** 文言がない言語や項目で使う言語。 */
	fallback: string;
	/** 最初の言語。省略すると端末の言語を使う。 */
	locale?: string;
};

export type I18n<T extends Messages> = {
	/** 使っている言語。読んだコンポーネントは、切り替えで描き直す。 */
	readonly locale: string;
	/** 文言を持つ言語の一覧。 */
	readonly locales: readonly string[];
	setLocale(locale: string): void;
	/** `{name}` を `params` の値に置き換えた文言を返す。なければキーを返す。 */
	t(key: keyof T & string, params?: Record<string, string | number>): string;
};

/** 端末の言語のタグ。調べられない環境では undefined。 */
export function systemLocale(): string | undefined {
	const env = globalThis as unknown as {
		navigator?: { language?: string };
		Intl?: { DateTimeFormat(): { resolvedOptions(): { locale?: string } } };
	};

	return env.navigator?.language || env.Intl?.DateTimeFormat().resolvedOptions().locale;
}

/** `ja-JP` を `ja-jp`、`ja` の順に照合して、文言のある言語を選ぶ。 */
function pick(locales: readonly string[], wanted: string | undefined, fallback: string): string {
	let tag = wanted?.replace(/_/g, "-").toLowerCase() ?? "";

	while (tag) {
		const found = locales.find((locale) => locale.toLowerCase() === tag);

		if (found !== undefined) {
			return found;
		}

		tag = tag.slice(0, Math.max(tag.lastIndexOf("-"), 0));
	}

	return fallback;
}

/** 文言の切り替えを作る。ファイルの直下で一度だけ呼ぶ。 */
export function createI18n<T extends Messages>(options: I18nOptions<T>): I18n<T> {
	const { messages, fallback } = options;
	const locales = Object.keys(messages);
	const current = state(pick(locales, options.locale ?? systemLocale(), fallback));

	/** 指定の言語、なければ代わりの言語から文言を探す。 */
	function find(key: string): string | Plural | undefined {
		for (const locale of [current.value, fallback]) {
			const table = messages[locale];

			if (table && Object.hasOwn(table, key)) {
				return table[key];
			}
		}

		return undefined;
	}

	return {
		get locale() {
			return current.value;
		},
		locales,
		setLocale(locale) {
			current.value = pick(locales, locale, fallback);
		},
		t(key, params) {
			const found = find(key);

			if (found === undefined) {
				return key;
			}

			let text: string;

			if (typeof found === "string") {
				text = found;
			} else {
				text = params?.count === 1 ? (found.one ?? found.other) : found.other;
			}

			return text.replace(/\{(\w+)\}/g, (whole, name: string) =>
				params && Object.hasOwn(params, name) ? String(params[name]) : whole,
			);
		},
	};
}
