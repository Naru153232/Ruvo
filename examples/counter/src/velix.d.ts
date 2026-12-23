// *.module.css はスコープ化したクラス名を、通常の CSS は副作用だけを提供する。
declare module "*.module.css" {
	const classes: Readonly<Record<string, string>>;
	export default classes;
}

declare module "*.css" {}

// import した画像とフォントは Engine の識別子を文字列として返す。
declare module "*.png" {
	const source: string;
	export default source;
}
declare module "*.jpg" {
	const source: string;
	export default source;
}
declare module "*.jpeg" {
	const source: string;
	export default source;
}
declare module "*.webp" {
	const source: string;
	export default source;
}
declare module "*.gif" {
	const source: string;
	export default source;
}
declare module "*.svg" {
	const source: string;
	export default source;
}
declare module "*.ttf" {
	const source: string;
	export default source;
}
declare module "*.otf" {
	const source: string;
	export default source;
}
