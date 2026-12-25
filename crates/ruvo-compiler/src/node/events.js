// Node.js の events のうち、npm の部品が使う範囲を用意する。
"use strict";

// 名前ごとの受け取り手を持つ。
function EventEmitter() {
	this._events = this._events || Object.create(null);
}

var proto = EventEmitter.prototype;

// 名前の受け取り手の一覧を返す。継承先が初期化を呼ばなくても使える。
function listOf(emitter, name) {
	var events = emitter._events || (emitter._events = Object.create(null));

	return events[name] || (events[name] = []);
}

// 受け取り手を足す。
proto.on = proto.addListener = function (name, listener) {
	listOf(this, name).push(listener);
	return this;
};

// 先頭に受け取り手を足す。
proto.prependListener = function (name, listener) {
	listOf(this, name).unshift(listener);
	return this;
};

// 一度だけ呼ぶ受け取り手を足す。
proto.once = function (name, listener) {
	var self = this;

	function wrapper() {
		self.removeListener(name, wrapper);
		listener.apply(self, arguments);
	}

	wrapper.listener = listener;
	return this.on(name, wrapper);
};

// 受け取り手を一つ外す。
proto.off = proto.removeListener = function (name, listener) {
	var list = listOf(this, name);

	for (var i = list.length - 1; i >= 0; i--) {
		if (list[i] === listener || list[i].listener === listener) {
			list.splice(i, 1);
			break;
		}
	}

	return this;
};

// 名前を指定しなければ、すべての受け取り手を外す。
proto.removeAllListeners = function (name) {
	if (name === undefined) {
		this._events = Object.create(null);
	} else if (this._events) {
		delete this._events[name];
	}

	return this;
};

// 受け取り手を順に呼ぶ。受け手のいない error は例外にする。
proto.emit = function (name) {
	var list = listOf(this, name).slice();
	var args = Array.prototype.slice.call(arguments, 1);

	if (name === "error" && list.length === 0) {
		throw args[0] instanceof Error ? args[0] : new Error("Unhandled error event");
	}

	for (var i = 0; i < list.length; i++) {
		list[i].apply(this, args);
	}

	return list.length > 0;
};

// 登録された受け取り手の写しを返す。
proto.listeners = function (name) {
	return listOf(this, name).map(function (item) {
		return item.listener || item;
	});
};

// 受け取り手の数を返す。
proto.listenerCount = function (name) {
	return listOf(this, name).length;
};

// 上限の警告は出さないので、指定は受け付けるだけにする。
proto.setMaxListeners = function () {
	return this;
};

EventEmitter.EventEmitter = EventEmitter;
module.exports = EventEmitter;
