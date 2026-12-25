package dev.velix.shell;

/** DeadKeys の確認。失敗は例外で知らせる。 */
public final class DeadKeysTest {
	private static final int ACCENT = '´';

	public static void main(String[] args) {
		DeadKeys keys = new DeadKeys((accent, letter) -> accent == ACCENT && letter == 'e' ? 'é' : 0);

		// 先に押していたキーを離しても、記号は残る。
		check(keys.apply(1, 'a', true), 'a');
		keys.press(ACCENT);
		check(keys.apply(1, 'a', false), 'a');
		check(keys.apply(2, 'e', true), 'é');
		// 押し続けと、離すときも同じ文字になる。
		check(keys.apply(2, 'e', true), 'é');
		// 次のキーには付かない。
		check(keys.apply(3, 'e', true), 'e');
		check(keys.apply(2, 'e', false), 'é');
		check(keys.apply(2, 'e', true), 'e');

		// 組み合わせがない文字はそのまま伝え、記号を使い切る。
		keys.press(ACCENT);
		check(keys.apply(4, 'x', true), 'x');
		check(keys.apply(4, 'x', false), 'x');
		check(keys.apply(2, 'e', true), 'e');
	}

	private static void check(int actual, int expected) {
		if (actual != expected) {
			throw new AssertionError("expected " + (char) expected + " but was " + (char) actual);
		}
	}
}
