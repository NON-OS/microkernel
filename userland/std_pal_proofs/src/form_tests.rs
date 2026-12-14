// NONOS Operating System (AGPL-3.0-or-later)
//! The form std asks MkProcSpawn in for a program with no certificate
//! (process/nonos/form.rs): a rooted process asks the tool form, with or
//! without LocalSign; not rooted, the local or copy form; a MkFileRoot error
//! is the answer, with no form chosen; without IPC MkFileRoot is never
//! asked. The word carries bit 9 for the tool form alone, and MkProcSpawn is
//! asked once: each refusal comes back as the kernel answered it.

use crate::form::{ask, unsigned, word, Form, TOOL_FORM};
use std::cell::Cell;

const ERANGE: i64 = -34;

/// The form chosen, with how often MkFileRoot and MkCapCheck of LocalSign
/// were asked.
fn choose(ipc: bool, root: i64, local_sign: bool) -> (Result<Form, i64>, u32, u32) {
    let (roots, signs) = (Cell::new(0), Cell::new(0));
    let form = unsigned(
        || ipc,
        || {
            roots.set(roots.get() + 1);
            root
        },
        || {
            signs.set(signs.get() + 1);
            local_sign
        },
    );
    (form, roots.get(), signs.get())
}

#[test]
fn a_rooted_process_asks_the_tool_form() {
    for local_sign in [false, true] {
        let (form, roots, _) = choose(true, ERANGE, local_sign);
        assert_eq!(form, Ok(Form::Tool), "LocalSign {local_sign}");
        assert_eq!(roots, 1);
    }
}

#[test]
fn a_process_not_rooted_asks_the_local_or_copy_form() {
    assert_eq!(choose(true, 0, true).0, Ok(Form::Local));
    assert_eq!(choose(true, 0, false).0, Ok(Form::Copy));
}

#[test]
fn without_ipc_mk_file_root_is_never_asked() {
    for local_sign in [false, true] {
        let (form, roots, _) = choose(false, ERANGE, local_sign);
        assert_ne!(form, Ok(Form::Tool));
        assert_eq!(roots, 0, "MkFileRoot asked without IPC");
    }
}

#[test]
fn a_mk_file_root_error_is_the_answer() {
    // EPERM, ESRCH, EFAULT as the kernel answers them; a length, which no
    // root has in an empty buffer, is EIO.
    for (answer, want) in [(-1, -1), (-3, -3), (-14, -14), (12, -5)] {
        let (form, _, signs) = choose(true, answer, true);
        assert_eq!(form, Err(want), "MkFileRoot answered {answer}");
        assert_eq!(signs, 0, "a form chosen after MkFileRoot answered {answer}");
    }
}

#[test]
fn the_tool_form_alone_sets_bit_9() {
    assert_eq!(TOOL_FORM, 1 << 9);
    for routes in [0, 0x12, 0x33] {
        assert_eq!(word(routes, true), routes | TOOL_FORM);
        assert_eq!(word(routes, false), routes);
    }
}

#[test]
fn a_refusal_is_answered_as_the_kernel_answers_it_and_never_asked_again() {
    // EPERM (every build until unit 8), EAGAIN, EACCES, EINVAL.
    for answer in [-1, -11, -13, -22] {
        let asked = Cell::new(Vec::new());
        let got = ask(word(0x12, true), |w| {
            let mut a = asked.take();
            a.push(w);
            asked.set(a);
            answer
        });
        assert_eq!(got, Err(answer));
        assert_eq!(asked.take(), [0x12 | TOOL_FORM], "the kernel answered {answer}");
    }
}

#[test]
fn a_started_child_is_its_pid() {
    let mut words = Vec::new();
    let got = ask(word(0x01, true), |w| {
        words.push(w);
        600
    });
    assert_eq!((got, words), (Ok(600), vec![0x01 | TOOL_FORM]));
}

#[test]
fn spawn_asks_in_the_form_program_read_chose() {
    let spawn = include_str!("../../../toolchain/nonos-std/sys/process/nonos/spawn.rs");
    let program = include_str!("../../../toolchain/nonos-std/sys/process/nonos/program.rs");
    assert!(spawn.contains("let pid = form::ask(form::word(route, tool), |word| {"));
    assert!(program.contains("tool: form == Form::Tool })"));
    assert!(program.contains("Form::Tool => (file_root(), none(), caps()),"));
}
