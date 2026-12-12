// NONOS Operating System (AGPL-3.0-or-later)
//! The kernel files that register the tools of a development image.

/// The tools a development image adds: the development tools and the test
/// programs of the language runtimes.
pub(super) fn dev_lists() -> String {
    [
        include_str!("../../../../../src/userspace/tool_capsules/dev_tools.rs"),
        include_str!("../../../../../src/userspace/tool_capsules/lang_tests.rs"),
        include_str!("../../../../../src/userspace/tool_capsules/beam_tests.rs"),
        include_str!("../../../../../src/userspace/tool_capsules/compiled_tests.rs"),
    ]
    .concat()
}
