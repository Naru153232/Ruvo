// ruvo/locale。端末の言語、書く向き、SDK が画面に出す文言を扱う。ほかのモジュールは読み込まない。

/** 右から左に書く言語。 */
const RTL_LANGUAGES = ["ar", "ckb", "dv", "fa", "he", "iw", "ps", "sd", "ug", "ur", "yi"];

type Globals = {
	__ruvo?: { hostInfo?: { name?: string; locale?: string } };
	navigator?: { language?: string };
	Intl?: { DateTimeFormat(): { resolvedOptions(): { locale?: string } } };
};

/** 端末の言語のタグ。調べられない環境では undefined。 */
export function systemLocale(): string | undefined {
	const env = globalThis as unknown as Globals;
	const found =
		env.__ruvo?.hostInfo?.locale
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

type Label = "cancel" | "refreshing" | "remove" | "clear" | "done";

type PickerLabel =
	| "paste" | "previousMonth" | "nextMonth" | "color" | "hue" | "saturation" | "lightness"
	| "opacity" | "rating";

/** SDK の部品が出す文言。言語を足すときは、ここに 1 行足す。 */
const LABELS: Record<string, Record<Label, string>> = {
	ar: { cancel: "إلغاء", refreshing: "جارٍ التحديث", remove: "إزالة", clear: "مسح", done: "تم" },
	de: { cancel: "Abbrechen", refreshing: "Wird aktualisiert", remove: "Entfernen", clear: "Löschen", done: "Fertig" },
	en: { cancel: "Cancel", refreshing: "Refreshing", remove: "Remove", clear: "Clear", done: "Done" },
	es: { cancel: "Cancelar", refreshing: "Actualizando", remove: "Quitar", clear: "Borrar", done: "Listo" },
	fr: { cancel: "Annuler", refreshing: "Actualisation", remove: "Supprimer", clear: "Effacer", done: "OK" },
	hi: { cancel: "रद्द करें", refreshing: "रीफ़्रेश हो रहा है", remove: "हटाएँ", clear: "साफ़ करें", done: "हो गया" },
	id: { cancel: "Batal", refreshing: "Memperbarui", remove: "Hapus", clear: "Bersihkan", done: "Selesai" },
	it: { cancel: "Annulla", refreshing: "Aggiornamento", remove: "Rimuovi", clear: "Cancella", done: "Fine" },
	ja: { cancel: "キャンセル", refreshing: "更新中", remove: "取り除く", clear: "消す", done: "完了" },
	ko: { cancel: "취소", refreshing: "새로고침 중", remove: "제거", clear: "지우기", done: "완료" },
	pt: { cancel: "Cancelar", refreshing: "Atualizando", remove: "Remover", clear: "Limpar", done: "Concluído" },
	ru: { cancel: "Отмена", refreshing: "Обновление", remove: "Удалить", clear: "Очистить", done: "Готово" },
	th: { cancel: "ยกเลิก", refreshing: "กำลังรีเฟรช", remove: "นำออก", clear: "ล้าง", done: "เสร็จสิ้น" },
	tr: { cancel: "İptal", refreshing: "Yenileniyor", remove: "Kaldır", clear: "Temizle", done: "Bitti" },
	vi: { cancel: "Hủy", refreshing: "Đang làm mới", remove: "Xóa", clear: "Xóa hết", done: "Xong" },
	zh: { cancel: "取消", refreshing: "正在刷新", remove: "移除", clear: "清除", done: "完成" },
};

/** 値を選ぶ部品の文言。 */
const PICKER_LABELS: Record<string, Record<PickerLabel, string>> = {
	ar: { paste: "لصق", previousMonth: "الشهر السابق", nextMonth: "الشهر التالي", color: "اللون", hue: "درجة اللون", saturation: "التشبع", lightness: "الإضاءة", opacity: "العتامة", rating: "التقييم" },
	de: { paste: "Einsetzen", previousMonth: "Vorheriger Monat", nextMonth: "Nächster Monat", color: "Farbe", hue: "Farbton", saturation: "Sättigung", lightness: "Helligkeit", opacity: "Deckkraft", rating: "Bewertung" },
	en: { paste: "Paste", previousMonth: "Previous month", nextMonth: "Next month", color: "Color", hue: "Hue", saturation: "Saturation", lightness: "Lightness", opacity: "Opacity", rating: "Rating" },
	es: { paste: "Pegar", previousMonth: "Mes anterior", nextMonth: "Mes siguiente", color: "Color", hue: "Tono", saturation: "Saturación", lightness: "Luminosidad", opacity: "Opacidad", rating: "Valoración" },
	fr: { paste: "Coller", previousMonth: "Mois précédent", nextMonth: "Mois suivant", color: "Couleur", hue: "Teinte", saturation: "Saturation", lightness: "Luminosité", opacity: "Opacité", rating: "Note" },
	hi: { paste: "चिपकाएँ", previousMonth: "पिछला महीना", nextMonth: "अगला महीना", color: "रंग", hue: "रंगत", saturation: "संतृप्ति", lightness: "चमक", opacity: "अपारदर्शिता", rating: "रेटिंग" },
	id: { paste: "Tempel", previousMonth: "Bulan sebelumnya", nextMonth: "Bulan berikutnya", color: "Warna", hue: "Rona", saturation: "Saturasi", lightness: "Kecerahan", opacity: "Opasitas", rating: "Peringkat" },
	it: { paste: "Incolla", previousMonth: "Mese precedente", nextMonth: "Mese successivo", color: "Colore", hue: "Tonalità", saturation: "Saturazione", lightness: "Luminosità", opacity: "Opacità", rating: "Valutazione" },
	ja: { paste: "貼り付け", previousMonth: "前の月", nextMonth: "次の月", color: "色", hue: "色相", saturation: "彩度", lightness: "明度", opacity: "不透明度", rating: "評価" },
	ko: { paste: "붙여넣기", previousMonth: "이전 달", nextMonth: "다음 달", color: "색상", hue: "색조", saturation: "채도", lightness: "밝기", opacity: "불투명도", rating: "평점" },
	pt: { paste: "Colar", previousMonth: "Mês anterior", nextMonth: "Próximo mês", color: "Cor", hue: "Matiz", saturation: "Saturação", lightness: "Luminosidade", opacity: "Opacidade", rating: "Avaliação" },
	ru: { paste: "Вставить", previousMonth: "Предыдущий месяц", nextMonth: "Следующий месяц", color: "Цвет", hue: "Оттенок", saturation: "Насыщенность", lightness: "Яркость", opacity: "Непрозрачность", rating: "Оценка" },
	th: { paste: "วาง", previousMonth: "เดือนก่อนหน้า", nextMonth: "เดือนถัดไป", color: "สี", hue: "เฉดสี", saturation: "ความอิ่มตัว", lightness: "ความสว่าง", opacity: "ความทึบ", rating: "คะแนน" },
	tr: { paste: "Yapıştır", previousMonth: "Önceki ay", nextMonth: "Sonraki ay", color: "Renk", hue: "Ton", saturation: "Doygunluk", lightness: "Açıklık", opacity: "Opaklık", rating: "Derecelendirme" },
	vi: { paste: "Dán", previousMonth: "Tháng trước", nextMonth: "Tháng sau", color: "Màu", hue: "Sắc độ", saturation: "Độ bão hòa", lightness: "Độ sáng", opacity: "Độ mờ đục", rating: "Đánh giá" },
	zh: { paste: "粘贴", previousMonth: "上个月", nextMonth: "下个月", color: "颜色", hue: "色相", saturation: "饱和度", lightness: "亮度", opacity: "不透明度", rating: "评分" },
};

/**
 * SDK の文言に使う言語。実際の端末が言語を知らせないとき(テストの土台など)は日本語にする。
 */
export function builtinLanguage(): string {
	const env = globalThis as unknown as Globals;
	const info = env.__ruvo?.hostInfo;
	const locale = info?.locale || (info?.name === "web" ? env.navigator?.language : undefined);

	return locale ? locale.split(/[-_]/)[0]!.toLowerCase() : "ja";
}

/** 端末の言語の文言を返す。ない言語は英語にする。 */
export function builtinLabel(key: Label | PickerLabel): string {
	const language = builtinLanguage();
	const all: Record<string, string> = {
		...(LABELS[language] ?? LABELS.en!), ...(PICKER_LABELS[language] ?? PICKER_LABELS.en!),
	};

	return all[key]!;
}
