// CSS の動きの通知は購読した要素にだけ届き、古い退場の依頼では閉じないことを確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import type { AnimationEvent, MotionEndEvent, TransitionEvent, ViewProps } from "ruvo";
import { installMockHost } from "./mock-host.ts";

const host = installMockHost();
const { render } = await import("ruvo");
const { jsx } = await import("ruvo/jsx-runtime");

test("CSS の終了と取り消しを要素ごとに受け取り、購読が外れたら通知を止める", () => {
	const received: string[] = [];
	/** アニメーションの名前と、待ち時間を除く秒数を読む。 */
	function animation(event: AnimationEvent): void {
		received.push([event.type, event.animationName, event.elapsedTime, event.pseudoElement].join("/"));
	}
	/** 複数のプロパティの遷移を名前で見分ける。 */
	function transition(event: TransitionEvent): void {
		received.push([event.type, event.propertyName, event.elapsedTime].join("/"));
	}

	const listeners: ViewProps = {
		onAnimationEnd: animation,
		onAnimationCancel: animation,
		onTransitionEnd: transition,
		onTransitionCancel: transition,
	};

	render(jsx("view", { ...listeners, children: jsx("view", listeners) }));
	const child = host.root!.children[0];

	for (const name of Object.keys(listeners)) {
		assert.equal(child.props[name], true);
	}

	host.emit(child.id, "animationend", { animationName: "fade", elapsedTime: 1, pseudoElement: "" });
	host.emit(child.id, "animationcancel", {
		animationName: "spin", elapsedTime: 0.5, pseudoElement: "::before",
	});
	host.emit(child.id, "transitionend", { propertyName: "opacity", elapsedTime: 0.25 });
	host.emit(child.id, "transitioncancel", { propertyName: "left", elapsedTime: 0 });
	assert.deepEqual(received, [
		"animationend/fade/1/", "animationcancel/spin/0.5/::before",
		"transitionend/opacity/0.25", "transitioncancel/left/0",
	]);

	render(jsx("view", { ...listeners, children: jsx("view", {}) }));
	assert.deepEqual(child.props, {});
	host.emit(child.id, "animationend", { animationName: "old", elapsedTime: 1 });
	assert.equal(received.length, 4);
	render(null);
});

test("退場の依頼を付け替えた後や破棄後は、元の依頼の応答を受け取らない", () => {
	const done: number[] = [];
	/** 指定した番号で退場を依頼し、省略したときは取り消す。 */
	function draw(token?: number): void {
		const props: ViewProps = {
			"data-ruvo-motion-end": token,
			onMotionEnd: (event: MotionEndEvent) => done.push(event.token),
		};

		render(jsx("view", { ...props, children: jsx("view", {}) }));
	}

	draw(1);
	const root = host.root!;

	assert.equal(root.props.onMotionEnd, true);
	assert.equal(root.props["data-ruvo-motion-end"], 1);
	draw();
	host.emit(root.id, "motionend", { token: 1 });
	draw(2);
	host.emit(root.id, "motionend", { token: 1 });
	host.emit(root.children[0].id, "motionend", { token: 2 });
	host.emit(root.id, "motionend", { token: 2 });
	render(null);
	host.emit(root.id, "motionend", { token: 2 });
	assert.deepEqual(done, [2]);
});
