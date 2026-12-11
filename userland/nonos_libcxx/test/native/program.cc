// What a C++ program reaches the kernel for, each through the NONOS C
// library: streams and files, a thread, an atomic wait (the futex call),
// the clock, and an exception unwound by libunwind. check-native.sh links
// it for either machine; a booted run prints "native 4/4".
#include <atomic>
#include <chrono>
#include <filesystem>
#include <iostream>
#include <stdexcept>
#include <thread>

static int thrown() {
	try {
		throw std::runtime_error("unwound");
	} catch (const std::exception &e) {
		return std::string(e.what()) == "unwound";
	}
	return 0;
}

static int woken() {
	std::atomic<int> flag{0};
	std::thread t([&] { flag.store(1); flag.notify_one(); });
	flag.wait(0);
	t.join();
	return flag.load() == 1;
}

int main() {
	int ok = thrown() + woken();
	ok += std::filesystem::exists(std::filesystem::current_path());
	ok += std::chrono::steady_clock::now().time_since_epoch().count() > 0;
	std::cout << "native " << ok << "/4" << std::endl;
	return ok == 4 ? 0 : 1;
}
