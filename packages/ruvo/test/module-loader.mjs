// Engine のローダーの代役。関数本体のモジュールを id で読み込んで実行する。
import vm from "node:vm";

// `modules` を読み込む。戻り値の関数に id を渡すと、その公開内容が返る。
export function createLoader(modules, globals) {
	const context = vm.createContext(globals);
	const code = new Map(modules.map((module) => [module.id, module.code]));
	const loaded = new Map();
	const errors = new Map();

	// 一度だけ評価する。循環 import では評価途中の内容を返す。
	function load(id) {
		if (errors.has(id)) {
			throw errors.get(id);
		}

		if (loaded.has(id)) {
			return loaded.get(id);
		}

		if (!code.has(id)) {
			throw new Error(`unknown module ${id}`);
		}

		const namespace = Object.create(null);

		loaded.set(id, namespace);
		// 公開する名前を getter として足す。
		const define = (name, get) =>
			Object.defineProperty(namespace, name, { enumerable: true, get });
		const body = vm.compileFunction(
			`"use strict";${code.get(id)}`,
			["__import", "__export", "__exportStar", "__importAsync"],
			{ parsingContext: context, filename: id },
		);

		try {
			body(
				load,
				(getters) => Object.entries(getters).forEach(([name, get]) => define(name, get)),
				(other) => {
					for (const name of Object.keys(other)) {
						if (name !== "default" && !(name in namespace)) {
							define(name, () => other[name]);
						}
					}
				},
				(next) => Promise.resolve().then(() => load(next)),
			);
		} catch (error) {
			errors.set(id, error);
			throw error;
		}

		return namespace;
	}
	return load;
}
