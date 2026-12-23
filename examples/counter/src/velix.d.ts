// *.module.css はスコープ化したクラス名を、通常の CSS は副作用だけを提供する。
declare module "*.module.css" {
	const classes: Readonly<Record<string, string>>;
	export default classes;
}

declare module "*.css" {}
