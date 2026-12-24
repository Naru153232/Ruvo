// velix/locale。端末の言語、書く向き、SDK が画面に出す文言を扱う。ほかのモジュールは読み込まない。

/** 右から左に書く言語。 */
const RTL_LANGUAGES = ["ar", "ckb", "dv", "fa", "he", "iw", "ps", "sd", "ug", "ur", "yi"];

type Globals = {
	__velix?: { hostInfo?: { name?: string; locale?: string } };
	navigator?: { language?: string };
	Intl?: { DateTimeFormat(): { resolvedOptions(): { locale?: string } } };
};

/** 端末の言語のタグ。調べられない環境では undefined。 */
export function systemLocale(): string | undefined {
	const env = globalThis as unknown as Globals;
	const found =
		env.__velix?.hostInfo?.locale
		|| env.navigator?.language
		|| env.Intl?.DateTimeFormat().resolvedOptions().locale;

	return found ? found.replace(/_/g, "-") : undefined;
}

/** 言語のタグから、文を書く向きを返す。文字体系の指定があれば、言語より優先する。 */
export function localeDirection(locale: string): "ltr" | "rtl" {
	const [language = "", ...rest] = locale.toLowerCase().split(/[-_]/);
	const script = rest.find((part) => part.length === 4);

	if (script) {
		return ["arab", "hebr", "thaa", "nkoo", "syrc", "adlm"].includes(script) ? "rtl" : "ltr";
	}

	return RTL_LANGUAGES.includes(language) ? "rtl" : "ltr";
}

/** SDK の部品が出す文言。言語を足すときは、ここに 1 行足す。 */
const LABELS: Record<string, { cancel: string; refreshing: string }> = {
	ar: { cancel: "إلغاء", refreshing: "جارٍ التحديث" },
	de: { cancel: "Abbrechen", refreshing: "Wird aktualisiert" },
	en: { cancel: "Cancel", refreshing: "Refreshing" },
	es: { cancel: "Cancelar", refreshing: "Actualizando" },
	fr: { cancel: "Annuler", refreshing: "Actualisation" },
	hi: { cancel: "रद्द करें", refreshing: "रीफ़्रेश हो रहा है" },
	id: { cancel: "Batal", refreshing: "Memperbarui" },
	it: { cancel: "Annulla", refreshing: "Aggiornamento" },
	ja: { cancel: "キャンセル", refreshing: "更新中" },
	ko: { cancel: "취소", refreshing: "새로고침 중" },
	pt: { cancel: "Cancelar", refreshing: "Atualizando" },
	ru: { cancel: "Отмена", refreshing: "Обновление" },
	th: { cancel: "ยกเลิก", refreshing: "กำลังรีเฟรช" },
	tr: { cancel: "İptal", refreshing: "Yenileniyor" },
	vi: { cancel: "Hủy", refreshing: "Đang làm mới" },
	zh: { cancel: "取消", refreshing: "正在刷新" },
};

/**
 * SDK の文言に使う言語。実際の端末が言語を知らせないとき(テストの土台など)は日本語にする。
 */
export function builtinLanguage(): string {
	const env = globalThis as unknown as Globals;
	const info = env.__velix?.hostInfo;
	const locale = info?.locale || (info?.name === "web" ? env.navigator?.language : undefined);

	return locale ? locale.split(/[-_]/)[0]!.toLowerCase() : "ja";
}

/** 端末の言語の文言を返す。ない言語は英語にする。 */
export function builtinLabel(key: "cancel" | "refreshing"): string {
	return (LABELS[builtinLanguage()] ?? LABELS.en!)[key];
}
