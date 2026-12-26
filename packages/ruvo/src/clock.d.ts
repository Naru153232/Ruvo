// アプリ向けの時計の型。Node.js の型と同じ名前を別の型で宣言すると TS2403 になるので、
// package.json の exports の `ruvo/clock` で、Node.js 向けの解決では読み込まない。
export {};

declare global {
	interface Performance {
		/** この実行環境の時計の値をミリ秒で返す。 */
		now(): number;
	}
	var performance: Performance;
}
