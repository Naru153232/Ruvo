/** 画面の行を文字列に、通信を切断だけ数える代役に置き換え、PDF の取り消しを確かめる。 */
package dev.ruvo.shell;

import java.io.ByteArrayInputStream;
import java.io.File;
import java.io.InputStream;
import java.io.InterruptedIOException;
import java.net.HttpURLConnection;
import java.net.URL;
import java.net.URLStreamHandler;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.CountDownLatch;
import java.util.concurrent.TimeUnit;
import java.util.concurrent.atomic.AtomicInteger;
import java.util.concurrent.atomic.AtomicReference;

/** UI スレッドに見立てた main から、実際の PDF 用の待ち行列に仕事を入れる。 */
final class PdfJobsTest {
	/** 実際の接続はせず、切断回数と実行したスレッドだけを記録する。 */
	private static class Connection extends HttpURLConnection {
		final AtomicInteger stops = new AtomicInteger();
		final CountDownLatch stopped = new CountDownLatch(1);
		volatile Thread thread;

		/** 接続先は持たせない。 */
		Connection() {
			super(null);
		}

		/** 通信を始めてはいけない。 */
		@Override
		public void connect() {
			throw new AssertionError();
		}

		/** プロキシは使わない。 */
		@Override
		public boolean usingProxy() {
			return false;
		}

		/** 接続を閉じた側のスレッドを残す。 */
		@Override
		public void disconnect() {
			thread = Thread.currentThread();
			stops.incrementAndGet();
			stopped.countDown();
		}
	}

	/** 時間の長さで順序を仮定せず、処理が目的の場所に達するのを待つ。 */
	private static void await(CountDownLatch signal) {
		try {
			if (!signal.await(10, TimeUnit.SECONDS)) {
				throw new AssertionError("処理が終了しません");
			}
		} catch (InterruptedException interrupted) {
			throw new AssertionError(interrupted);
		}
	}

	/** 同じ行を続けて再利用しても、待っているのは最後の仕事だけ。 */
	private static void rows(PdfJobs jobs) throws Exception {
		PdfJobs.Rows<String> rows = jobs.new Rows<>();
		CountDownLatch started = new CountDownLatch(1);
		CountDownLatch proceed = new CountDownLatch(1);
		AtomicReference<PdfJobs.Draw> old = new AtomicReference<>();
		AtomicReference<PdfJobs.Draw> latest = new AtomicReference<>();
		AtomicInteger wrong = new AtomicInteger();

		rows.draw("A", draw -> {
			old.set(draw);
			started.countDown();
			await(proceed);
		});
		await(started);

		try {
			for (int i = 0; i < 100; i++) {
				rows.draw("A", draw -> wrong.incrementAndGet());
			}

			rows.draw("B", draw -> wrong.incrementAndGet());
			assert jobs.worker.getQueue().size() == 2;
			assert old.get().cancelled();
			rows.cancel("B");
			assert jobs.worker.getQueue().size() == 1;
			rows.clear();
			assert jobs.worker.getQueue().isEmpty();
			rows.draw("A", latest::set);
		} finally {
			proceed.countDown();
		}

		// 同じ作業スレッドに次の処理を入れて、先に頼んだ描画が終わったことを確認する。
		jobs.worker.submit(() -> {}).get(10, TimeUnit.SECONDS);
		assert wrong.get() == 0;
		assert latest.get() != null;
		assert !rows.finish("A", old.get());
		assert rows.finish("A", latest.get());
		assert !rows.finish("A", latest.get());
	}

	/** 先に依頼した 2 件で通信を止め、待っている古い依頼を除いてから先へ進める。 */
	private static void network(PdfJobs jobs) {
		CountDownLatch started = new CountDownLatch(2);
		CountDownLatch proceed = new CountDownLatch(1);
		CountDownLatch finished = new CountDownLatch(1);
		AtomicInteger wrong = new AtomicInteger();
		List<PdfJobs.Load> waiting = new ArrayList<>();

		for (int i = 0; i < 2; i++) {
			PdfJobs.Load load = jobs.new Load();

			load.start(() -> {
				started.countDown();
				await(proceed);
			});
		}

		await(started);

		try {
			for (int i = 0; i < 50; i++) {
				PdfJobs.Load load = jobs.new Load();

				load.start(wrong::incrementAndGet);
				waiting.add(load);
			}

			waiting.forEach(PdfJobs.Load::cancel);
			jobs.new Load().start(finished::countDown);
		} finally {
			proceed.countDown();
		}

		await(finished);
		assert wrong.get() == 0;
	}

	/** 転送元と転送先は 1 回ずつ閉じる。読み取りを始めた後の切断では UI を待たせない。 */
	private static void cancel(PdfJobs jobs) throws Exception {
		PdfJobs.Load load = jobs.new Load();
		Connection before = new Connection();
		Connection active = new Connection();
		CountDownLatch started = new CountDownLatch(1);
		CountDownLatch stopped = new CountDownLatch(1);
		AtomicReference<Throwable> failure = new AtomicReference<>();

		load.start(() -> {
			try {
				load.attach(before);
				load.detach();
				load.attach(active);
				started.countDown();

				try {
					active.stopped.await(10, TimeUnit.SECONDS);
				} catch (InterruptedException interrupted) {
					await(active.stopped);
				}

				load.check();
				failure.set(new AssertionError("取り消した後も読み取れました"));
			} catch (InterruptedIOException cancelled) {
				// 中止に気付いたので、次の読み取りには進まない。
			} catch (Throwable broken) {
				failure.set(broken);
			} finally {
				load.detach();
				stopped.countDown();
			}
		});

		await(started);
		load.cancel();
		await(stopped);
		assert failure.get() == null : failure.get();
		assert load.cancelled();
		assert before.stops.get() == 1;
		assert active.stops.get() == 1;
		assert active.thread != Thread.currentThread();

		// 転送先の準備中に中止された場合も、登録後の検査で必ず止まる。
		Connection late = new Connection();

		try {
			load.attach(late);
			throw new AssertionError("取り消し済みの接続を開始しました");
		} catch (InterruptedIOException cancelled) {
			load.detach();
		}

		assert late.stops.get() == 1;
	}

	/** 取得元をメモリ上の 2 回の読み取りに置き換え、途中で中止した一時ファイルが消えるか調べる。 */
	private static void files(PdfJobs jobs) throws Exception {
		Path folder = Files.createTempDirectory("pdf-test");

		try {
			for (boolean stop : new boolean[] {false, true}) {
				PdfJobs.Load load = jobs.new Load();
				Connection connection = new Connection() {
					/** 取得が始まったことを知らせる。 */
					@Override
					public int getResponseCode() {
						return 200;
					}

					/** 転送しない。 */
					@Override
					public String getHeaderField(String key) {
						return null;
					}

					/** 1 回目の書き込みを済ませた後で取り消す。 */
					@Override
					public InputStream getInputStream() {
						return new ByteArrayInputStream(new byte[65_537]) {
							/** 最後の 1 バイトを読んだときだけ取り消す。 */
							@Override
							public int read(byte[] part, int offset, int length) {
								int size = super.read(part, offset, length);

								if (stop && size == 1) {
									load.cancel();
								}

								return size;
							}
						};
					}
				};
				URL address = new URL(null, "memory://pdf/source", new URLStreamHandler() {
					/** OS に接続せず、代役を直接渡す。 */
					@Override
					protected HttpURLConnection openConnection(URL url) {
						return connection;
					}
				});

				try {
					File result = load.fetch(address, folder.toFile(), url -> true);

					assert !stop;
					assert result.length() == 65_537;
					PdfJobs.discard(result);
				} catch (PdfJobs.Failure failure) {
					assert stop && load.cancelled();
				}

				await(connection.stopped);
				assert connection.stops.get() == 1;
				assert folder.toFile().list().length == 0;
			}
		} finally {
			Files.delete(folder);
		}
	}

	/** 作業中と待ち行列の両方に取り消しが届くことを調べる。 */
	public static void main(String[] args) throws Exception {
		try (PdfJobs jobs = new PdfJobs()) {
			rows(jobs);
			network(jobs);
			cancel(jobs);
			files(jobs);
		}
	}
}
