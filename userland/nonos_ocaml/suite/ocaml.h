/* NONOS Operating System
 * Copyright (C) 2026 NONOS Contributors
 * SPDX-License-Identifier: AGPL-3.0-or-later
 *
 * The OCaml side of the runner: the runtime started once, which runs the
 * top level of every module (the cases only define their functor there),
 * and case I run through the closure ocaml_test.ml registers. Each domain
 * of OCaml 5 has a minor heap of its own in one range the runtime reserves
 * at start for the most domains it allows (domain.c), 128 by default, 2
 * MiB each; NONOS maps every page of a range at once, PROT_NONE as well
 * (src/syscall/microkernel/memory/mmap.rs:49), so the runner asks for at most
 * DOMAINS domains unless OCAMLRUNPARAM says otherwise. Included by
 * runner.c.
 */
#define CAML_NAME_SPACE
#include <caml/alloc.h>
#include <caml/callback.h>
#include <caml/mlvalues.h>

#define DOMAINS "d=16"

/* The count of cases the program holds, or -1 where it does not start. */
static int ocaml_start(char **argv)
{
	if (setenv("OCAMLRUNPARAM", DOMAINS, 0)) return -1;
	caml_startup(argv);
	const value *count = caml_named_value("ocaml_test_count");
	return count && caml_named_value("ocaml_test_run") ? Int_val(*count) : -1;
}

/* The exit code of case I, or -1 when the run raised past ocaml_test.ml. */
static int ocaml_case(int i)
{
	value r = caml_callback_exn(*caml_named_value("ocaml_test_run"), Val_int(i));
	return Is_exception_result(r) ? -1 : Int_val(r);
}
