/**
 * verify-web が使う WebAssembly の範囲だけを宣言する。
 * ブラウザ用の lib を読み込むと、Node.js にない名前まで型検査を通るため。
 */
declare namespace WebAssembly {
	class Module {
		constructor(bytes: Uint8Array);
		static imports(module: Module): { name: string }[];
		static exports(module: Module): { name: string }[];
	}
}
