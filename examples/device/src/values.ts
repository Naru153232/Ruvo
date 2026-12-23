/** 色見本を開いただけでは不要な RGB と HSL の変換を、数値表示から読み込む。 */
type ColorValues = { rgb: string; hsl: string; };

/** 6 桁の色コードを 0〜255 の RGB と度・百分率の HSL に変換する。 */
export function values(code: string): ColorValues {
	if (!/^#[0-9a-f]{6}$/i.test(code)) {
		throw new Error("6 桁の色コードが必要です");
	}

	const [r, g, b] = [1, 3, 5].map((start) => parseInt(code.slice(start, start + 2), 16));
	const high = Math.max(r, g, b);
	const low = Math.min(r, g, b);
	const range = high - low;
	const lightness = (high + low) / 510;
	const saturation = range === 0 ? 0 : range / (255 - Math.abs(high + low - 255));
	let hue = 0;

	if (range > 0) {
		if (high === r) {
			hue = (g - b) / range;
		} else if (high === g) {
			hue = (b - r) / range + 2;
		} else {
			hue = (r - g) / range + 4;
		}
	}

	const degrees = Math.round((hue + 6) * 60) % 360;
	const s = Math.round(saturation * 100);
	const l = Math.round(lightness * 100);

	return { rgb: `${r}, ${g}, ${b}`, hsl: `${degrees}°  ${s}%  ${l}%` };
}
