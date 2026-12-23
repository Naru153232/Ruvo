/** 位置の検査に使う、依頼を記録するだけの測位サービス。 */
package android.location;

import android.os.CancellationSignal;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.Executor;
import java.util.function.Consumer;

/** 測位は行わず、検査が後から応答を返す。 */
public final class LocationManager {
	public static final String NETWORK_PROVIDER = "network";
	public static final String FUSED_PROVIDER = "fused";

	/** 受けた依頼。 */
	public static final class Request {
		public final String provider;
		public final CancellationSignal signal;
		public final Consumer<Location> reply;

		/** 値を覚える。 */
		Request(String provider, CancellationSignal signal, Consumer<Location> reply) {
			this.provider = provider;
			this.signal = signal;
			this.reply = reply;
		}
	}

	public final List<Request> requests = new ArrayList<>();
	public final List<String> providers = new ArrayList<>(List.of("network", "fused"));
	public boolean enabled = true;

	/** 依頼を受けたときに投げる例外。なければ null。 */
	public RuntimeException failure;

	/** 端末の位置の設定を返す。 */
	public boolean isLocationEnabled() {
		return enabled;
	}

	/** 測位元が使えるかを返す。 */
	public boolean isProviderEnabled(String provider) {
		return providers.contains(provider);
	}

	/** 依頼を記録する。 */
	public void getCurrentLocation(
			String provider,
			CancellationSignal signal,
			Executor executor,
			Consumer<Location> reply) {
		if (failure != null) {
			throw failure;
		}

		requests.add(new Request(provider, signal, reply));
	}
}
