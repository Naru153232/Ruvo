// 起動画面。読み込みが終わるまで画面全体を覆う。中身を書かなければ、アプリのアイコンを中央に置く。
// 見た目の既定値は Engine の default.css にあり、アプリの CSS はいつも優先する。
import { appIcon, appName, splashColor } from "ruvo/app-info";
import { jsx } from "ruvo/jsx-runtime";
import type { Component, ElementProps, VNode } from "ruvo/jsx-runtime";

export type SplashViewProps = ElementProps["view"] & {
	/** false にすると消える。省略時は表示する。 */
	visible?: boolean;
};

/** アイコンの指定がなければ、アプリ名を表示する。 */
function fallback(): VNode {
	return appIcon
		? jsx("image", { src: appIcon, alt: appName, class: "ruvo-splash-icon" })
		: jsx("text", { class: "ruvo-splash-name", children: appName });
}

/** `if (!ready) return <SplashView />;` か、`<SplashView visible={!ready} />` のように使う。 */
export const SplashView: Component<SplashViewProps> = (props) => {
	const { visible = true, children, class: given, className, style, ...rest } = props;

	if (!visible) {
		return null;
	}

	const custom = className ?? given;
	// 利用者が見た目を指定したら、設定の背景色で上書きしない。
	const background = splashColor && !custom && !style ? { backgroundColor: splashColor } : style;

	return jsx("view", {
		...rest,
		class: custom ? `ruvo-splash ${custom}` : "ruvo-splash",
		style: background,
		children: children ?? fallback(),
	});
};
