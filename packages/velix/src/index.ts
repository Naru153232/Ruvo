// velix モジュールの公開 API。SDK は特定の JS エンジン、DOM、Node に依存しない。
import type { Component, ElementProps } from "velix/jsx-runtime";

export { __velixStart, getViewport, onAppEvent, render, useViewport } from "velix/app";
export { animate, spring } from "velix/animation";
export type { AnimationHandle, AnimationOptions, Easing, SpringOptions } from "velix/animation";
export { Fragment } from "velix/jsx-runtime";
export type {
	Child,
	ClickEvent,
	Component,
	FocusEvent,
	InputEvent,
	Key,
	KeyEvent,
	PointerEvent,
	ScrollEvent,
	Style,
	VNode,
} from "velix/jsx-runtime";
export type { AppEvent, Insets, State, Viewport } from "velix/runtime";
export { batch } from "velix/runtime";
export { computed } from "velix/reactive";
export type { Computed } from "velix/reactive";
export { effect, state, useEffect, useState } from "velix/state";

/** Engine が描く要素。コンポーネントとして使う。 */
export const View = "view" as unknown as Component<ElementProps["view"]>;
export const Text = "text" as unknown as Component<ElementProps["text"]>;
export const Button = "button" as unknown as Component<ElementProps["button"]>;
export const Input = "input" as unknown as Component<ElementProps["input"]>;
export const Image = "image" as unknown as Component<ElementProps["image"]>;
