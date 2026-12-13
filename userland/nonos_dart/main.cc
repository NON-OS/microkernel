/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The start of a Dart program for NONOS: the AOT snapshot that gen_snapshot
 * wrote as assembly is linked into the program (its _kDartSnapshotData and
 * _kDartSnapshotText), so nothing is read, mapped or made executable at run
 * time. The isolate is made by the Dart engine API of runtime/engine, main
 * is started as the standalone runtime starts it (_startMainIsolate of
 * dart:isolate, runtime/bin/main_impl.cc) and the messages are handled
 * until the last receive port closes. The exit code is that of dart:io
 * (exitCode, exit), or 255 when the program ends in an error.
 *
 * The VM runs on a thread of its own, as the standalone runtime runs every
 * isolate on a worker: the VM reads the bounds of the stack of its thread
 * with pthread_getattr_np, which musl answers for the main thread by
 * probing with mremap, a call NONOS refuses, and then gives one page.
 */
#include <pthread.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>

#include "bin/process.h"
#include "include/dart_api.h"
#include "include/dart_engine.h"

extern "C" const uint8_t _kDartSnapshotData[];
extern "C" const uint8_t _kDartSnapshotText[];

static const int kErrorExit = 255;
static const size_t kStack = 8 << 20;

struct Start {
	int argc;
	char** argv;
	int code;
};

static bool failed(Dart_Handle h, const char* what) {
	if (!Dart_IsError(h)) return false;
	fprintf(stderr, "dart: %s: %s\n", what, Dart_GetError(h));
	return true;
}

/* argv past the program name, as the List<String> main is given. */
static Dart_Handle arguments(int argc, char** argv) {
	Dart_Handle core = Dart_LookupLibrary(Dart_NewStringFromCString("dart:core"));
	if (Dart_IsError(core)) return core;
	Dart_Handle type = Dart_GetNonNullableType(core, Dart_NewStringFromCString("String"), 0, nullptr);
	if (Dart_IsError(type)) return type;
	Dart_Handle list = Dart_NewListOfTypeFilled(type, Dart_NewStringFromCString(""), argc - 1);
	for (int i = 1; i < argc && !Dart_IsError(list); i++) {
		Dart_Handle set = Dart_ListSetAt(list, i - 1, Dart_NewStringFromCString(argv[i]));
		if (Dart_IsError(set)) return set;
	}
	return list;
}

/* Starts main and handles messages; false when the program ends in an error. */
static bool run(int argc, char** argv) {
	Dart_Handle root = Dart_RootLibrary();
	Dart_Handle main = Dart_GetField(root, Dart_NewStringFromCString("main"));
	if (failed(main, "main")) return false;
	if (!Dart_IsClosure(main)) {
		fprintf(stderr, "dart: the root library has no main\n");
		return false;
	}
	Dart_Handle args[2] = {main, arguments(argc, argv)};
	if (failed(args[1], "arguments")) return false;
	Dart_Handle isolate = Dart_LookupLibrary(Dart_NewStringFromCString("dart:isolate"));
	if (failed(isolate, "dart:isolate")) return false;
	Dart_Handle start = Dart_Invoke(isolate, Dart_NewStringFromCString("_startMainIsolate"), 2, args);
	if (failed(start, "start")) return false;
	return !failed(Dart_RunLoop(), "run");
}

static void* vm(void* arg) {
	Start* start = static_cast<Start*>(arg);
	int argc = start->argc;
	char** argv = start->argv;
	start->code = kErrorExit;
	char* error = nullptr;
	if (!DartEngine_Init(&error)) {
		fprintf(stderr, "dart: the VM did not start: %s\n", error);
		return nullptr;
	}
	DartEngine_SnapshotData snapshot = {};
	snapshot.script_uri = "nonos:/main";
	snapshot.kind = DartEngine_SnapshotKind_AOT;
	snapshot.snapshot_data = _kDartSnapshotData;
	snapshot.snapshot_text = _kDartSnapshotText;
	Dart_Isolate isolate = DartEngine_CreateIsolate(snapshot, &error);
	if (isolate == nullptr) {
		fprintf(stderr, "dart: the isolate did not start: %s\n", error);
		return nullptr;
	}
	DartEngine_AcquireIsolate(isolate);
	Dart_EnterScope();
	bool ok = run(argc, argv);
	Dart_ExitScope();
	DartEngine_ReleaseIsolate();
	DartEngine_Shutdown();
	start->code = ok ? dart::bin::Process::GlobalExitCode() : kErrorExit;
	return nullptr;
}

int main(int argc, char** argv) {
	Start start = {argc, argv, kErrorExit};
	pthread_attr_t attr;
	pthread_t thread;
	if (pthread_attr_init(&attr) != 0 || pthread_attr_setstacksize(&attr, kStack) != 0 ||
	    pthread_create(&thread, &attr, vm, &start) != 0 || pthread_join(thread, nullptr) != 0) {
		fprintf(stderr, "dart: the thread of the VM did not start\n");
		return kErrorExit;
	}
	return start.code;
}
