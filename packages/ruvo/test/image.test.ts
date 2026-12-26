// Image の React Native 互換の属性が、Engine の属性と CSS の宣言になることを検証する。

import { test } from "node:test";
import assert from "node:assert/strict";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render, Canvas, Icon, Image, ImageBackground } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("Image turns React Native props into src and style", () => {
	render(jsx(Image, {
		source: { uri: "https://example.com/a.png", width: 10 },
		resizeMode: "center",
		tintColor: "red",
		blurRadius: 2,
		height: 20,
		style: "opacity: 0.5",
	}));
	assert.equal(host.root!.props.src, "https://example.com/a.png");
	assert.equal(
		host.root!.props.style,
		"width: 10px; height: 20px; object-fit: scale-down; tint-color: red; filter: blur(2px); opacity: 0.5",
	);
});

test("Image calls onLoadEnd after success and failure", () => {
	const seen: string[] = [];

	render(jsx(Image, {
		src: "a.png",
		onLoadStart: () => seen.push("start"),
		onError: () => seen.push("error"),
		onLoadEnd: () => seen.push("end"),
	}));
	host.emit(host.root!.id, "load", { width: 1, height: 1 });
	host.emit(host.root!.id, "error");
	assert.deepEqual(seen, ["start", "end", "error", "end"]);
});

test("Icon color, ImageBackground and Canvas ellipse", () => {
	render(jsx(Icon, { src: "a.png", color: "blue" }));
	assert.match(String(host.root!.props.style), /tint-color: blue/);

	render(jsx(ImageBackground, { src: "a.png", children: "x" }));
	assert.match(String(host.root!.props.style), /position: relative/);

	render(jsx(Canvas, { commands: [{ type: "ellipse", x: 10, y: 10, radiusX: 4, radiusY: 2 }] }));
	assert.equal(
		host.root!.props.commands,
		JSON.stringify([{ type: "path", d: "M6 10A4 2 0 1 0 14 10A4 2 0 1 0 6 10Z" }]),
	);
});

test("ImageBackground keeps container props on the outer view", () => {
	render(jsx(ImageBackground, { src: "a.png", disabled: true, "aria-label": "card", resizeMode: "contain" }));
	assert.equal(host.root!.props.disabled, true);
	assert.equal(host.root!.props["aria-label"], "card");

	const image = host.root!.children[0]!;

	assert.equal(image.props.disabled, undefined);
	assert.match(String(image.props.style), /object-fit: contain/);
});
