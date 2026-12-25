/**
 * The first screen, which shows Hello Ruvo.
 */

import { Button, Linking, SafeAreaView, Text, View } from "ruvo";

import "./App.css";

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
		<SafeAreaView className="container">
			<View className="hero">
				<View className="logo" aria-hidden={true}>
					<Text className="logo-mark">R</Text>
				</View>

				<Text className="title">Hello Ruvo</Text>
				<Text className="lead">
					Beautiful apps for every device, from one TSX and CSS.
				</Text>

				<Button className="primary" onPress={openWebsite}>
					Open the website
				</Button>

				<View className="platforms">
					{PLATFORMS.map((name) => (
						<Text key={name} className="chip">
							{name}
						</Text>
					))}
				</View>
			</View>

			<Text className="hint">Edit src/App.tsx to build your own screen.</Text>
		</SafeAreaView>
	);
}
