/**
 * Skeleton を含む画面が、読み込み後に内容へ切り替わることを確かめる。
 */
import { withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(`import { Skeleton, Suspense, Text, View, createResource, type JSXElement } from "ruvo";

const bodies = createResource(async (id: number) => "本文" + id);

function Body(): JSXElement {
	return <Text>{bodies.read(1)}</Text>;
}

export default function App(): JSXElement {
	return (
		<View>
			<Suspense fallback={<Skeleton lines={3} />}>
				<Body />
			</Suspense>
			<Skeleton width={48} height={48} radius={24} />
		</View>
	);
}
`);
	app.check();
	app.test("--expect", "本文1");
});
console.log("skeleton の検証が通りました");
