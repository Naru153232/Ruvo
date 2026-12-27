/**
 * GlassView と KeyboardAvoidingView が使えることを確かめる。見た目は端末での確認が必要。
 */
import { snippet, withApp } from "./lib/app-test.ts";

withApp((app) => {
	app.write(snippet("docs/use/glass-view.md"));
	app.check();
	app.write('import { GlassContainer, GlassPanel, GlassView } from "ruvo";\nexport default () => (\n	<GlassContainer spacing={24}>\n		<GlassView interactive>\n			<GlassPanel title="a" interactive />\n		</GlassView>\n	</GlassContainer>\n);\n');
	app.check();
});
console.log("GlassView の検証が通りました");
