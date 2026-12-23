// NONOS Operating System (AGPL-3.0-or-later)
//! The order of the idle path, read from the source of the kernel: CPU_SUSPEND entered
//! masked, a refusal remembered, the wake taken behind an ISB, every caller
//! masked going in, and the format known before any state is used.

const ENTER: &str = include_str!("../../../src/arch/aarch64/idle_states/enter.rs");
const PREPARE: &str = include_str!("../../../src/arch/aarch64/idle_states/prepare.rs");
const FORMAT: &str = include_str!("../../../src/arch/aarch64/idle_states/psci_format.rs");
const CALL: &str = include_str!("../../../src/arch/aarch64/idle_states/call.rs");
const IDLE: &str = include_str!("../../../src/arch/idle.rs");
const IDLE_CPU: &str = include_str!("../../../src/arch/cpu/idle_cpu.rs");

fn code(src: &str) -> String {
    let lines = src.lines().map(|l| l.split("//").next().unwrap_or("").trim());
    lines.filter(|l| !l.is_empty()).collect::<Vec<_>>().join("\n")
}

fn after<'a>(src: &'a str, mark: &str) -> &'a str {
    &src[src.find(mark).unwrap_or_else(|| panic!("no `{mark}`")) + mark.len()..]
}

#[test]
fn suspend_is_entered_masked_and_its_wake_taken() {
    let file = code(ENTER);
    let wait = after(&file, "pub fn wait()").split("\nfn enter(").next().unwrap();
    let (before, rest) = wait.split_once("enter(&state)").expect("no entry");
    assert!(!before.contains("daifclr"), "IRQs opened before CPU_SUSPEND");
    let call = code(CALL);
    assert!(
        call.contains("psci::cpu_suspend(") && call.contains("powerdown::enter(cpu, state.param)")
    );
    assert!(!call.contains("daif"), "IRQs opened around the call");
    let enter = after(&file, "\nfn enter(").split("\nfn chosen").next().unwrap();
    assert!(enter.contains("fetch_or(") && !enter.contains("daif"));
    // No state, or one refused: a WFI, entered masked so that a wake which
    // comes before it ends it, and taken only after.
    let (wfi, tail) = rest.split_once("asm!(\"wfi\"").expect("no WFI without a state");
    assert!(!wfi.contains("daif"), "a wake could be taken before the WFI");
    // IRQ and FIQ together: a Group 0 interrupt, and on Apple silicon the
    // timer and IPIs, arrive as FIQs, so both are opened for the wake.
    assert!(after(tail, "}").contains(r#"asm!("msr daifclr, #3", "isb", "msr daifset, #3""#));
    assert_eq!(file.matches("daifclr").count(), 1);
}

#[test]
fn every_caller_waits_masked() {
    let arm = after(IDLE, "#[cfg(target_arch = \"aarch64\")]");
    let arm = arm.split("#[cfg(").next().unwrap();
    assert!(code(arm).contains("crate::arch::aarch64::idle_states::wait();"));
    let cpu = code(after(IDLE_CPU, "#[cfg(target_arch = \"aarch64\")]"));
    let cpu = cpu.split("#[cfg(").next().unwrap();
    let mask = cpu.find("msr daifset, #3").expect("idle_cpu does not mask");
    let wait = cpu.find("idle_states::wait()").expect("idle_cpu does not wait");
    assert!(mask < wait && !cpu.contains("daifclr"), "a parked CPU switches after this, masked");
}

#[test]
fn the_format_is_known_before_any_state_is_used() {
    let prepare = code(after(PREPARE, "pub fn prepare()"));
    assert_eq!(prepare.matches("EXTENDED.call_once").count(), 1);
    let ok = prepare.find("Ok(extended) =>").expect("no Ok arm");
    assert!(prepare.find("EXTENDED.call_once").unwrap() > ok);
    let format = code(FORMAT);
    let version = format.find("(version.major, version.minor) < (0, 2)").expect("no 0.2 floor");
    let features = format.find("cpu_suspend_features()").unwrap();
    assert!(version < features && format.contains("flags & 0b10 != 0"));
    assert!(code(ENTER).contains("let extended = *EXTENDED.get()?;"));
    assert!(code(ENTER).contains("budget_us(), allow(cpu))?;"));
}
