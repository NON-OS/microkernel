// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
// SPDX-License-Identifier: AGPL-3.0-or-later
//
// The C++ half of the host proof, standing in for the LLVM inside rustc:
// libc++ strings and a thrown and caught exception, called from a thread
// Rust std started, so libc++, libc++abi and libunwind run on that thread.

#include <stdexcept>
#include <string>

extern "C" int proof_cxx(int n)
{
	std::string s;
	for (int i = 0; i < n; i++) s += "ab";
	try {
		if (s.size() == static_cast<std::string::size_type>(2 * n)) throw std::runtime_error(s);
	} catch (const std::runtime_error &e) {
		return static_cast<int>(std::string(e.what()).size());
	}
	return -1;
}
