/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 */
#ifndef NONOS_LIBCXX_PRINT_FILESYSTEM_TEST_HELPER_H
#define NONOS_LIBCXX_PRINT_FILESYSTEM_TEST_HELPER_H

#include <cerrno>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <filesystem>
#include <fcntl.h>
#include <string>
#include <string_view>
#include <unistd.h>

// The four upstream print file cases each own one regular file.
class scoped_test_env {
public:
    scoped_test_env() {
        root_ = (std::filesystem::temp_directory_path() / "libcxx-print.XXXXXX").string();
        if (::mkdtemp(root_.data()) == nullptr) fail_setup("mkdtemp", errno);

        std::error_code error;
        std::string canonical;
        try {
            canonical = std::filesystem::canonical(root_, error).string();
        } catch (...) {
            cleanup_or_exit();
            throw;
        }
        if (error) fail_owned("canonical", error.value());
        root_.swap(canonical);
    }

    scoped_test_env(const scoped_test_env&) = delete;
    scoped_test_env& operator=(const scoped_test_env&) = delete;

    ~scoped_test_env() { cleanup_or_exit(); }

    std::string create_file(std::string_view name) {
        if (name != "output.txt" || !file_.empty()) fail_owned("file name", EINVAL);
        auto file = (std::filesystem::path(root_) / name).string();
        file_ = file;
        int fd = ::open(file.c_str(), O_CREAT | O_EXCL | O_RDWR, 0666);
        if (fd < 0) {
            int error = errno;
            file_.clear();
            fail_owned("open", error);
        }
        if (::close(fd) != 0) fail_owned("close", errno);
        return file;
    }

private:
    static void report(const char* operation, int error) {
        std::fprintf(stderr, "libcxx print fixture: %s: %s\n", operation, std::strerror(error));
    }

    [[noreturn]] static void fail_setup(const char* operation, int error) {
        report(operation, error);
        std::fflush(stderr);
        std::_Exit(EXIT_FAILURE);
    }

    [[noreturn]] void fail_owned(const char* operation, int error) {
        cleanup_or_exit();
        fail_setup(operation, error);
    }

    void cleanup_or_exit() {
        bool failed = false;
        if (!file_.empty() && ::unlink(file_.c_str()) != 0) {
            report("unlink", errno);
            failed = true;
        }
        if (!root_.empty() && ::rmdir(root_.c_str()) != 0) {
            report("rmdir", errno);
            failed = true;
        }
        file_.clear();
        root_.clear();
        if (failed) {
            std::fflush(stderr);
            std::_Exit(EXIT_FAILURE);
        }
    }

    std::string root_;
    std::string file_;
};

#endif
