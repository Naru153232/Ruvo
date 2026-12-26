// `createForm` の欄とのつなぎ方を確認する。
import assert from "node:assert/strict";
import { test } from "node:test";
import { createForm } from "ruvo/form";

test("field は値と入力を欄につなぎ、setError はエラーを置き換える", () => {
	const form = createForm({ initial: { name: "", age: 3 } });
	const field = form.field("name");

	field.onChangeText("a");
	field.onEndEditing();
	form.setError("name", "使われています");

	assert.equal(form.field("name").value, "a");
	assert.equal(form.field("age").value, "3");
	assert.deepEqual(form.touched, { name: true });
	assert.equal(form.errors.name, "使われています");

	form.setError("name");
	form.setValues({ age: 4 });

	assert.deepEqual(form.errors, {});
	assert.equal(form.values.age, 4);

	form.reset();
	assert.deepEqual(form.touched, {});
});
