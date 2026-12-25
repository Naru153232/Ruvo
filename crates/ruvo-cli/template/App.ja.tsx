/**
 * Hello Ruvo を表示する最初の画面。
 */

import { Button, Image, Linking, SafeAreaView, Text, View } from "ruvo";

import styles from "./App.module.css";
import logo from "./assets/logo.svg";
import mascot from "./assets/mascot.svg";

/** ボタンで開くウェブページ。自分のサイトの URL に置き換える。 */
const WEBSITE_URL = "https://www.npmjs.com/package/ruvo";

/** 画面の下に並べる、対応している端末の名前。 */
const PLATFORMS = ["iOS", "Android", "macOS", "Windows", "Linux", "Web"];

/**
 * ウェブページを OS のブラウザで開く。開けない環境では記録だけを残す。
 */
function openWebsite(): void {
	Linking.openURL(WEBSITE_URL).catch((error: unknown) => {
		console.warn("ウェブページを開けませんでした", error);
	});
}

/**
 * 画面を構築する。
 */
export default function App(): import("ruvo/jsx-runtime").JSX.Element {
	return (
		<SafeAreaView className={styles.container}>
			<View className={styles.hero}>
				<Image className={styles.mascot} src={mascot} alt="" />
				<Image className={styles.logo} src={logo} alt="Ruvo" />

				<Text className={styles.title}>Hello Ruvo</Text>
				<Text className={styles.lead}>
					ひとつの TSX と CSS から、どの端末にも美しいアプリを。
				</Text>

				<Button className={styles.primary} onPress={openWebsite}>
					ウェブサイトを開く
				</Button>

				<View className={styles.platforms}>
					{PLATFORMS.map((name) => (
						<Text key={name} className={styles.chip}>
							{name}
						</Text>
					))}
				</View>
			</View>

			<Text className={styles.hint}>src/App.tsx を編集して、自分の画面を作りましょう。</Text>
		</SafeAreaView>
	);
}
