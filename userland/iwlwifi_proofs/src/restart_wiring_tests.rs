// NONOS Operating System (AGPL-3.0-or-later)
//! The radio module needs the card and the kernel, so the host cannot run
//! it; these read its source for the wiring around the restart rule that
//! restart_policy_tests drives: a first bring-up that failed once the card was
//! laid out rests and restarts, nothing ends the restarts, and the serve loop
//! wakes on its own while one is due.

const FIRST: &str = include_str!("../../capsule_driver_iwlwifi/src/server/radio/bring/first.rs");
const START: &str = include_str!("../../capsule_driver_iwlwifi/src/server/radio/start.rs");
const STATE: &str = include_str!("../../capsule_driver_iwlwifi/src/server/radio/state.rs");
const WAIT: &str = include_str!("../../capsule_driver_iwlwifi/src/server/radio/restart_wait.rs");
const VIEW: &str = include_str!("../../capsule_driver_iwlwifi/src/server/radio/view.rs");
const RUNNER: &str = include_str!("../../capsule_driver_iwlwifi/src/server/runner.rs");

#[test]
fn a_first_bring_up_that_failed_on_a_laid_out_card_restarts() {
    assert!(FIRST.contains(".map_err(|why| Fell::After { rig, addr, why })"));
    assert!(START.contains("Some(Restart { rig, addr, at_ms: 0, restarts: Restarts::NEW })"));
    assert!(START.contains("radio.wait_to_restart(r, f, now_ms());"));
}

#[test]
fn nothing_ends_the_restarts() {
    for (name, text) in [("state", STATE), ("restart_wait", WAIT), ("view", VIEW)] {
        assert!(!text.contains("Spent"), "{name}");
    }
    assert!(WAIT.contains("self.state = State::Restarting(r);"));
}

#[test]
fn the_loop_wakes_while_a_restart_is_due() {
    let run = RUNNER;
    let restarting = run.find("} else if radio.restarting() {").expect("a wake while restarting");
    assert!(run[restarting..]
        .trim_start_matches("} else if radio.restarting() {")
        .trim_start()
        .starts_with("RESTART_TICK_MS"));
}
