/** 写真のプレビューだけを扱うサンプル専用の名前と識別子。 */
import { defineConfig } from "ruvo/config";
export default defineConfig({
	name: "旅の一枚",
	appId: "dev.ruvo.examples.postcard",
	// 画像の参照は撮影した写真だけ。端末の外から取得する機能を含めない。
	remoteImages: false,
});
