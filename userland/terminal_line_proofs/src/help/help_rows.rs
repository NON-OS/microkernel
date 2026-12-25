// NONOS Operating System (AGPL-3.0-or-later)
/*
 * The rows `help` prints, rendered by the terminal's own layout code from
 * its own tables, so the tests read what a user sees.
 */

/*
 * The tool table, read from the file that runs the tools: that file spawns
 * processes, so it is parsed rather than compiled here.
 */
pub fn tool_table() -> Vec<(Vec<u8>, Vec<u8>)> {
    let src = include_str!("../../../capsule_terminal/src/command/builtin/tool.rs");
    let mut out = Vec::new();
    for line in src.lines() {
        let Some(rest) = line.trim().strip_prefix("(b\"") else { continue };
        let Some((typed, rest)) = rest.split_once("\", b\"") else { continue };
        let Some((service, _)) = rest.split_once('"') else { continue };
        out.push((typed.as_bytes().to_vec(), service.as_bytes().to_vec()));
    }
    out
}

/*
 * Every table of rows `help` prints, each laid out by the function the
 * terminal lays it out with, as (the table's name, its rows): the commands
 * in the order help lists them, the tools as their one row before the
 * screen breaks it, the deeper pages, and the keys and shell pages.
 */
pub fn help_tables() -> Vec<(&'static str, Vec<String>)> {
    use crate::help_layout::*;
    use crate::help_lines::{line_of, LINE_PAD};
    let render = |rows: &[(&[u8], &[u8])], pad| -> Vec<String> {
        rows.iter().map(|(n, t)| String::from_utf8(plain_row(n, t, pad)).unwrap()).collect()
    };
    let listed: Vec<(&[u8], &[u8])> = GROUPS
        .iter()
        .flat_map(|(_, names)| names.split(|&b| b == b' ').filter(|n| !n.is_empty()))
        .map(|n| (n, line_of(n).unwrap_or_default()))
        .collect();
    let owned = tool_table();
    let tools: Vec<(&[u8], &[u8])> =
        owned.iter().map(|(a, b)| (a.as_slice(), b.as_slice())).collect();
    let list = crate::tool_list::tool_list(&tools);
    vec![
        ("lines", render(&listed, LINE_PAD)),
        ("tools", vec![format!("  {}", String::from_utf8(list).unwrap())]),
        ("deeper", render(DEEPER, DEEPER_PAD)),
        ("keys", render(&crate::help_pages::KEYS, PAGE_PAD)),
        ("shell", render(&crate::help_pages::SHELL, PAGE_PAD)),
    ]
}

/// What bare `help` prints, line by line, before the screen breaks the
/// tools row: the intro, then each group's name and its rows, the tools,
/// the deeper pages, and how to read back.
pub fn bare_help() -> Vec<String> {
    use crate::help_layout::{GROUPS, INTRO};
    let tables = help_tables();
    let table = |name: &str| tables.iter().find(|(n, _)| *n == name).unwrap().1.clone();
    let mut rows: Vec<String> =
        INTRO.iter().map(|l| String::from_utf8(l.to_vec()).unwrap()).collect();
    let mut lines = table("lines").into_iter();
    for (group, names) in GROUPS {
        rows.push(String::from_utf8(group.to_vec()).unwrap());
        let n = names.split(|&b| b == b' ').filter(|n| !n.is_empty()).count();
        rows.extend(lines.by_ref().take(n));
    }
    rows.push("tools".into());
    rows.extend(table("tools"));
    rows.extend(table("deeper"));
    rows.push(String::from_utf8(crate::help_layout::OUTRO.to_vec()).unwrap());
    rows
}

pub fn help_rows() -> Vec<String> {
    let mut rows = bare_help();
    for (name, table) in help_tables() {
        if name == "keys" || name == "shell" {
            rows.extend(table);
        }
    }
    rows
}
