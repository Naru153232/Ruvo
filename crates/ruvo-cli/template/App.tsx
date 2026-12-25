/**
 * The first screen, which shows Hello Ruvo.
 */

import { Button, Linking, SafeAreaView, Text, View } from "ruvo";

import styles from "./App.module.css";

/** The web page the button opens. Replace it with the URL of your own site. */
const WEBSITE_URL = "https://www.npmjs.com/package/ruvo";

/** The names of the supported platforms, listed at the bottom of the screen. */
const PLATFORMS = ["iOS", "Android", "macOS", "Windows", "Linux", "Web"];

/**
 * Opens the web page in the system browser. Where it cannot, only a log is left.
 */
function openWebsite(): void {
	Linking.openURL(WEBSITE_URL).catch((error: unknown) => {
		console.warn("Could not open the web page", error);
	});
}

/**
 * Builds the screen.
 */
export default function App(): import("ruvo/jsx-runtime").JSX.Element {
	return (
		<SafeAreaView className={styles.container}>
			<View className={styles.hero}>
				<View className={styles.logo} aria-hidden={true}>
					<Text className={styles.logoMark}>R</Text>
				</View>

				<Text className={styles.title}>Hello Ruvo</Text>
				<Text className={styles.lead}>
					Beautiful apps for every device, from one TSX and CSS.
				</Text>

				<Button className={styles.primary} onPress={openWebsite}>
					Open the website
				</Button>

				<View className={styles.platforms}>
					{PLATFORMS.map((name) => (
						<Text key={name} className={styles.chip}>
							{name}
						</Text>
					))}
				</View>
			</View>

			<Text className={styles.hint}>Edit src/App.tsx to build your own screen.</Text>
		</SafeAreaView>
	);
}
