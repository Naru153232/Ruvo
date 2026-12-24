// アプリの C++ の関数と、Rust の受け口 (src/native.rs) をつなぐ C の関数。
//
// 関数は画面とは別の一つのスレッドで、届いた順に動かす。共有ライブラリは終了まで閉じないので、
// スレッドと待ち行列は解放しない。引数と戻り値は記録しない。
#include "velix.h"

#include <atomic>
#include <condition_variable>
#include <deque>
#include <functional>
#include <mutex>
#include <thread>

#if defined(_WIN32)
#define VELIX_API extern "C" __declspec(dllexport)
#else
#define VELIX_API extern "C" __attribute__((visibility("default")))
#endif

using velix::Json;
using velix::detail::Arguments;
using velix::detail::Unit;

using Done = void (*)(std::uint64_t id, int status, const char* data);
using Event = void (*)(const char* module, const char* name, const char* data);

/// src/native.rs の failure と合わせる、返事を作れなかった理由。
constexpr int UNAVAILABLE = 1;
constexpr int INVALID = 3;

/// 届いた順に一つずつ動かすスレッド。
class Worker {
public:
	Worker() {
		std::thread([this] { run(); }).detach();
	}

	void push(std::function<void()> work) {
		{
			std::lock_guard<std::mutex> guard(lock_);

			queue_.push_back(std::move(work));
		}

		ready_.notify_one();
	}

private:
	std::mutex lock_;
	std::condition_variable ready_;
	std::deque<std::function<void()>> queue_;

	void run() {
		while (true) {
			std::function<void()> work;

			{
				std::unique_lock<std::mutex> guard(lock_);

				ready_.wait(guard, [this] { return !queue_.empty(); });
				work = std::move(queue_.front());
				queue_.pop_front();
			}

			work();
		}
	}
};

static std::atomic<Event> listener{nullptr};

static const std::vector<Unit>& all_units() {
	static const std::vector<Unit>* units = new std::vector<Unit>(velix::detail::units());

	return *units;
}

static Worker& worker() {
	static Worker* shared = new Worker();

	return *shared;
}

/// 関数を呼び、戻り値か例外の説明を JSON にする。
static std::string call(Json (*function)(const Arguments&), const Json& args) {
	std::string reason;

	try {
		return Json::object({{"value", function(Arguments(args))}}).dump();
	} catch (const std::exception& failure) {
		reason = failure.what();
	} catch (...) {
		reason = "C++ の関数が失敗しました";
	}

	return Json::object({{"error", reason}}).dump();
}

void velix::detail::send(const char* unit, const std::string& name, const Json& value) {
	if (unit == nullptr) {
		throw std::invalid_argument("velix::emit に、TS が import したファイルの名前を渡してください");
	}

	const Event event = listener.load();

	if (event != nullptr) {
		event((std::string("app_") + unit).c_str(), name.c_str(), value.dump().c_str());
	}
}

/// 使える機能の名前を JSON の配列で返す。解放しない。
VELIX_API const char* velix_native_modules() {
	static const std::string* names = [] {
		Json list = Json::array();

		for (const auto& unit : all_units()) {
			list.push(unit.module);
		}

		return new std::string(list.dump());
	}();

	return names->c_str();
}

/// 依頼を一つ始める。文字列は戻る前に複製し、結果は必ず別のスレッドから返す。
VELIX_API void velix_native_start(
	std::uint64_t id, const char* module, const char* method, const char* args, Done done
) {
	worker().push([id, done, module = std::string(module), method = std::string(method),
		args = std::string(args)] {
		for (const auto& unit : all_units()) {
			const auto found = unit.functions.find(method);

			if (unit.module != module || found == unit.functions.end()) {
				continue;
			}

			Json values;

			try {
				values = Json::parse(args);
			} catch (const std::exception&) {
				done(id, INVALID, nullptr);
				return;
			}

			done(id, 0, call(found->second, values).c_str());
			return;
		}

		done(id, UNAVAILABLE, nullptr);
	});
}

/// 続けて届く値の渡し先を決める。
VELIX_API void velix_native_listen(Event event) {
	listener.store(event);
}
