/** 概算の位置を一度ずつ確認するアプリ専用の識別子。 */
import { defineConfig } from "velix/config";
export default defineConfig({
	name: "いまの座標",
	appId: "dev.velix.examples.coordinates",
	permissions: { location: "approximate" },
});
