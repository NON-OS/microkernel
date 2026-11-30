#![feature(sync_poison_mod)]
#![feature(cfg_select)]
#![feature(error_generic_member_access, error_reporter)]
#![feature(f16, f128, float_gamma, float_minimum_maximum, cfg_target_has_reliable_f16_f128)]
#![feature(clone_to_uninit)]
#![feature(normalize_lexically)]
#![feature(path_trailing_sep)]
#![cfg_attr(
    all(target_arch = "arm", any(target_os = "linux", target_os = "android")),
    feature(stdarch_arm_feature_detection)
)]
#![cfg_attr(
    all(target_arch = "aarch64", any(target_os = "linux", target_os = "android")),
    feature(stdarch_aarch64_feature_detection)
)]
#![cfg_attr(
    all(target_arch = "powerpc", target_os = "linux"),
    feature(stdarch_powerpc_feature_detection)
)]
#![cfg_attr(
    all(target_arch = "powerpc64", target_os = "linux"),
    feature(stdarch_powerpc_feature_detection)
)]
#![cfg_attr(all(target_arch = "s390x", target_os = "linux"), feature(s390x_target_feature))]
#![feature(mapped_lock_guards)]
#![feature(mpmc_channel)]
#![feature(oneshot_channel)]
#![feature(once_cell_try)]
#![feature(lock_value_accessors)]
#![feature(reentrant_lock)]
#![feature(std_internals)]
#![feature(sync_nonpoison)]
#![feature(nonpoison_condvar)]
#![feature(nonpoison_mutex)]
#![feature(nonpoison_rwlock)]
#![feature(macro_metavar_expr_concat)]
#![feature(thread_sleep_until)]
#![feature(cfg_target_thread_local)]
#![feature(duration_constants)]
#![feature(time_systemtime_limits)]
#![feature(volatile)]
#![feature(custom_test_frameworks, test)]
#![test_runner(crate::runner)]
#![allow(internal_features, stable_features, unused_features)]

extern crate test;

// The helpers the sync tests reach as crate::common.
#[path = "common/mod.rs"]
#[allow(dead_code)]
mod common;

// libtest's own runner, after the file store answers: init starts this
// capsule before the file service, and every spawned test reads its
// program from the store.
fn runner(tests: &[&test::TestDescAndFn]) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(120);
    while std::fs::metadata("/capsules").is_err() && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(250));
    }
    // Built with panic=unwind: libtest catches each test's panic in this
    // process, as on any unwinding platform, and the tests that unwind or
    // catch a panic themselves run instead of being skipped.
    test::test_main_static(tests);
}

#[path = "ambiguous-hash_map.rs"]
mod ambiguous_hash_map;
#[path = "builtin-clone.rs"]
mod builtin_clone;
#[path = "create_dir_all_bare.rs"]
mod create_dir_all_bare;
#[path = "env.rs"]
mod env;
#[path = "env_modify.rs"]
mod env_modify;
#[path = "eq-multidispatch.rs"]
mod eq_multidispatch;
#[path = "error.rs"]
mod error;
#[path = "floats/mod.rs"]
mod floats;
#[path = "istr.rs"]
mod istr;
#[path = "log-knows-the-names-of-variants-in-std.rs"]
mod log_knows_the_names_of_variants_in_std;
#[path = "minmax-stability-issue-23687.rs"]
mod minmax_stability_issue_23687;
#[path = "num.rs"]
mod num;
#[path = "panic.rs"]
mod panic;
#[path = "path.rs"]
mod path;
#[path = "process_spawning.rs"]
mod process_spawning;
#[path = "run-time-detect.rs"]
mod run_time_detect;
#[path = "seq-compare.rs"]
mod seq_compare;
#[path = "slice-from-array-issue-113238.rs"]
mod slice_from_array_issue_113238;
#[path = "switch-stdout.rs"]
mod switch_stdout;
#[path = "sync/mod.rs"]
mod sync;
#[path = "thread.rs"]
mod thread;
#[path = "thread_local/mod.rs"]
mod thread_local;
#[path = "time.rs"]
mod time;
#[path = "type-name-unsized.rs"]
mod type_name_unsized;
#[path = "volatile-fat-ptr.rs"]
mod volatile_fat_ptr;
#[path = "win_delete_self.rs"]
mod win_delete_self;
#[path = "windows.rs"]
mod windows;
