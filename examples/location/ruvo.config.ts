/** 概算の位置を一度ずつ確認するアプリ専用の識別子。 */
import { defineConfig } from "ruvo/config";
export default defineConfig({
	name: "いまの座標",
	appId: "dev.ruvo.examples.coordinates",
	permissions: { location: "approximate" },
});
