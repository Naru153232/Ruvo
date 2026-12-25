// Node.js の util のうち、npm の部品がよく使う関数を用意する。
"use strict";

// 古い書き方の継承をつなぐ。
exports.inherits = function (child, parent) {
	child.super_ = parent;
	Object.setPrototypeOf(child.prototype, parent.prototype);
};

// 非推奨の警告は出さず、関数をそのまま返す。
exports.deprecate = function (work) {
	return work;
};

// 最後の引数が (error, value) の関数を Promise を返す関数にする。
exports.promisify = function (work) {
	return function () {
		var self = this;
		var args = Array.prototype.slice.call(arguments);

		return new Promise(function (done, fail) {
			args.push(function (error, value) {
				if (error) {
					fail(error);
				} else {
					done(value);
				}
			});
			work.apply(self, args);
		});
	};
};

// %s、%d、%j を置き換え、残りは空白でつなぐ。
exports.format = function (first) {
	var rest = Array.prototype.slice.call(arguments, 1);
	var text = String(first).replace(/%[sdj]/g, function (mark) {
		if (!rest.length) {
			return mark;
		}

		var value = rest.shift();

		return mark === "%j" ? JSON.stringify(value) : mark === "%d" ? Number(value) : String(value);
	});

	return [text].concat(rest.map(String)).join(" ");
};
