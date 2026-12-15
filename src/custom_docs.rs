//! `<cli> __docs`: adds the commands the generator cannot see to
//! `reference.md`.
//!
//! The generator renders `reference.md` from the OpenAPI specs alone. It never
//! sees `custom.rs`, and it does not describe the framework's built-in
//! commands (`auth`, `profiles`, `completion`, `man`). This command walks the
//! compiled command tree, where both exist, and merges them into the
//! generated command list: each one lands under its group in the same format
//! as the spec commands, and the table of contents is rebuilt to match. A
//! custom command that replaces a spec command replaces its entry.
//!
//! Everything it adds is wrapped in invisible marker comments so the next run
//! can remove it first, which keeps the command idempotent. The generated
//! `ci.yml` runs it after every build. Like `man`, it is intercepted before
//! clap parses, so it never shows up in `--help`.

use clap::{Arg, Command};
use std::collections::BTreeMap;
use std::path::Path;

const COMMAND: &str = "__docs";
const START: &str = "<!-- fern:cli:start -->\n";
const END: &str = "<!-- fern:cli:end -->\n\n";
const GLOBAL_FLAGS: &str = "---\n\n## Global flags";
const COMMANDS_HEADING: &str = "## Commands\n\n";

pub(crate) fn wants_docs(args: &[String]) -> bool {
    crate::early_intercept::first_positional_is(args, COMMAND)
}

/// The directory holding `reference.md`: `<cli> __docs [DIR]`, defaulting to
/// the current directory.
pub(crate) fn target_dir(args: &[String]) -> std::path::PathBuf {
    crate::early_intercept::nth_positional(args, 1)
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::path::PathBuf::from("."))
}

struct CommandDoc {
    segments: Vec<String>,
    about: Option<String>,
    long_about: Option<String>,
    flags: Vec<FlagDoc>,
}

struct FlagDoc {
    flag: String,
    value: String,
    required: bool,
    help: String,
}

/// Merges the commands in `registrations` into `dir/reference.md`. Each
/// registration is a parent path plus the command definition registered
/// there; every visible leaf of the definition is documented from the final
/// tree `cli`, so aliases, `hide` and overrides are already applied.
/// `replaced` are the paths whose spec subtree was swapped out at runtime
/// (a custom command registered over a spec command or group); their spec
/// sections are dropped before merging.
pub(crate) fn write(
    cli: &Command,
    bin_name: &str,
    registrations: &[(Vec<String>, Command)],
    replaced: &[Vec<String>],
    dir: &Path,
    out: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let path = dir.join("reference.md");
    let Ok(content) = std::fs::read_to_string(&path) else {
        return writeln!(out, "Skipped reference.md: not found");
    };
    let docs = collect(cli, registrations);
    match merge(&content, bin_name, &docs, replaced) {
        Some(updated) if updated != content => {
            std::fs::write(&path, updated)?;
            writeln!(out, "Updated reference.md")
        }
        Some(_) => writeln!(out, "reference.md is up to date"),
        None => writeln!(out, "Skipped reference.md: no `## Global flags` section"),
    }
}

fn collect(cli: &Command, registrations: &[(Vec<String>, Command)]) -> Vec<CommandDoc> {
    let mut docs = BTreeMap::new();
    for (parent, definition) in registrations {
        let mut leaves = Vec::new();
        leaf_paths(definition, parent.clone(), &mut leaves);
        for segments in leaves {
            if let Some(node) = find_visible(cli, &segments) {
                docs.insert(segments.clone(), describe_command(node, segments));
            }
        }
    }
    docs.into_values().collect()
}

fn leaf_paths(cmd: &Command, mut prefix: Vec<String>, out: &mut Vec<Vec<String>>) {
    if cmd.is_hide_set() {
        return;
    }
    prefix.push(cmd.get_name().to_string());
    if cmd.has_subcommands() {
        for sub in cmd.get_subcommands() {
            leaf_paths(sub, prefix.clone(), out);
        }
    } else {
        out.push(prefix);
    }
}

fn find_visible<'a>(cli: &'a Command, segments: &[String]) -> Option<&'a Command> {
    let mut node = cli;
    for segment in segments {
        node = node.find_subcommand(segment)?;
        if node.is_hide_set() {
            return None;
        }
    }
    (!node.has_subcommands()).then_some(node)
}

fn describe_command(cmd: &Command, segments: Vec<String>) -> CommandDoc {
    let about = cmd.get_about().map(|s| s.to_string());
    let long_about = cmd
        .get_long_about()
        .map(|s| s.to_string())
        .filter(|long| Some(long.trim()) != about.as_deref().map(str::trim));
    let flags = cmd
        .get_arguments()
        .filter(|arg| !arg.is_hide_set() && !arg.is_global_set())
        .filter(|arg| !matches!(arg.get_id().as_str(), "help" | "version"))
        .map(describe_arg)
        .collect();
    CommandDoc {
        segments,
        about,
        long_about,
        flags,
    }
}

fn describe_arg(arg: &Arg) -> FlagDoc {
    let value_name = || {
        arg.get_value_names()
            .map(|names| {
                names
                    .iter()
                    .map(|n| n.to_string())
                    .collect::<Vec<_>>()
                    .join(" ")
            })
            .unwrap_or_else(|| arg.get_id().as_str().to_string())
    };
    let flag = match (arg.get_short(), arg.get_long()) {
        (Some(short), Some(long)) => format!("-{short}, --{long}"),
        (None, Some(long)) => format!("--{long}"),
        (Some(short), None) => format!("-{short}"),
        (None, None) => format!("<{}>", value_name()),
    };
    let value = if arg.get_action().takes_values() {
        value_name()
    } else {
        "bool".to_string()
    };
    FlagDoc {
        flag,
        value,
        required: arg.is_required_set(),
        help: arg.get_help().map(|h| h.to_string()).unwrap_or_default(),
    }
}

/// Description and flags table, in the layout `emitReference.ts` uses for
/// spec commands. Ends with a blank line.
fn render_body(doc: &CommandDoc) -> String {
    let mut body = String::new();
    if let Some(text) = doc.long_about.as_deref().or(doc.about.as_deref()) {
        body.push_str(text.trim());
        body.push_str("\n\n");
    }
    if !doc.flags.is_empty() {
        body.push_str("| Flag | Type | Required | Description |\n");
        body.push_str("|------|------|----------|-------------|\n");
        for flag in &doc.flags {
            body.push_str(&format!(
                "| `{}` | `{}` | {} | {} |\n",
                flag.flag,
                flag.value,
                if flag.required { "Yes" } else { "No" },
                crate::text::collapse_whitespace(&flag.help).replace('|', "\\|")
            ));
        }
        body.push('\n');
    }
    body
}

/// Removes everything a previous run added, merges `docs` into the command
/// list and rebuilds the table of contents. `None` when the file does not
/// have the generator's layout.
fn merge(
    content: &str,
    bin: &str,
    docs: &[CommandDoc],
    replaced: &[Vec<String>],
) -> Option<String> {
    let mut text = strip(content);
    text.find(GLOBAL_FLAGS)?;
    for path in replaced {
        text = drop_sections_under(text, bin, &path.join(" "));
    }

    // One group per section, in section order, so a section created here
    // always lands after the ones created before it.
    let mut groups: BTreeMap<(String, String), Vec<&CommandDoc>> = BTreeMap::new();
    for doc in docs {
        let section = section_name(doc);
        groups
            .entry((section.to_lowercase(), section))
            .or_default()
            .push(doc);
    }
    for ((_, section), docs) in groups {
        text = merge_section(text, bin, &section, &docs);
    }
    Some(rebuild_toc(&text, bin))
}

/// Removes the spec sections for `root` and everything below it: a custom
/// command registered at `root` replaces that whole subtree at runtime.
fn drop_sections_under(mut text: String, bin: &str, root: &str) -> String {
    let needle = format!("\n---\n\n### `{bin} ");
    let nested = format!("{root} ");
    let mut from = 0;
    while let Some(found) = text[from..].find(&needle) {
        let start = from + found + 1;
        let name_start = start + needle.len() - 1;
        let name_end = text[name_start..]
            .find('`')
            .map_or(text.len(), |i| name_start + i);
        let name = &text[name_start..name_end];
        if name == root || name.starts_with(&nested) {
            let end = section_end(&text, bin, start);
            text.replace_range(start..end, "");
            from = start.saturating_sub(1);
        } else {
            from = start;
        }
    }
    text
}

fn strip(content: &str) -> String {
    let mut text = content.to_string();
    while let Some(start) = text.find(START) {
        let Some(len) = text[start..].find(END) else {
            break;
        };
        text.replace_range(start..start + len + END.len(), "");
    }
    text
}

/// Spec commands sit in a section per group (`<bin> pets`); a top-level
/// command gets a section of its own.
fn section_name(doc: &CommandDoc) -> String {
    match doc.segments.split_last() {
        Some((leaf, [])) => leaf.clone(),
        Some((_, group)) => group.join(" "),
        None => String::new(),
    }
}

fn is_top_level(doc: &CommandDoc) -> bool {
    doc.segments.len() == 1
}

fn merge_section(mut text: String, bin: &str, section: &str, docs: &[&CommandDoc]) -> String {
    let existing = section_start(&text, bin, section);
    if let [doc] = docs {
        if is_top_level(doc) {
            let body = format!("---\n\n### `{bin} {section}`\n\n{}", render_body(doc));
            let at = match existing {
                Some(start) => {
                    let end = section_end(&text, bin, start);
                    text.replace_range(start..end, "");
                    start
                }
                None => new_section_position(&text, bin, section),
            };
            text.insert_str(at, &wrap(&text, &body));
            return text;
        }
    }
    match existing {
        Some(_) => {
            for doc in docs {
                text = merge_entry(text, bin, section, doc);
            }
            text
        }
        None => {
            let mut body = format!("---\n\n### `{bin} {section}`\n\n");
            for doc in docs {
                body.push_str(&entry(bin, doc));
            }
            let at = new_section_position(&text, bin, section);
            text.insert_str(at, &wrap(&text, &body));
            text
        }
    }
}

fn entry(bin: &str, doc: &CommandDoc) -> String {
    format!(
        "#### `{bin} {}`\n\n{}",
        doc.segments.join(" "),
        render_body(doc)
    )
}

/// Wraps `body` in the markers; the first section of a file that has no
/// command list also brings the `## Commands` heading.
fn wrap(text: &str, body: &str) -> String {
    let heading = if text.contains(COMMANDS_HEADING) || !body.starts_with("---") {
        ""
    } else {
        "## Commands\n\n\n"
    };
    format!("{START}{heading}{body}{END}")
}

fn merge_entry(mut text: String, bin: &str, section: &str, doc: &CommandDoc) -> String {
    let Some(start) = section_start(&text, bin, section) else {
        return text;
    };
    let end = section_end(&text, bin, start);
    let path = doc.segments.join(" ");
    let headings = entry_headings(&text, bin, start, end);
    // The generator sorts with `localeCompare`, so look for the entry being
    // replaced before choosing an insertion point by this file's order.
    let at = match headings.iter().position(|(_, heading)| *heading == path) {
        Some(index) => {
            let position = headings[index].0;
            let entry_end = headings
                .get(index + 1)
                .map_or(end, |(next, _)| back_over_start(&text, *next));
            text.replace_range(position..entry_end, "");
            position
        }
        None => headings
            .iter()
            .find(|(_, heading)| heading.to_lowercase() > path.to_lowercase())
            .map_or(end, |(position, _)| back_over_start(&text, *position)),
    };
    let wrapped = format!("{START}{}{END}", entry(bin, doc));
    text.insert_str(at, &wrapped);
    text
}

/// `(position, path)` of each `#### \`<bin> <path>\`` heading in `[start, end)`.
fn entry_headings(text: &str, bin: &str, start: usize, end: usize) -> Vec<(usize, String)> {
    let needle = format!("\n#### `{bin} ");
    let mut headings = Vec::new();
    let mut from = start;
    while let Some(found) = text[from..end].find(&needle) {
        let position = from + found + 1;
        let path_start = position + needle.len() - 1;
        let path_end = text[path_start..end]
            .find('`')
            .map_or(end, |i| path_start + i);
        headings.push((position, text[path_start..path_end].to_string()));
        from = position;
    }
    headings
}

fn section_start(text: &str, bin: &str, section: &str) -> Option<usize> {
    text.find(&format!("\n---\n\n### `{bin} {section}`\n"))
        .map(|i| i + 1)
}

/// Where the section starting at `start` ends: the next section, or the
/// global flags. Text this run inserted after the section stays outside it.
fn section_end(text: &str, bin: &str, start: usize) -> usize {
    let next_section = text[start + 1..]
        .find(&format!("\n---\n\n### `{bin} "))
        .map(|i| start + 1 + i + 1);
    let global = text.find(GLOBAL_FLAGS).unwrap_or(text.len());
    let end = next_section.map_or(global, |next| next.min(global));
    back_over_start(text, end)
}

fn new_section_position(text: &str, bin: &str, section: &str) -> usize {
    let needle = format!("\n---\n\n### `{bin} ");
    let global = text.find(GLOBAL_FLAGS).unwrap_or(text.len());
    let mut from = 0;
    while let Some(found) = text[from..global].find(&needle) {
        let position = from + found + 1;
        let name_start = position + needle.len() - 1;
        let name_end = text[name_start..]
            .find('`')
            .map_or(text.len(), |i| name_start + i);
        if text[name_start..name_end].to_lowercase() > section.to_lowercase() {
            return back_over_start(text, position);
        }
        from = position;
    }
    back_over_start(text, global)
}

fn back_over_start(text: &str, position: usize) -> usize {
    if text[..position].ends_with(START) {
        position - START.len()
    } else {
        position
    }
}

/// Rewrites the bullet list under `## Commands` from the section headings,
/// the way `emitReference.ts` renders it.
fn rebuild_toc(text: &str, bin: &str) -> String {
    let Some(heading) = text.find(COMMANDS_HEADING) else {
        return text.to_string();
    };
    let list_start = heading + COMMANDS_HEADING.len();
    let mut list_end = list_start;
    while text[list_end..].starts_with("- [") {
        list_end += text[list_end..]
            .find('\n')
            .map_or(text.len() - list_end, |i| i + 1);
    }
    let prefix = format!("### `{bin} ");
    let toc: String = text
        .lines()
        .filter(|line| line.starts_with(&prefix))
        .filter_map(|line| line["### `".len()..].split('`').next())
        .map(|name| {
            let anchor = name
                .split_whitespace()
                .collect::<Vec<_>>()
                .join("-")
                .to_lowercase();
            format!("- [`{name}`](#{anchor})\n")
        })
        .collect();
    let mut rebuilt = text.to_string();
    rebuilt.replace_range(list_start..list_end, &toc);
    rebuilt
}

#[cfg(test)]
mod tests {
    use super::*;

    const REFERENCE: &str =
        "# Acme Reference\n\nFull command reference for `acme`.\n\n## Commands\n\n\
        - [`acme pets`](#acme-pets)\n- [`acme users`](#acme-users)\n\n\
        ---\n\n### `acme pets`\n\n#### `acme pets get`\n\nGet a pet\n\n`GET /pets/{id}`\n\n\
        #### `acme pets list`\n\nList pets\n\n`GET /pets`\n\n\
        ---\n\n### `acme users`\n\n#### `acme users get`\n\n`GET /users/{id}`\n\n\
        ---\n\n## Global flags\n\nThese flags are available on every command:\n";

    fn tree() -> Command {
        Command::new("acme")
            .subcommand(
                Command::new("pets")
                    .subcommand(Command::new("get"))
                    .subcommand(Command::new("list").about("List pets, newest first"))
                    .subcommand(
                        Command::new("find")
                            .about("Find pets by name")
                            .arg(Arg::new("name").required(true).help("Pet name"))
                            .arg(
                                Arg::new("tag")
                                    .long("tag")
                                    .short('t')
                                    .value_name("TAG")
                                    .help("Tag | label"),
                            ),
                    ),
            )
            .subcommand(Command::new("users").subcommand(Command::new("get")))
            .subcommand(
                Command::new("adopt")
                    .about("Adopt a pet")
                    .long_about("Adopt a pet. Creates the adoption record and prints it.")
                    .arg(Arg::new("dry").long("dry").action(clap::ArgAction::SetTrue)),
            )
            .subcommand(Command::new("auth").subcommand(Command::new("login").about("Log in")))
            .subcommand(Command::new("secret").hide(true))
    }

    fn registrations() -> Vec<(Vec<String>, Command)> {
        vec![
            (vec![], Command::new("adopt")),
            (vec!["pets".into()], Command::new("find")),
            (vec!["pets".into()], Command::new("list")),
            (vec![], Command::new("secret")),
            (
                vec![],
                Command::new("auth").subcommand(Command::new("login")),
            ),
        ]
    }

    fn merged() -> String {
        merge(REFERENCE, "acme", &collect(&tree(), &registrations()), &[]).unwrap()
    }

    #[test]
    fn wants_docs_only_at_subcommand_position() {
        let args = |s: &[&str]| s.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        assert!(wants_docs(&args(&["acme", "__docs"])));
        assert!(!wants_docs(&args(&["acme", "pets", "__docs"])));
    }

    #[test]
    fn merges_commands_into_the_command_list() {
        let text = merged();
        assert!(text.contains(
            "## Commands\n\n- [`acme adopt`](#acme-adopt)\n- [`acme auth`](#acme-auth)\n\
             - [`acme pets`](#acme-pets)\n- [`acme users`](#acme-users)\n\n"
        ));
        // A new entry is sorted among the spec entries of its group.
        let get = text.find("#### `acme pets get`").unwrap();
        let find = text.find("#### `acme pets find`").unwrap();
        let list = text.find("#### `acme pets list`").unwrap();
        assert!(find < get && get < list);
        assert!(text.contains("| `<name>` | `name` | Yes | Pet name |"));
        assert!(text.contains("| `-t, --tag` | `TAG` | No | Tag \\| label |"));
        // A top-level command gets its own section.
        assert!(text.contains(
            "---\n\n### `acme adopt`\n\nAdopt a pet. Creates the adoption record and prints it.\n\n\
             | Flag | Type | Required | Description |\n|------|------|----------|-------------|\n\
             | `--dry` | `bool` | No |  |\n\n"
        ));
        assert!(text.contains("### `acme auth`\n\n#### `acme auth login`\n\nLog in\n\n"));
        assert!(!text.contains("secret"));
        assert!(!text.contains("Custom"));
    }

    #[test]
    fn replaces_an_overridden_spec_entry() {
        let text = merged();
        assert!(text.contains("#### `acme pets list`\n\nList pets, newest first\n\n"));
        assert!(!text.contains("`GET /pets`\n"));
        assert_eq!(text.matches("#### `acme pets list`").count(), 1);
    }

    #[test]
    fn is_idempotent_and_reversible() {
        let once = merged();
        let twice = merge(&once, "acme", &collect(&tree(), &registrations()), &[]).unwrap();
        assert_eq!(once, twice);
        assert_eq!(merge(REFERENCE, "acme", &[], &[]).unwrap(), REFERENCE);
    }

    #[test]
    fn adds_a_command_list_to_a_reference_without_one() {
        let bare =
            "# Acme Reference\n\nFull command reference for `acme`.\n\n---\n\n## Global flags\n";
        let text = merge(bare, "acme", &collect(&tree(), &registrations()), &[]).unwrap();
        assert!(text.contains("## Commands\n\n- [`acme adopt`](#acme-adopt)\n- [`acme auth`](#acme-auth)\n- [`acme pets`](#acme-pets)\n\n---\n\n### `acme adopt`"));
        assert_eq!(
            merge(&text, "acme", &collect(&tree(), &registrations()), &[]).unwrap(),
            text
        );
        assert_eq!(merge(&text, "acme", &[], &[]).unwrap(), bare);
    }

    #[test]
    fn skips_a_file_without_the_generated_layout() {
        assert!(merge("# Notes\n", "acme", &[], &[]).is_none());
    }
    #[test]
    fn drops_spec_sections_under_a_replaced_group() {
        let cli = Command::new("acme")
            .subcommand(Command::new("pets").subcommand(Command::new("adopt").about("Adopt")))
            .subcommand(Command::new("users").subcommand(Command::new("get")));
        let registrations = vec![(
            vec![],
            Command::new("pets").subcommand(Command::new("adopt")),
        )];
        let text = merge(
            REFERENCE,
            "acme",
            &collect(&cli, &registrations),
            &[vec!["pets".to_string()]],
        )
        .unwrap();
        assert!(text.contains("#### `acme pets adopt`\n\nAdopt\n\n"));
        assert!(!text.contains("acme pets get"));
        assert!(!text.contains("acme pets list"));
        assert!(text.contains("#### `acme users get`"));
        assert_eq!(text.matches("- [`acme pets`]").count(), 1);
    }

    #[test]
    fn replaces_an_entry_the_generator_sorted_differently() {
        // `localeCompare` can put `b-list` after `blist`; this file's order
        // must not hide the entry being replaced.
        let reference = REFERENCE.replace(
            "#### `acme pets list`\n\nList pets\n\n`GET /pets`\n\n",
            "#### `acme pets list`\n\nList pets\n\n`GET /pets`\n\n#### `acme pets a-z`\n\n`GET /az`\n\n",
        );
        let cli = Command::new("acme")
            .subcommand(Command::new("pets").subcommand(Command::new("a-z").about("Sorted")));
        let registrations = vec![(vec!["pets".to_string()], Command::new("a-z"))];
        let text = merge(&reference, "acme", &collect(&cli, &registrations), &[]).unwrap();
        assert_eq!(text.matches("#### `acme pets a-z`").count(), 1);
        assert!(text.contains("#### `acme pets a-z`\n\nSorted\n\n"));
    }
}
