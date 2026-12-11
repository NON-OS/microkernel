// NONOS Operating System (AGPL-3.0-or-later)
//! Every tool the terminal offers, and every one the nox index names, is one the image runs.

use crate::help_rows::tool_table;

/*
 * Every tool the terminal offers is one the kernel registers. The kernel
 * list is generated from apps.list, so a service missing there is a name
 * that answers "not installed" in every build. `linux` is the one the kernel
 * runs itself, the Linux personality, so it must be named in the kernel
 * registry instead. A first-party tool is built from this tree, not from
 * apps.list: its service name must be one the kernel first-party list
 * spawns, and the capsule must declare that same service in its manifest.
 */
#[test]
fn every_tool_the_terminal_offers_is_registered() {
    let apps = include_str!("../../../../apps.list");
    let kernel = include_str!("../../../../../src/userspace/tool_capsules/registry.rs");
    let first_party_list =
        include_str!("../../../../../src/userspace/tool_capsules/first_party.rs");
    let dev = include_str!("../../../../../src/userspace/tool_capsules/dev_tools.rs");
    let registered: Vec<&str> = apps
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .filter_map(|l| l.split_whitespace().next())
        .collect();
    let tools = tool_table();
    assert!(!tools.is_empty(), "parsed no tools");
    for (typed, service) in tools {
        let service = String::from_utf8(service).unwrap();
        let typed = String::from_utf8(typed).unwrap();
        if service == "linux" {
            assert!(kernel.contains("b\"tool.linux\""), "the kernel runs no tool.linux");
            continue;
        }
        if dev.contains(&format!("\"tool.{service}\",")) {
            continue;
        }
        if let Some(capsule) = first_party(&service) {
            let first = first_party_list
                .split("fn first_party_tools()")
                .nth(1)
                .expect("a first-party list");
            assert!(
                first.contains(capsule.module),
                "{typed}: the kernel's first-party list spawns no {}",
                capsule.module
            );
            let named = format!("const SERVICE_NAME: &str = \"tool.{service}\";");
            assert!(
                capsule.mirror.contains(&named),
                "{typed}: the kernel names another service than tool.{service}"
            );
            let declared = format!(":tool.{service}\n");
            assert!(
                capsule.make.contains(&declared),
                "{typed}: the manifest declares another service than tool.{service}"
            );
            continue;
        }
        assert!(
            registered.contains(&service.as_str()),
            "{typed} runs tool.{service}, which apps.list does not register"
        );
    }
}

/// Every test tool a development image registers can be typed: a suite the
/// kernel carries but the Terminal does not offer answers "not found", and a
/// booted run of it prints no verdict at all.
#[test]
fn every_tool_a_development_image_registers_is_offered() {
    let dev = include_str!("../../../../../src/userspace/tool_capsules/dev_tools.rs");
    let services: Vec<String> =
        tool_table().into_iter().map(|(_, service)| String::from_utf8(service).unwrap()).collect();
    let names: Vec<&str> = dev
        .lines()
        .filter_map(|l| l.trim().strip_prefix("\"tool."))
        .filter_map(|l| l.strip_suffix("\","))
        .collect();
    assert!(names.len() >= 7, "parsed {names:?}");
    for name in names {
        assert!(services.iter().any(|s| s == name), "the Terminal does not offer {name}");
    }
}

/// The nox index names the tools from the table that runs them, not a fixed
/// line: it once offered sd and tokio-smoke, which the standard image does
/// not carry, and none of the seven tools it does.
#[test]
fn the_nox_index_names_the_tools_the_image_runs() {
    let src = include_str!("../../../../capsule_terminal/src/command/builtin/nox/help.rs");
    assert!(src.contains("tool_list(TOOLS)"), "the row is built from the tool table");
    assert!(!src.contains("tokio-smoke") && !src.contains("sd /"), "no tool the image lacks");
    let owned = tool_table();
    let tools: Vec<(&[u8], &[u8])> =
        owned.iter().map(|(a, b)| (a.as_slice(), b.as_slice())).collect();
    let row = String::from_utf8(crate::tool_list::tool_list(&tools)).unwrap();
    for name in ["grex", "tokei", "csview"] {
        assert!(row.split_whitespace().any(|w| w == name), "{name} missing from {row:?}");
    }
}

/// The kernel module of a first-party tool, its kernel mirror and its Capsule.mk.
struct FirstParty {
    module: &'static str,
    mirror: &'static str,
    make: &'static str,
}

fn first_party(service: &str) -> Option<FirstParty> {
    match service {
        "recon-probe" => Some(FirstParty {
            module: "capsule_recon_probe",
            mirror: include_str!("../../../../../src/userspace/capsule_recon_probe/mod.rs"),
            make: include_str!("../../../../capsule_recon_probe/Capsule.mk"),
        }),
        _ => None,
    }
}
