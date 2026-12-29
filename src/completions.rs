//! Shell completion generation.
//!
//! Shared infrastructure for emitting shell completion scripts. Sits above
//! both protocol paths (`openapi/` and `graphql/`) and has no
//! protocol-specific dependencies.

use std::ffi::OsString;

use clap::Command;
use clap_complete::engine::{ArgValueCandidates, ArgValueCompleter, CompletionCandidate};
use clap_complete::env::{Bash, Elvish, EnvCompleter, Fish, Powershell, Zsh};
use clap_complete::{generate, Shell};

/// Env var the registration script from `<CLI> completion <shell>` sets when
/// it asks the binary for candidates (e.g. `MY_CLI_COMPLETE=zsh`).
pub fn complete_env_var(bin_name: &str) -> String {
    format!("{}_COMPLETE", bin_name.to_uppercase().replace('-', "_"))
}

fn env_completer(shell: &str) -> Option<&'static dyn EnvCompleter> {
    match shell {
        "bash" => Some(&Bash),
        "zsh" => Some(&Zsh),
        "fish" => Some(&Fish),
        "powershell" => Some(&Powershell),
        "elvish" => Some(&Elvish),
        _ => None,
    }
}

/// Shell named by [`complete_env_var`] when this process was launched by a
/// registered completion script to produce candidates, `None` otherwise.
pub fn dynamic_completion_shell(bin_name: &str) -> Option<String> {
    let shell = std::env::var(complete_env_var(bin_name)).ok()?;
    if shell.is_empty() || shell == "0" || env_completer(&shell).is_none() {
        return None;
    }
    Some(shell)
}

/// Escape `name` for use as a literal inside a single-quoted zsh pattern.
fn zsh_pattern_literal(name: &str) -> String {
    let mut out = String::with_capacity(name.len());
    for c in name.chars() {
        match c {
            '\'' => out.push_str("'\\''"),
            // zstyle does not treat `\:` as a literal colon; a bracket class does.
            ':' => out.push_str("[:]"),
            c if c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.' | '+') => out.push(c),
            c => {
                out.push('\\');
                out.push(c);
            }
        }
    }
    out
}

/// Write the shell registration script for dynamic completion.
///
/// The script stays a few lines regardless of how many commands the CLI
/// has: on every TAB the shell re-invokes the binary, which answers with the
/// candidates for the current word only (see [`write_dynamic_completions`]).
/// Static scripts embed the whole command tree, which zsh can take minutes
/// to parse on large CLIs.
pub fn write_registration(
    shell: &str,
    bin_name: &str,
    writer: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let completer = env_completer(shell).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid shell: '{shell}'"),
        )
    })?;
    let mut buf = Vec::new();
    completer.write_registration(
        &complete_env_var(bin_name),
        bin_name,
        bin_name,
        bin_name,
        &mut buf,
    )?;
    if shell == "zsh" {
        // `source <(<cli> completion zsh)` in a fresh ~/.zshrc runs before
        // anything loads compinit, so define `compdef` first. Kept after the
        // `#compdef` line, which must stay first for fpath autoloading.
        let split = buf.iter().position(|b| *b == b'\n').map_or(0, |i| i + 1);
        buf.splice(
            split..split,
            b"(( $+functions[compdef] )) || { autoload -Uz compinit && compinit }\n"
                .iter()
                .copied(),
        );
        // Reprint the prompt below the TAB list instead of jumping back above
        // it. With the default, resizing a terminal that re-wraps lines (macOS
        // Terminal.app, iTerm2, tmux) while a list is open leaves a stacked
        // copy of the prompt and list per resize. Scoped to this command, so
        // other commands' completion is unchanged.
        buf.extend_from_slice(
            format!(
                "\nzstyle ':completion:*:*:{}:*' last-prompt false\n",
                zsh_pattern_literal(bin_name)
            )
            .as_bytes(),
        );
        // Also complete on the first TAB when autoloaded from a file in
        // `$fpath` (any `_*` name) rather than sourced from `.zshrc`.
        // `compstate` only exists inside a completion widget.
        let fn_name = format!("_clap_dynamic_completer_{}", bin_name.replace('-', "_"));
        buf.extend_from_slice(
            format!(
                "\nif [[ ${{funcstack[1]-}} == _* ]] && (( ${{+compstate}} )); then\n    {fn_name} \"$@\"\nfi\n"
            )
            .as_bytes(),
        );
    }
    writer.write_all(&buf)
}

/// Shell that `<CLI> completion` enables completion for when not told which:
/// the nearest bash, zsh, fish or PowerShell among this process's parents, so
/// running `bash` inside zsh picks bash. Falls back to `$SHELL` (`/bin/zsh` → `zsh`)
/// when the process tree can't be read or no shell is found in it.
pub fn detect_shell() -> Option<&'static str> {
    match running_shell(std::process::id(), &process_info) {
        Some(shell) => shell,
        None => shell_from_path(&std::env::var_os("SHELL")?),
    }
}

/// `Some(shell)` for the nearest shell above `pid`, `Some(None)` when that
/// shell isn't bash, zsh, fish or PowerShell, `None` when there is no shell
/// above it.
/// `sh` and `dash` are skipped: they usually run launcher scripts (pnpm's
/// bin shims, `npx`) rather than the user's terminal.
fn running_shell(
    pid: u32,
    info: &dyn Fn(u32) -> Option<(u32, String)>,
) -> Option<Option<&'static str>> {
    nearest_shell(pid, info).map(|(_, shell)| shell)
}

/// [`running_shell`] along with that shell's pid.
fn nearest_shell(
    pid: u32,
    info: &dyn Fn(u32) -> Option<(u32, String)>,
) -> Option<(u32, Option<&'static str>)> {
    let (mut pid, _) = info(pid)?;
    for _ in 0..16 {
        if pid <= 1 {
            return None;
        }
        let (parent, name) = info(pid)?;
        let name = shell_name(&name);
        if let Some(shell) = supported_shell(name) {
            return Some((pid, Some(shell)));
        }
        if OTHER_SHELLS.contains(&name) {
            return Some((pid, None));
        }
        pid = parent;
    }
    None
}

/// Whether this process was started from a shell the user is typing in,
/// rather than one running a script or `-c` command.
pub fn run_from_interactive_shell() -> bool {
    match nearest_shell(std::process::id(), &process_info) {
        Some((pid, Some(_))) => process_args(pid).is_some_and(|args| interactive_args(&args)),
        _ => false,
    }
}

/// A shell's arguments start an interactive prompt when they are all
/// options and none of them is `-c`: `zsh`, `-zsh`, `bash -l`, but not
/// `bash script.sh` or `zsh -c '...'`. PowerShell's `-NoExit` keeps the
/// prompt open after its `-Command`, as in VS Code's integrated terminal.
fn interactive_args(args: &[String]) -> bool {
    let powershell = args.first().is_some_and(|a| {
        supported_shell(&shell_name(a).to_ascii_lowercase()) == Some("powershell")
    });
    if powershell
        && args.iter().skip(1).any(|a| {
            let flag = a.trim_start_matches(['-', '/']).to_ascii_lowercase();
            flag.len() >= 3 && "noexit".starts_with(&flag)
        })
    {
        return true;
    }
    args.iter().skip(1).all(|a| match a.strip_prefix("--") {
        Some(long) => long != "command" && !long.is_empty(),
        None => (a.starts_with('-') || a.starts_with('+')) && !a.contains('c'),
    })
}

#[cfg(target_os = "linux")]
fn process_args(pid: u32) -> Option<Vec<String>> {
    let raw = std::fs::read(format!("/proc/{pid}/cmdline")).ok()?;
    Some(
        raw.split(|b| *b == 0)
            .filter(|a| !a.is_empty())
            .map(|a| String::from_utf8_lossy(a).into_owned())
            .collect(),
    )
}

#[cfg(all(unix, not(target_os = "linux")))]
fn process_args(pid: u32) -> Option<Vec<String>> {
    let out = std::process::Command::new("ps")
        .args(["-o", "args=", "-p", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let args: Vec<String> = String::from_utf8_lossy(&out.stdout)
        .split_whitespace()
        .map(str::to_string)
        .collect();
    (!args.is_empty()).then_some(args)
}

/// Windows keeps no argv per process, so ask for the command line.
#[cfg(windows)]
fn process_args(pid: u32) -> Option<Vec<String>> {
    let out = std::process::Command::new(powershell_program())
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            &format!("(Get-CimInstance Win32_Process -Filter 'ProcessId={pid}').CommandLine"),
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let args = split_command_line(String::from_utf8_lossy(&out.stdout).trim());
    (out.status.success() && !args.is_empty()).then_some(args)
}

/// Splits a Windows command line on unquoted whitespace, so a quoted
/// `"C:\Program Files\PowerShell\7\pwsh.exe"` stays one argument.
#[cfg_attr(not(windows), allow(dead_code))]
fn split_command_line(line: &str) -> Vec<String> {
    let mut args = Vec::new();
    let mut arg = String::new();
    let (mut quoted, mut started) = (false, false);
    for c in line.chars() {
        match c {
            '"' => (quoted, started) = (!quoted, true),
            c if c.is_whitespace() && !quoted => {
                if started {
                    args.push(std::mem::take(&mut arg));
                }
                started = false;
            }
            c => {
                arg.push(c);
                started = true;
            }
        }
    }
    if started {
        args.push(arg);
    }
    args
}

#[cfg(not(any(unix, windows)))]
fn process_args(_pid: u32) -> Option<Vec<String>> {
    None
}

/// Whether `bin_name` is on `PATH`, which the saved setup needs before it
/// turns completion on.
pub fn on_path(bin_name: &str) -> bool {
    let exe = format!("{bin_name}{}", std::env::consts::EXE_SUFFIX);
    std::env::var_os("PATH")
        .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(&exe).is_file()))
}

const OTHER_SHELLS: &[&str] = &[
    "ksh", "mksh", "oksh", "tcsh", "csh", "nu", "elvish", "xonsh", "cmd",
];

/// Parent pid and executable name of `pid`.
#[cfg(target_os = "linux")]
fn process_info(pid: u32) -> Option<(u32, String)> {
    parse_proc_stat(&std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?)
}

#[cfg(all(unix, not(target_os = "linux")))]
fn process_info(pid: u32) -> Option<(u32, String)> {
    let out = std::process::Command::new("ps")
        .args(["-o", "ppid=", "-o", "comm=", "-p", &pid.to_string()])
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    parse_ps(&String::from_utf8_lossy(&out.stdout))
}

#[cfg(windows)]
fn process_info(pid: u32) -> Option<(u32, String)> {
    use windows_sys::Win32::Foundation::{CloseHandle, INVALID_HANDLE_VALUE};
    use windows_sys::Win32::System::Diagnostics::ToolHelp::{
        CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
        TH32CS_SNAPPROCESS,
    };
    // SAFETY: the snapshot handle is checked and closed, and `entry` is a
    // plain struct whose size field is set before the first call.
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return None;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = None;
        let mut more = Process32FirstW(snapshot, &mut entry) != 0;
        while more {
            if entry.th32ProcessID == pid {
                let exe = &entry.szExeFile;
                let len = exe.iter().position(|c| *c == 0).unwrap_or(exe.len());
                found = Some((
                    entry.th32ParentProcessID,
                    String::from_utf16_lossy(&exe[..len]),
                ));
                break;
            }
            more = Process32NextW(snapshot, &mut entry) != 0;
        }
        CloseHandle(snapshot);
        found
    }
}

#[cfg(not(any(unix, windows)))]
fn process_info(_pid: u32) -> Option<(u32, String)> {
    None
}

/// `/proc/<pid>/stat`: `<pid> (<name>) <state> <ppid> ...`. The name may
/// itself contain spaces and parentheses.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn parse_proc_stat(stat: &str) -> Option<(u32, String)> {
    let open = stat.find('(')?;
    let close = stat.rfind(')')?;
    let name = stat.get(open + 1..close)?.to_string();
    let ppid = stat
        .get(close + 1..)?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    Some((ppid, name))
}

/// `ps -o ppid= -o comm=`: `<ppid> <name or path>`.
#[cfg_attr(not(all(unix, not(target_os = "linux"))), allow(dead_code))]
fn parse_ps(output: &str) -> Option<(u32, String)> {
    let (ppid, name) = output.trim().split_once(char::is_whitespace)?;
    Some((ppid.parse().ok()?, name.trim().to_string()))
}

fn shell_from_path(path: &std::ffi::OsStr) -> Option<&'static str> {
    supported_shell(shell_name(path.to_str()?))
}

/// `/bin/zsh`, `-zsh` (a login shell) and `pwsh.exe` → `zsh`, `zsh`, `pwsh`.
fn shell_name(raw: &str) -> &str {
    let file = raw.rsplit(['/', '\\']).next().unwrap_or(raw);
    let file = file.trim_start_matches('-');
    file.strip_suffix(".exe").unwrap_or(file)
}

fn supported_shell(name: &str) -> Option<&'static str> {
    match name {
        "bash" => Some("bash"),
        "zsh" => Some("zsh"),
        "fish" => Some("fish"),
        // PowerShell 7+ and Windows PowerShell 5.1.
        "pwsh" | "powershell" => Some("powershell"),
        _ => None,
    }
}

/// Program name of the PowerShell this process runs under: `powershell` for
/// Windows PowerShell 5.1, otherwise `pwsh`. The two keep separate profiles.
fn powershell_program() -> &'static str {
    let mut pid = std::process::id();
    for _ in 0..16 {
        let Some((parent, name)) = process_info(pid) else {
            break;
        };
        if pid != std::process::id() {
            match shell_name(&name) {
                "powershell" => return "powershell",
                "pwsh" => return "pwsh",
                _ => {}
            }
        }
        if parent <= 1 {
            break;
        }
        pid = parent;
    }
    "pwsh"
}

/// `$PROFILE.CurrentUserAllHosts` of the PowerShell this process runs under:
/// the profile every host runs for each new session, the console and editor
/// consoles (VS Code) alike. Windows keeps it in the Documents folder, which
/// may be redirected (OneDrive), so ask PowerShell for it there.
#[cfg(windows)]
fn powershell_profile(
    _env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<std::path::PathBuf> {
    let out = std::process::Command::new(powershell_program())
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "$PROFILE.CurrentUserAllHosts",
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .ok()?;
    let path = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (out.status.success() && !path.is_empty()).then(|| std::path::PathBuf::from(path))
}

/// `$PROFILE.CurrentUserAllHosts` of PowerShell on macOS and Linux, which
/// follows XDG.
#[cfg(not(windows))]
fn powershell_profile(
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> Option<std::path::PathBuf> {
    let non_empty = |key: &str| {
        env(key)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    };
    Some(
        non_empty("XDG_CONFIG_HOME")
            .or_else(|| non_empty("HOME").map(|h| h.join(".config")))?
            .join("powershell")
            .join("profile.ps1"),
    )
}

/// File that enables completion for `shell`: the startup file bash, zsh and
/// PowerShell read for each new interactive shell, or the file fish autoloads.
fn completion_target(
    shell: &str,
    bin_name: &str,
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    macos: bool,
) -> Option<std::path::PathBuf> {
    let non_empty = |key: &str| {
        env(key)
            .filter(|v| !v.is_empty())
            .map(std::path::PathBuf::from)
    };
    if shell == "powershell" {
        return powershell_profile(env);
    }
    let home = non_empty("HOME")?;
    match shell {
        "zsh" => Some(non_empty("ZDOTDIR").unwrap_or(home).join(".zshrc")),
        // Terminal.app starts login shells, which read only the first of these
        // that exists, not `.bashrc`.
        "bash" if macos => Some(
            [".bash_profile", ".bash_login", ".profile"]
                .iter()
                .map(|f| home.join(f))
                .find(|p| p.is_file())
                .unwrap_or_else(|| home.join(".bash_profile")),
        ),
        "bash" => Some(home.join(".bashrc")),
        "fish" => Some(
            non_empty("XDG_CONFIG_HOME")
                .unwrap_or_else(|| home.join(".config"))
                .join("fish")
                .join("completions")
                .join(format!("{bin_name}.fish")),
        ),
        _ => None,
    }
}

/// Lines added to a bash, zsh or PowerShell startup file. They do nothing
/// once the binary is no longer on `PATH`, so uninstalling the CLI leaves no
/// errors.
fn startup_snippet(shell: &str, bin_name: &str) -> String {
    if shell == "powershell" {
        return format!(
            "\n# {bin_name} shell completion\n\
             if (Get-Command {bin_name} -CommandType Application -ErrorAction Ignore) {{\n  \
             {bin_name} completion powershell | Out-String | Invoke-Expression\n\
             }}\n"
        );
    }
    let wrapper = format!(
        "  # Lets `{bin_name} completion` turn completion on in the terminal it runs in.\n  \
         function {bin_name} {{\n    \
         if [ \"$#\" -eq 1 ] && [ \"$1\" = completion ]; then\n      \
         eval \"$(command {bin_name} completion)\"\n    \
         else\n      \
         command {bin_name} \"$@\"\n    \
         fi\n  \
         }}\n"
    );
    match shell {
        "zsh" => format!(
            "\n# {bin_name} shell completion\n\
             if (( $+commands[{bin_name}] )); then\n  \
             (( $+functions[compdef] )) || {{ autoload -Uz compinit && compinit }}\n  \
             source <({bin_name} completion zsh)\n\
             {wrapper}\
             fi\n"
        ),
        // `eval` rather than `source <(...)`: macOS ships bash 3.2, whose
        // `source` reads nothing from a process substitution.
        _ => format!(
            "\n# {bin_name} shell completion\n\
             if command -v {bin_name} >/dev/null 2>&1; then\n  \
             eval \"$({bin_name} completion bash)\"\n\
             {wrapper}\
             fi\n"
        ),
    }
}

/// Fish function autoloaded in place of the binary, so that
/// `<CLI> completion` turns completion on in the terminal it runs in.
fn fish_wrapper(bin_name: &str) -> String {
    format!(
        "# Lets `{bin_name} completion` turn completion on in the terminal it runs in.\n\
         function {bin_name}\n    \
         if test (count $argv) -eq 1; and test \"$argv[1]\" = completion\n        \
         command {bin_name} completion | source\n    \
         else\n        \
         command {bin_name} $argv\n    \
         end\n\
         end\n"
    )
}

/// Script that turns on completion in the shell that evaluates it, as in
/// `eval "$(<CLI> completion)"`.
pub fn write_activation(
    shell: &str,
    bin_name: &str,
    writer: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    if shell == "zsh" {
        writeln!(
            writer,
            "(( $+functions[compdef] )) || {{ autoload -Uz compinit && compinit }}"
        )?;
    }
    write_registration(shell, bin_name, writer)
}

/// Whether `text` already runs `<bin_name> completion <shell>` outside a
/// comment, including a line added by hand from the `completion --help` examples.
fn mentions_completion(text: &str, bin_name: &str, shell: &str) -> bool {
    let needle = format!("{bin_name} completion {shell}");
    text.lines().any(|line| {
        let code = match line.find('#') {
            Some(i)
                if line[..i]
                    .chars()
                    .next_back()
                    .map_or(true, char::is_whitespace) =>
            {
                &line[..i]
            }
            _ => line,
        };
        code.match_indices(&needle).any(|(i, _)| {
            !code[..i]
                .chars()
                .next_back()
                .is_some_and(|c| c.is_alphanumeric() || matches!(c, '-' | '_' | '.'))
        })
    })
}

/// Program and arguments for a fresh interactive `shell` that reads the
/// setup [`enable_completion`] saved. Uses `$SHELL` when it is that shell, so
/// the user keeps the same binary. Bash on macOS starts as a login shell,
/// since that setup lives in `~/.bash_profile`.
fn fresh_shell(
    shell: &str,
    shell_env: Option<&std::ffi::OsStr>,
    macos: bool,
) -> (std::ffi::OsString, &'static [&'static str]) {
    let program = shell_env
        .filter(|p| shell_from_path(p) == Some(shell))
        .map(std::ffi::OsStr::to_os_string)
        .unwrap_or_else(|| match shell {
            "powershell" => powershell_program().into(),
            _ => shell.into(),
        });
    let args: &[&str] = match shell {
        "bash" if macos => &["-l", "-i"],
        "fish" => &[],
        "powershell" => &["-NoLogo"],
        _ => &["-i"],
    };
    (program, args)
}

/// Env var set in the shell [`start_fresh_shell`] starts, so running the
/// command again there doesn't start another one.
pub fn fresh_shell_env_var(bin_name: &str) -> String {
    format!(
        "{}_COMPLETION_SHELL",
        bin_name.to_uppercase().replace(['-', '.'], "_")
    )
}

/// Start a fresh interactive `shell` in this terminal and wait for it to
/// exit. It reads the saved setup, so completion works in it right away.
pub fn start_fresh_shell(shell: &str, bin_name: &str) -> std::io::Result<()> {
    let (program, args) = fresh_shell(
        shell,
        std::env::var_os("SHELL").as_deref(),
        cfg!(target_os = "macos"),
    );
    std::process::Command::new(program)
        .args(args)
        .env(fresh_shell_env_var(bin_name), "1")
        .status()
        .map(|_| ())
}

/// Result of [`enable_completion`]: the file that enables completion and
/// whether it already did before this call.
#[derive(Debug)]
pub struct EnabledCompletion {
    pub path: std::path::PathBuf,
    pub already_enabled: bool,
}

/// Turn on completion for `shell` in new terminals, the way
/// `<CLI> completion` with no shell does: bash, zsh and PowerShell get a few
/// lines at the end of their startup file, fish gets the registration script in its
/// completions directory. Does nothing when completion is already set up.
pub fn enable_completion(shell: &str, bin_name: &str) -> std::io::Result<EnabledCompletion> {
    let env = |key: &str| std::env::var_os(key);
    let macos = cfg!(target_os = "macos");
    // Run by a startup file while `registered_in_shell` checks it: the
    // outer run decides whether to save anything.
    let probing = std::env::var_os(probe_env_var(bin_name)).is_some();
    if probing
        || (!completion_enabled(shell, bin_name, &env, macos)
            && registered_in_shell(shell, bin_name) == Some(true))
    {
        if let Some(path) = completion_target(shell, bin_name, &env, macos) {
            return Ok(EnabledCompletion {
                path,
                already_enabled: true,
            });
        }
    }
    let enabled = enable_completion_with(shell, bin_name, &env, macos)?;
    if shell == "powershell" && powershell_blocks_profiles() {
        eprintln!(
            "PowerShell's execution policy keeps it from running {}. To allow it, run: \
             Set-ExecutionPolicy -Scope CurrentUser RemoteSigned",
            display_path(&enabled.path)
        );
    }
    Ok(enabled)
}

/// Whether PowerShell's execution policy (`Restricted`, the Windows client
/// default, or `AllSigned`) stops it from running an unsigned profile.
/// Under `AllSigned`, pwsh can fail to load the module that reports it.
#[cfg(windows)]
fn powershell_blocks_profiles() -> bool {
    std::process::Command::new(powershell_program())
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            "Get-ExecutionPolicy",
        ])
        .stdin(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .output()
        .is_ok_and(|out| {
            matches!(
                String::from_utf8_lossy(&out.stdout).trim(),
                "Restricted" | "AllSigned" | ""
            )
        })
}

/// Outside Windows PowerShell's execution policy is `Unrestricted`.
#[cfg(not(windows))]
fn powershell_blocks_profiles() -> bool {
    false
}

fn enable_completion_with(
    shell: &str,
    bin_name: &str,
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    macos: bool,
) -> std::io::Result<EnabledCompletion> {
    let path = completion_target(shell, bin_name, env, macos).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::NotFound,
            match shell {
                "powershell" => "cannot find the PowerShell profile".to_string(),
                _ => format!("cannot find where {shell} reads its startup files: $HOME is not set"),
            },
        )
    })?;
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    if shell == "fish" {
        // `.../fish/completions/<bin>.fish` → `.../fish/functions/<bin>.fish`
        if let Some(fish_dir) = path.parent().and_then(|d| d.parent()) {
            let functions = fish_dir.join("functions");
            let wrapper = functions.join(format!("{bin_name}.fish"));
            if !wrapper.exists() {
                std::fs::create_dir_all(&functions)?;
                std::fs::write(&wrapper, fish_wrapper(bin_name))?;
            }
        }
        if path.exists() {
            return Ok(EnabledCompletion {
                path,
                already_enabled: true,
            });
        }
        let mut script = Vec::new();
        write_registration(shell, bin_name, &mut script)?;
        std::fs::write(&path, script)?;
        return Ok(EnabledCompletion {
            path,
            already_enabled: false,
        });
    }
    let (existing, utf16) = match read_startup_file(&path) {
        Ok(read) => read,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => (String::new(), false),
        Err(e) => return Err(e),
    };
    if mentions_completion(&existing, bin_name, shell) {
        return Ok(EnabledCompletion {
            path,
            already_enabled: true,
        });
    }
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)?;
    let mut snippet = startup_snippet(shell, bin_name);
    if existing.is_empty() {
        snippet = snippet.trim_start_matches('\n').to_string();
    } else if !existing.ends_with('\n') {
        snippet.insert(0, '\n');
    }
    let bytes = if utf16 {
        snippet.encode_utf16().flat_map(u16::to_le_bytes).collect()
    } else {
        snippet.into_bytes()
    };
    std::io::Write::write_all(&mut file, &bytes)?;
    Ok(EnabledCompletion {
        path,
        already_enabled: false,
    })
}

/// Text of a startup file, and whether it is UTF-16LE: Windows PowerShell
/// 5.1 writes that with `>>`, so a profile set up by hand is often in it.
fn read_startup_file(path: &std::path::Path) -> std::io::Result<(String, bool)> {
    let bytes = std::fs::read(path)?;
    if bytes.starts_with(&[0xFF, 0xFE, 0, 0]) {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            "UTF-32 startup files are not supported",
        ));
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        return Ok((String::from_utf16_lossy(&units), true));
    }
    String::from_utf8(bytes)
        .map(|text| (text, false))
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// `path` with the home directory shown as `~`, for messages.
pub fn display_path(path: &std::path::Path) -> String {
    display_path_with(path, &|key| std::env::var_os(key))
}

fn display_path_with(
    path: &std::path::Path,
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
) -> String {
    let home = env("HOME").filter(|h| !h.is_empty());
    match home.and_then(|h| path.strip_prefix(h).ok().map(|rest| rest.to_path_buf())) {
        Some(rest) => format!("~/{}", rest.display()),
        None => path.display().to_string(),
    }
}

/// Answer a completion request from a registered script. `args` is the raw
/// argv: `<CLI> -- <words on the command line...>`. With no words (e.g.
/// `<CLI>_COMPLETE=zsh <CLI>`), prints the registration script instead,
/// matching clap_complete's `CompleteEnv` protocol.
pub fn write_dynamic_completions(
    shell: &str,
    cmd: &mut Command,
    args: Vec<OsString>,
    writer: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let completer = env_completer(shell).ok_or_else(|| {
        std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            format!("invalid shell: '{shell}'"),
        )
    })?;
    let words: Vec<OsString> = match args.iter().position(|a| a == "--") {
        Some(i) => args[i + 1..].to_vec(),
        None => Vec::new(),
    };
    if words.is_empty() {
        let bin_name = cmd.get_name().to_string();
        return write_registration(shell, &bin_name, writer);
    }
    let index = completion_index(shell, &words);
    let words = mask_option_values(cmd, words, index);
    *cmd = tidy_for_completion(std::mem::take(cmd), &words, index);
    let current_dir = std::env::current_dir().ok();
    let mut buf = Vec::new();
    completer.write_complete(cmd, words, current_dir.as_deref(), &mut buf)?;
    writer.write_all(&buf)
}

/// What a TAB completion request is about, so the tree can be built for that
/// alone instead of from every spec.
pub(crate) struct CompletionFocus {
    /// First word after the binary name once it has been typed, e.g. `core` in
    /// `twilio core msg<TAB>`. `None` while that word itself is being
    /// completed (`twilio <TAB>`), when only the top-level names matter.
    pub(crate) word: Option<String>,
    /// The word names a custom or built-in command rather than a spec prefix,
    /// so specs mounted under other prefixes cannot contribute.
    pub(crate) outside_specs: bool,
}

thread_local! {
    static COMPLETION_FOCUS: std::cell::RefCell<Option<std::rc::Rc<CompletionFocus>>> =
        const { std::cell::RefCell::new(None) };
}

/// Clears the focus when dropped.
pub(crate) struct CompletionFocusGuard(());

impl Drop for CompletionFocusGuard {
    fn drop(&mut self) {
        COMPLETION_FOCUS.with(|f| f.borrow_mut().take());
    }
}

/// Set the focus for the rest of this (synchronous) tree build.
pub(crate) fn set_completion_focus(focus: CompletionFocus) -> CompletionFocusGuard {
    COMPLETION_FOCUS.with(|f| *f.borrow_mut() = Some(std::rc::Rc::new(focus)));
    CompletionFocusGuard(())
}

pub(crate) fn completion_focus() -> Option<std::rc::Rc<CompletionFocus>> {
    COMPLETION_FOCUS.with(|f| f.borrow().clone())
}

/// The top-level word of a line being TAB-completed: `Some(Some(word))` once
/// the cursor has moved past it, `Some(None)` while it is the word being
/// completed. `None` (build everything) when it is a flag, since a flag's
/// value could look like a command, or when there is no completion request.
pub(crate) fn completion_focus_word(shell: &str, args: &[OsString]) -> Option<Option<String>> {
    let words = &args[args.iter().position(|a| a == "--")? + 1..];
    let word = words.get(1).map(|w| w.to_str())?.unwrap_or("-");
    if word.starts_with('-') {
        return None;
    }
    match completion_index(shell, words) {
        0 => None,
        1 => Some(None),
        _ if word.is_empty() => None,
        _ => Some(Some(word.to_string())),
    }
}

/// Completed words of the command line passed by the shell, before the cursor.
pub(crate) fn completed_words<'a>(shell: &str, args: &'a [OsString]) -> &'a [OsString] {
    let Some(separator) = args.iter().position(|a| a == "--") else {
        return &[];
    };
    let words = &args[separator + 1..];
    &words[..completion_index(shell, words).min(words.len())]
}

/// Position of the word being completed, using the same convention as the
/// `clap_complete` shell adapters (bash/zsh pass it, the others complete the
/// last word). May equal `words.len()` when the cursor sits on a new word.
fn completion_index(shell: &str, words: &[OsString]) -> usize {
    let last = words.len().saturating_sub(1);
    match shell {
        "bash" | "zsh" => std::env::var("_CLAP_COMPLETE_INDEX")
            .ok()
            .and_then(|i| i.parse().ok())
            .unwrap_or(last),
        _ => last,
    }
}

/// TAB candidates for a flag whose accepted values are known but not
/// enforced by its parser (e.g. `--format`).
pub fn value_candidates(values: &'static [&'static str]) -> ArgValueCandidates {
    ArgValueCandidates::new(move || {
        values
            .iter()
            .map(|v| CompletionCandidate::new(*v))
            .collect()
    })
}

/// TAB for a comma-separated field list such as `--properties sid,ph`:
/// completes the last name (keeping a `+`/`-` modifier), skips names already
/// listed, and offers `all` as the first entry.
pub fn field_list_candidates(names: Vec<String>) -> ArgValueCompleter {
    ArgValueCompleter::new(move |current: &std::ffi::OsStr| {
        let Some(current) = current.to_str() else {
            return Vec::new();
        };
        let (done, last) = current.split_at(current.rfind(',').map_or(0, |i| i + 1));
        let (sign, partial) = last.split_at(usize::from(last.starts_with(['+', '-'])));
        let partial = partial.to_ascii_lowercase();
        let used: Vec<&str> = done
            .split(',')
            .map(|t| t.trim().trim_start_matches(['+', '-']))
            .collect();
        let mut out: Vec<CompletionCandidate> = names
            .iter()
            .filter(|n| !used.iter().any(|u| u.eq_ignore_ascii_case(n)))
            .filter(|n| n.to_ascii_lowercase().starts_with(&partial))
            .map(|n| CompletionCandidate::new(format!("{done}{sign}{n}")))
            .collect();
        if done.is_empty() && sign.is_empty() && "all".starts_with(&partial) {
            out.push(CompletionCandidate::new("all"));
        }
        out
    })
}

/// TAB candidates for a profile name (`--profile`, `profiles use <NAME>`, ...):
/// the names saved by `profiles create`, read when TAB is pressed so new
/// profiles show up right away.
pub fn profile_candidates(cli_name: &str) -> ArgValueCandidates {
    let cli_name = cli_name.to_string();
    ArgValueCandidates::new(move || {
        crate::profiles::store::ProfileStore::for_cli(&cli_name)
            .map(|store| store.names())
            .unwrap_or_default()
            .into_iter()
            .map(CompletionCandidate::new)
            .collect()
    })
}

/// Shape the command tree for the TAB list. The completion process never runs
/// a command, so this only changes what is suggested:
/// - each subcommand is listed once, under its real name (`start`, not its
///   alphabetically-first alias `dev`); aliases still complete when typed.
/// - while choosing a subcommand, flags and the `help` subcommand stay out of
///   the list until the user types `-`, so the list is just the next commands.
fn tidy_for_completion(cmd: Command, words: &[OsString], index: usize) -> Command {
    let index = index.min(words.len());
    let current = words
        .get(index)
        .and_then(|w| w.to_str())
        .unwrap_or_default();
    let typed = words.get(1..index.max(1)).unwrap_or_default();
    match resolve_subcommand_path(&cmd, typed) {
        Some((path, target_has_subcommands, positional_pending)) => {
            // A word not starting with `-` completes a subcommand or a
            // positional value; flags show once the user types `-`.
            let hide_flags =
                (target_has_subcommands || positional_pending) && !current.starts_with('-');
            tidy_path(cmd, &path, hide_flags, current)
        }
        // `<cli> ... help <TAB>`: leave clap's `help` subcommand path as is.
        None => cmd,
    }
}

/// Rewrite the values of flags typed before the word being completed so none
/// can be read as a subcommand. `clap_complete` checks for a subcommand name
/// before an expected flag value, so `serverless --profile list <TAB>` would
/// otherwise complete under `serverless list` even though the command parses
/// `list` as the profile. Values never affect the candidates, only the count
/// of words, so they are kept in place with a `=` prefix.
fn mask_option_values(cmd: &Command, mut words: Vec<OsString>, index: usize) -> Vec<OsString> {
    let end = index.min(words.len());
    let mut path: Vec<&Command> = vec![cmd];
    let mut expects_value = false;
    for word in words.iter_mut().take(end).skip(1) {
        let Some(text) = word.to_str().map(str::to_owned) else {
            expects_value = false;
            continue;
        };
        if text == "--" {
            break;
        }
        let current = *path.last().expect("path starts at the root");
        if expects_value && !text.starts_with('-') {
            *word = OsString::from(format!("={text}"));
            expects_value = false;
            continue;
        }
        expects_value = false;
        let find = |matches: &dyn Fn(&clap::Arg) -> bool| {
            current.get_arguments().find(|a| matches(a)).or_else(|| {
                path.iter()
                    .rev()
                    .skip(1)
                    .flat_map(|c| c.get_arguments())
                    .find(|a| a.is_global_set() && matches(a))
            })
        };
        if let Some(long) = text.strip_prefix("--") {
            if !long.contains('=') {
                expects_value = find(&|a: &clap::Arg| {
                    a.get_long_and_visible_aliases()
                        .is_some_and(|names| names.contains(&long))
                })
                .is_some_and(|a| a.get_action().takes_values());
            }
        } else if let Some(shorts) = text.strip_prefix('-') {
            let mut chars = shorts.chars();
            while let Some(c) = chars.next() {
                let takes_value = find(&|a: &clap::Arg| {
                    a.get_short_and_visible_aliases()
                        .is_some_and(|names| names.contains(&c))
                })
                .is_some_and(|a| a.get_action().takes_values());
                if takes_value {
                    expects_value = chars.as_str().is_empty();
                    break;
                }
            }
        } else if let Some(sub) = current.find_subcommand(&text) {
            path.push(sub);
        }
    }
    words
}

/// Canonical names of the subcommands already typed (matching names or
/// aliases, skipping flags), and whether the deepest one has visible
/// subcommands of its own. `None` when the `help` subcommand was typed.
///
/// Mirrors `clap_complete`'s own walk. Flag values are already masked by
/// [`mask_option_values`], so the node tidied here is always the one being
/// completed.
/// The subcommand path in `typed`, whether its target has subcommands, and
/// whether its next positional value has TAB candidates (`profiles use <NAME>`).
fn resolve_subcommand_path(cmd: &Command, typed: &[OsString]) -> Option<(Vec<String>, bool, bool)> {
    let mut path = Vec::new();
    let mut current = cmd;
    let mut positionals_typed = 0;
    for word in typed {
        if word == "--" {
            break;
        }
        // `=`-prefixed words are flag values masked by `mask_option_values`.
        if word.to_string_lossy().starts_with(['-', '=']) {
            continue;
        }
        if word == "help" && current.has_subcommands() && !current.is_disable_help_subcommand_set()
        {
            return None;
        }
        if let Some(sub) = current.find_subcommand(word) {
            path.push(sub.get_name().to_string());
            current = sub;
            positionals_typed = 0;
        } else {
            positionals_typed += 1;
        }
    }
    let has_subcommands = current.get_subcommands().any(|s| !s.is_hide_set());
    // Only positionals with TAB candidates count: when every candidate is
    // hidden, `clap_complete` offers the hidden flags instead.
    let positionals: Vec<&clap::Arg> = current.get_positionals().collect();
    let next_positional = positionals.get(positionals_typed).or_else(|| {
        positionals
            .last()
            .filter(|a| a.get_num_args().is_some_and(|n| n.max_values() > 1))
    });
    let positional_pending = next_positional.is_some_and(|a| {
        a.get::<ArgValueCandidates>().is_some()
            || a.get::<ArgValueCompleter>().is_some()
            || !a.get_possible_values().is_empty()
    });
    Some((path, has_subcommands, positional_pending))
}

fn tidy_path(cmd: Command, path: &[String], hide_flags: bool, current: &str) -> Command {
    // Global flags are copied down from the commands on the path when the
    // tree is built, so hiding them there hides them at the target too.
    let cmd = if hide_flags {
        cmd.mut_args(|a| if a.is_positional() { a } else { a.hide(true) })
            .disable_help_flag(true)
            .disable_version_flag(true)
    } else {
        cmd
    };
    match path.split_first() {
        Some((head, rest)) => {
            cmd.mut_subcommand(head, |sub| tidy_path(sub, rest, hide_flags, current))
        }
        None => {
            // Built trees (the runtime builds before completing) already
            // carry clap's `help` subcommand; unbuilt ones get none.
            let mut cmd = cmd
                .mut_subcommands(|s| shorten_about(hide_aliases_if_name_matches(s, current)))
                .mut_args(shorten_help)
                .disable_help_subcommand(true);
            if cmd.get_subcommands().any(|s| s.get_name() == "help") {
                cmd = cmd.mut_subcommand("help", |h| h.hide(true));
            }
            cmd
        }
    }
}

/// Longest description shown next to a TAB candidate. zsh and fish print
/// `name -- description` on one line, so long descriptions are cut off or wrap
/// in narrow windows; the full text stays in `--help`.
const MAX_COMPLETION_DESCRIPTION: usize = 50;

fn shorten_about(cmd: Command) -> Command {
    match cmd.get_about().map(|a| short_description(&a.to_string())) {
        Some(short) => cmd.about(short),
        None => cmd,
    }
}

fn shorten_help(arg: clap::Arg) -> clap::Arg {
    match arg.get_help().map(|h| short_description(&h.to_string())) {
        Some(short) => arg.help(short),
        None => arg,
    }
}

/// First sentence of `text`, cut at a word boundary to fit
/// [`MAX_COMPLETION_DESCRIPTION`].
fn short_description(text: &str) -> String {
    let line = text.lines().next().unwrap_or_default().trim();
    let sentence = match line.find(". ") {
        Some(i) => &line[..i],
        None => line.strip_suffix('.').unwrap_or(line),
    };
    if sentence.chars().count() <= MAX_COMPLETION_DESCRIPTION {
        return sentence.to_string();
    }
    let limit = sentence
        .char_indices()
        .nth(MAX_COMPLETION_DESCRIPTION - 1)
        .map_or(sentence.len(), |(i, _)| i);
    let cut = sentence[..limit]
        .rfind(' ')
        .filter(|&i| i > 0)
        .unwrap_or(limit);
    format!(
        "{}…",
        sentence[..cut].trim_end_matches([',', ';', ':', ' '])
    )
}

/// List a command under its real name when that matches the typed prefix;
/// otherwise keep its visible aliases so `de<TAB>` still offers `dev` (an
/// alias of `start`) next to `deploy`.
fn hide_aliases_if_name_matches(cmd: Command, current: &str) -> Command {
    if cmd.get_visible_aliases().next().is_none() || !cmd.get_name().starts_with(current) {
        return cmd;
    }
    let aliases: Vec<String> = cmd.get_all_aliases().map(str::to_owned).collect();
    cmd.alias(None).aliases(aliases)
}

/// Returns `true` when `args` contains `"completion"` as the first
/// positional token (i.e. the subcommand position). This allows early
/// interception before normal API dispatch — avoiding collision with an
/// API resource that might also be named `completion`.
///
/// Skips `--flag value` pairs so `box --base-url completion files` is
/// not mistaken for a completion request (`completion` there is the
/// value of `--base-url`, not a subcommand). Boolean flags like
/// `--dry-run` are recognised and do NOT consume the next token.
pub fn wants_completion(args: &[String]) -> bool {
    crate::early_intercept::first_positional_is(args, "completion")
}

/// Generate a shell completion script for `cmd` and write it to `writer`.
///
/// `bin_name` is the name the user types to invoke the CLI (e.g. `"box"`).
/// The caller is responsible for building a `Command` that mirrors the full
/// CLI surface (subcommands, flags, etc.) so the generated script is complete.
///
/// Returns an IO error if writing fails.
pub fn generate_completion_to(
    shell: Shell,
    cmd: &mut Command,
    bin_name: &str,
    writer: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let mut buf = Vec::new();
    generate(shell, cmd, bin_name, &mut buf);
    writer.write_all(&buf)
}

/// Generate a shell completion script for `cmd` and write it to stdout.
///
/// Thin wrapper around [`generate_completion_to`] that targets `stdout`.
pub fn generate_completion(shell: Shell, cmd: &mut Command, bin_name: &str) -> std::io::Result<()> {
    generate_completion_to(shell, cmd, bin_name, &mut std::io::stdout())
}

/// Parse a shell name string into a [`Shell`] enum variant.
///
/// Matching is case-sensitive, consistent with `clap_complete::Shell`'s
/// `FromStr` implementation and the `value_parser` on
/// [`completion_command`]. Returns `None` for unrecognized values
/// (including case mismatches like `"BASH"`).
pub fn parse_shell(s: &str) -> Option<Shell> {
    match s {
        "bash" => Some(Shell::Bash),
        "zsh" => Some(Shell::Zsh),
        "fish" => Some(Shell::Fish),
        "powershell" => Some(Shell::PowerShell),
        "elvish" => Some(Shell::Elvish),
        _ => None,
    }
}

/// Build the `completion` subcommand definition. Registered at the root
/// of the command tree so `<cli> completion <shell>` works. `bin_name`
/// fills in the examples.
pub fn completion_command(bin_name: &str) -> Command {
    let lines: String = SETUP_SHELLS
        .iter()
        .filter_map(|shell| {
            setup_line(shell, bin_name).map(|line| format!("  {shell:<12}{line}\n"))
        })
        .collect();
    Command::new("completion")
        .about("Set up tab completion")
        .before_help(format!(
            "Set up tab completion. Run the line for your shell once, then open a new terminal.\n\n\
             {}",
            lines.trim_end()
        ))
        .help_template("{before-help}{usage-heading} {usage}\n\n{all-args}{after-help}")
        .after_help(format!(
            "Or run `{bin_name} completion` to detect your shell and turn completion on here \
             and in new terminals (bash, zsh, fish, PowerShell).\n\
             Completions come from {bin_name} itself on each TAB, so they never need \
             regenerating after an update."
        ))
        .arg(
            clap::Arg::new("shell")
                .value_parser(["bash", "zsh", "fish", "powershell", "elvish"])
                .help(
                    "Print the script for this shell (bash, zsh, fish, powershell, elvish). \
                     Omit to enable completion for the shell you're using",
                ),
        )
}

const SETUP_SHELLS: &[&str] = &["bash", "zsh", "fish", "powershell"];

/// The one line that sets up completion for `shell` in new terminals.
/// bash uses `eval` because `source <(...)` silently does nothing in the
/// bash 3.2 that macOS ships.
pub fn setup_line(shell: &str, bin_name: &str) -> Option<String> {
    match shell {
        "bash" => Some(format!(
            "echo 'eval \"$({bin_name} completion bash)\"' >> ~/.bashrc"
        )),
        "zsh" => Some(format!(
            "echo 'source <({bin_name} completion zsh)' >> ~/.zshrc"
        )),
        "fish" => Some(format!(
            "{bin_name} completion fish > ~/.config/fish/completions/{bin_name}.fish"
        )),
        // `$PROFILE` names a file that may not exist yet, in a folder that
        // may not exist either, and `>>` creates only the file.
        "powershell" => Some(format!(
            "New-Item -Force -ItemType Directory (Split-Path $PROFILE) | Out-Null; \
             {bin_name} completion powershell >> $PROFILE"
        )),
        _ => None,
    }
}

/// `<cli> completion <shell>` printed straight to a terminal: someone is
/// reading the script to learn how setup works, so say what to run.
pub fn setup_hint(shell: &str, bin_name: &str) -> Option<String> {
    setup_line(shell, bin_name).map(|line| {
        format!("To set up {shell} completion, run this once, then open a new terminal:\n  {line}")
    })
}

/// `<cli> autocomplete [...]`, the command older CLIs used for completion.
/// It still appears in shell profiles and docs, so it points at
/// `completion` instead of failing. `autocomplete script <shell>` printed
/// the script those profiles evaluate, so it prints the new one.
pub fn legacy_autocomplete(
    bin_name: &str,
    args: &[String],
    out: &mut dyn std::io::Write,
) -> std::io::Result<()> {
    let first = crate::early_intercept::nth_positional(args, 1);
    let second = crate::early_intercept::nth_positional(args, 2);
    if first == Some("script") {
        if let Some(shell) = second.and_then(parse_shell) {
            return write_registration(&shell.to_string(), bin_name, out);
        }
    }
    writeln!(
        out,
        "autocomplete has moved to: {bin_name} completion <shell>"
    )?;
    writeln!(
        out,
        "Completions now update themselves, so there is nothing to refresh."
    )?;
    if let Some(line) = first.and_then(|shell| setup_line(shell, bin_name)) {
        writeln!(out, "Set it up with: {line}")?;
    }
    Ok(())
}

const SETUP_PROMPT_STATE: &str = "completion-prompt";

/// What [`offer_setup`] did.
#[derive(Debug)]
pub enum SetupOffer {
    /// The user accepted and completion was added to their shell profile.
    Enabled(EnabledCompletion),
    /// Completion was already set up; nothing was asked.
    AlreadyEnabled,
    /// The user declined.
    Declined,
    /// Not asked: no terminal, CI, unknown shell, or asked before.
    NotAsked,
}

/// Offer to turn on tab completion, for a sign-in command to call once the
/// user is signed in:
///
/// ```text
/// Enable tab completion for zsh? [Y/n] y
/// Added to ~/.zshrc. Open a new terminal to use it.
/// ```
///
/// Asks only when a terminal is attached, the shell is bash, zsh, fish or
/// PowerShell,
/// and completion isn't already set up. Edits the shell profile only on
/// yes, never adds the setup twice, and records the answer so later
/// sign-ins don't ask again.
pub fn offer_setup(bin_name: &str) -> SetupOffer {
    use std::io::IsTerminal;
    if !std::io::stdin().is_terminal()
        || !std::io::stderr().is_terminal()
        || std::env::var_os("CI").is_some()
    {
        return SetupOffer::NotAsked;
    }
    let Some(shell) = detect_shell() else {
        return SetupOffer::NotAsked;
    };
    let Some(state) =
        crate::auth::oauth_common::config_dir().map(|d| d.join(bin_name).join(SETUP_PROMPT_STATE))
    else {
        return SetupOffer::NotAsked;
    };
    offer_setup_with(
        shell,
        bin_name,
        &state,
        &mut std::io::stdin().lock(),
        &mut std::io::stderr(),
        &|key| std::env::var_os(key),
        cfg!(target_os = "macos"),
        &|| registered_in_shell(shell, bin_name) == Some(true),
    )
}

fn offer_setup_with(
    shell: &str,
    bin_name: &str,
    state: &std::path::Path,
    input: &mut dyn std::io::BufRead,
    out: &mut dyn std::io::Write,
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    macos: bool,
    registered: &dyn Fn() -> bool,
) -> SetupOffer {
    if state.exists() {
        return SetupOffer::NotAsked;
    }
    let record = |answer: &str| {
        if let Some(dir) = state.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(state, format!("{answer}\n"));
    };
    if completion_enabled(shell, bin_name, env, macos) || registered() {
        record("enabled");
        return SetupOffer::AlreadyEnabled;
    }
    let _ = write!(out, "\nEnable tab completion for {shell}? [Y/n] ");
    let _ = out.flush();
    let mut answer = String::new();
    match input.read_line(&mut answer) {
        Ok(0) | Err(_) => {
            let _ = writeln!(out);
            return SetupOffer::NotAsked;
        }
        Ok(_) => {}
    }
    let help = format!("{bin_name} completion --help");
    if !matches!(
        answer.trim().to_ascii_lowercase().as_str(),
        "" | "y" | "yes"
    ) {
        let _ = writeln!(out, "Skipped. Set it up any time with: {help}");
        record("declined");
        return SetupOffer::Declined;
    }
    match enable_completion_with(shell, bin_name, env, macos) {
        Ok(enabled) => {
            let _ = writeln!(
                out,
                "Added to {}. Open a new terminal to use it.",
                display_path_with(&enabled.path, env)
            );
            record("enabled");
            SetupOffer::Enabled(enabled)
        }
        Err(e) => {
            let _ = writeln!(
                out,
                "Could not set up {shell} completion: {e}. Set it up any time with: {help}"
            );
            SetupOffer::NotAsked
        }
    }
}

/// Whether `shell` already loads completion for `bin_name` in new terminals.
fn completion_enabled(
    shell: &str,
    bin_name: &str,
    env: &dyn Fn(&str) -> Option<std::ffi::OsString>,
    macos: bool,
) -> bool {
    let Some(path) = completion_target(shell, bin_name, env, macos) else {
        return false;
    };
    if shell == "fish" {
        return path.exists();
    }
    read_startup_file(&path)
        .map(|(text, _)| mentions_completion(&text, bin_name, shell))
        .unwrap_or(false)
}

const PROBE_MARKER: &str = "__fern_completion_registered=";

/// Script that prints [`PROBE_MARKER`] followed by `1` when an interactive
/// `shell` has completion for `bin_name`, or `0` when it doesn't.
fn probe_script(shell: &str, bin_name: &str) -> Option<String> {
    let m = PROBE_MARKER;
    let bin = bin_name;
    Some(match shell {
        // compinit fills `_comps`, including `#compdef` files on `fpath`.
        "zsh" => format!("print -r -- \"{m}${{+_comps[{bin}]}}\""),
        // bash-completion loads most completions on first TAB, so load it now.
        "bash" => format!(
            "if declare -F _comp_load >/dev/null; then _comp_load {bin} >/dev/null 2>&1; \
             elif declare -F __load_completion >/dev/null; then __load_completion {bin} >/dev/null 2>&1; fi; \
             if complete -p {bin} >/dev/null 2>&1; then echo {m}1; else echo {m}0; fi"
        ),
        // fish autoloads `<bin>.fish` from `$fish_complete_path` on first TAB.
        "fish" => format!(
            "for d in $fish_complete_path; if test -f \"$d/{bin}.fish\"; echo {m}1; exit; end; end; \
             if complete -c {bin} | string length -q; echo {m}1; else; echo {m}0; end"
        ),
        // Only a registered completer offers the `completion` subcommand
        // bare; without one PowerShell completes file paths.
        "powershell" => format!(
            "$r = (TabExpansion2 -inputScript '{bin} completio' -cursorColumn {col}).CompletionMatches; \
             if ($r | Where-Object CompletionText -eq 'completion') {{ '{m}1' }} else {{ '{m}0' }}",
            col = bin.len() + " completio".len()
        ),
        _ => return None,
    })
}

fn probe_answer(line: &str) -> Option<bool> {
    // The marker may follow startup output that didn't end its line.
    let at = line.rfind(PROBE_MARKER)?;
    match line[at + PROBE_MARKER.len()..].trim() {
        "1" => Some(true),
        "0" => Some(false),
        _ => None,
    }
}

/// Whether a new interactive `shell` already has tab completion for
/// `bin_name`, however it was set up: a package manager, a plugin manager,
/// or a line in any startup file. Starts the shell to ask it, since that is
/// the only way to see setup outside the files [`enable_completion`] writes.
/// `None` when the shell can't be started or doesn't answer within 2 seconds.
pub fn registered_in_shell(shell: &str, bin_name: &str) -> Option<bool> {
    use std::io::BufRead;
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    // A startup file that runs `<CLI> completion` would probe again.
    let probing = probe_env_var(bin_name);
    if std::env::var_os(&probing).is_some() {
        return None;
    }
    let script = probe_script(shell, bin_name)?;
    // The same startup files as the shell `start_fresh_shell` opens.
    let (program, fresh_args) = fresh_shell(
        shell,
        std::env::var_os("SHELL").as_deref(),
        cfg!(target_os = "macos"),
    );
    let mut args = fresh_args.to_vec();
    if shell == "fish" {
        // So `status is-interactive` blocks in config.fish run.
        args.push("-i");
    }
    args.extend(["-c", script.as_str()]);
    let mut command = Command::new(program);
    command
        .args(&args)
        .env(&probing, "1")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    // A new session has no controlling terminal, so an interactive shell
    // can't take the terminal's foreground and leave it with a killed probe.
    #[cfg(unix)]
    unsafe {
        use std::os::unix::process::CommandExt;
        command.pre_exec(|| {
            libc::setsid();
            Ok(())
        });
    }
    let mut child = command.spawn().ok()?;
    let stdout = child.stdout.take()?;
    let (tx, rx) = std::sync::mpsc::channel();
    // Not joined: a daemon started by the user's startup files may hold the
    // pipe open after the shell exits.
    std::thread::spawn(move || {
        for line in std::io::BufReader::new(stdout).lines() {
            let Ok(line) = line else { break };
            if let Some(answer) = probe_answer(&line) {
                let _ = tx.send(answer);
                break;
            }
        }
    });
    let deadline = Instant::now() + Duration::from_secs(2);
    let answer = rx
        .recv_timeout(deadline.saturating_duration_since(Instant::now()))
        .ok();
    // Done either way; don't wait on the user's exit hooks.
    let _ = child.kill();
    let _ = child.wait();
    answer
}

fn probe_env_var(bin_name: &str) -> String {
    format!(
        "{}_COMPLETION_PROBE",
        bin_name.to_uppercase().replace(['-', '.'], "_")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(slice: &[&str]) -> Vec<String> {
        slice.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn completion_help_names_the_binary() {
        let help = completion_command("acme-cli")
            .render_long_help()
            .to_string();
        assert!(
            help.contains("echo 'source <(acme-cli completion zsh)' >> ~/.zshrc"),
            "{help}"
        );
        assert!(
            help.contains("~/.config/fish/completions/acme-cli.fish"),
            "{help}"
        );
        assert!(
            help.contains("Run the line for your shell once, then open a new terminal."),
            "{help}"
        );
        assert!(
            help.contains(
                "  powershell  New-Item -Force -ItemType Directory (Split-Path $PROFILE) | Out-Null; \
                 acme-cli completion powershell >> $PROFILE"
            ),
            "{help}"
        );
        assert!(help.contains("Or run `acme-cli completion`"), "{help}");
        assert!(!help.contains("<CLI>"), "{help}");
    }

    #[test]
    fn zsh_registration_loads_compinit_after_the_compdef_line() {
        let mut out = Vec::new();
        write_registration("zsh", "acme", &mut out).unwrap();
        let script = String::from_utf8(out).unwrap();
        let mut lines = script.lines();
        assert_eq!(lines.next(), Some("#compdef acme"));
        assert_eq!(
            lines.next(),
            Some("(( $+functions[compdef] )) || { autoload -Uz compinit && compinit }")
        );
    }

    #[test]
    fn field_list_completes_the_last_name() {
        let completer = field_list_candidates(vec![
            "sid".into(),
            "phoneNumber".into(),
            "phoneSid".into(),
            "status".into(),
        ]);
        let complete = |current: &str| -> Vec<String> {
            completer
                .complete(std::ffi::OsStr::new(current))
                .into_iter()
                .map(|c| c.get_value().to_string_lossy().into_owned())
                .collect()
        };
        assert_eq!(complete("ph"), ["phoneNumber", "phoneSid"]);
        assert_eq!(complete("sid,PH"), ["sid,phoneNumber", "sid,phoneSid"]);
        assert_eq!(
            complete("sid,status,"),
            ["sid,status,phoneNumber", "sid,status,phoneSid"]
        );
        assert_eq!(complete("+st"), ["+status"]);
        assert_eq!(complete("a"), ["all"]);
        assert!(complete("sid,a").is_empty());
    }

    #[test]
    fn setup_hint_gives_the_line_for_the_shell() {
        let hint = setup_hint("zsh", "acme").unwrap();
        assert!(
            hint.ends_with("\n  echo 'source <(acme completion zsh)' >> ~/.zshrc"),
            "{hint}"
        );
        assert!(setup_hint("elvish", "acme").is_none());
    }

    #[test]
    fn legacy_autocomplete_points_at_completion() {
        let mut out = Vec::new();
        legacy_autocomplete(
            "acme",
            &args(&["acme", "autocomplete", "--refresh-cache"]),
            &mut out,
        )
        .unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "autocomplete has moved to: acme completion <shell>\n\
             Completions now update themselves, so there is nothing to refresh.\n"
        );

        let mut out = Vec::new();
        legacy_autocomplete("acme", &args(&["acme", "autocomplete", "zsh"]), &mut out).unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(
            text.ends_with("Set it up with: echo 'source <(acme completion zsh)' >> ~/.zshrc\n"),
            "{text}"
        );

        let mut out = Vec::new();
        legacy_autocomplete(
            "acme",
            &args(&["acme", "autocomplete", "script", "zsh"]),
            &mut out,
        )
        .unwrap();
        let text = String::from_utf8(out).unwrap();
        assert!(text.contains("#compdef acme"), "{text}");
    }

    fn offer(
        home: &std::path::Path,
        state: &std::path::Path,
        answer: &str,
    ) -> (SetupOffer, String) {
        let mut out = Vec::new();
        let result = offer_setup_with(
            "zsh",
            "acme",
            state,
            &mut answer.as_bytes(),
            &mut out,
            &test_env(&[("HOME", home)]),
            false,
            &|| false,
        );
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn probe_answer_reads_only_the_marker_line() {
        assert_eq!(probe_answer("__fern_completion_registered=1"), Some(true));
        assert_eq!(
            probe_answer("__fern_completion_registered=0\n"),
            Some(false)
        );
        assert_eq!(probe_answer("Welcome back!"), None);
        assert_eq!(probe_answer("__fern_completion_registered="), None);
        assert_eq!(
            probe_answer("Last login: today__fern_completion_registered=1"),
            Some(true)
        );
    }

    #[cfg(unix)]
    fn probe_in(shell: &str, home: &std::path::Path, rc: Option<(&str, &str)>) -> Option<bool> {
        if std::process::Command::new(shell)
            .arg("-c")
            .arg("true")
            .stdin(std::process::Stdio::null())
            .status()
            .is_err()
        {
            return None;
        }
        if let Some((file, text)) = rc {
            let path = home.join(file);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        let script = probe_script(shell, "acme-probe").unwrap();
        let args = ["-i", "-c", script.as_str()];
        let out = std::process::Command::new(shell)
            .args(&args)
            .env_clear()
            .env("HOME", home)
            .env("PATH", "/usr/bin:/bin")
            .stdin(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .output()
            .ok()?;
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .find_map(probe_answer)
    }

    #[cfg(unix)]
    #[test]
    fn probe_sees_powershell_completion_registered_by_the_profile() {
        let Some(pwsh) = std::env::var_os("PATH").and_then(|paths| {
            std::env::split_paths(&paths)
                .map(|dir| dir.join("pwsh"))
                .find(|path| path.is_file())
        }) else {
            return;
        };
        let probe = |home: &std::path::Path| {
            let script = probe_script("powershell", "acme-probe").unwrap();
            let out = std::process::Command::new(&pwsh)
                .args(["-NoLogo", "-c", script.as_str()])
                .env_clear()
                .env("HOME", home)
                .env("PATH", "/usr/bin:/bin")
                .stdin(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .output()
                .ok()?;
            String::from_utf8_lossy(&out.stdout)
                .lines()
                .find_map(probe_answer)
        };
        let empty = tempfile::tempdir().unwrap();
        let Some(before) = probe(empty.path()) else {
            return;
        };
        assert!(!before);
        let set_up = tempfile::tempdir().unwrap();
        let dir = set_up.path().join(".config/powershell");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("profile.ps1"),
            "Register-ArgumentCompleter -Native -CommandName acme-probe -ScriptBlock {\n  \
             [System.Management.Automation.CompletionResult]::new('completion')\n}\n",
        )
        .unwrap();
        assert_eq!(probe(set_up.path()), Some(true));
    }

    #[cfg(unix)]
    #[test]
    fn probe_sees_completion_set_up_outside_the_default_file() {
        for (shell, rc) in [
            (
                "zsh",
                (
                    ".zshrc",
                    "autoload -Uz compinit && compinit -u\n_acme() {}\ncompdef _acme acme-probe\n",
                ),
            ),
            ("bash", (".bashrc", "complete -W 'a b' acme-probe\n")),
            (
                "fish",
                (
                    ".config/fish/completions/acme-probe.fish",
                    "complete -c acme-probe -a x\n",
                ),
            ),
            (
                "fish",
                (
                    ".config/fish/config.fish",
                    "if status is-interactive; complete -c acme-probe -a x; end\n",
                ),
            ),
        ] {
            let empty = tempfile::tempdir().unwrap();
            let Some(before) = probe_in(shell, empty.path(), None) else {
                continue;
            };
            assert!(!before, "{shell} without setup");
            let set_up = tempfile::tempdir().unwrap();
            assert_eq!(
                probe_in(shell, set_up.path(), Some(rc)),
                Some(true),
                "{shell}"
            );
        }
    }

    #[test]
    fn offer_setup_skips_when_the_shell_already_completes() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("cfg").join("acme").join(SETUP_PROMPT_STATE);
        let mut out = Vec::new();
        let result = offer_setup_with(
            "zsh",
            "acme",
            &state,
            &mut "y\n".as_bytes(),
            &mut out,
            &test_env(&[("HOME", dir.path())]),
            false,
            &|| true,
        );
        assert!(matches!(result, SetupOffer::AlreadyEnabled), "{result:?}");
        assert!(out.is_empty());
        assert!(!dir.path().join(".zshrc").exists());
        assert_eq!(std::fs::read_to_string(&state).unwrap(), "enabled\n");
    }

    #[test]
    fn offer_setup_enables_on_yes_and_asks_once() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join("cfg").join("acme").join(SETUP_PROMPT_STATE);
        let (result, out) = offer(dir.path(), &state, "\n");
        assert!(matches!(result, SetupOffer::Enabled(_)), "{result:?}");
        assert_eq!(
            out,
            "\nEnable tab completion for zsh? [Y/n] Added to ~/.zshrc. Open a new terminal to use it.\n"
        );
        let rc = std::fs::read_to_string(dir.path().join(".zshrc")).unwrap();
        assert!(mentions_completion(&rc, "acme", "zsh"), "{rc}");

        let (result, out) = offer(dir.path(), &state, "y\n");
        assert!(matches!(result, SetupOffer::NotAsked), "{result:?}");
        assert_eq!(out, "");
        assert_eq!(
            std::fs::read_to_string(dir.path().join(".zshrc")).unwrap(),
            rc
        );
    }

    #[test]
    fn offer_setup_records_a_decline() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().join(SETUP_PROMPT_STATE);
        let (result, out) = offer(dir.path(), &state, "n\n");
        assert!(matches!(result, SetupOffer::Declined), "{result:?}");
        assert!(
            out.ends_with("Skipped. Set it up any time with: acme completion --help\n"),
            "{out}"
        );
        assert!(!dir.path().join(".zshrc").exists());
        let (result, out) = offer(dir.path(), &state, "y\n");
        assert!(matches!(result, SetupOffer::NotAsked), "{result:?}");
        assert_eq!(out, "");
    }

    #[test]
    fn offer_setup_skips_the_question_when_already_enabled() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(".zshrc"), "source <(acme completion zsh)\n").unwrap();
        let state = dir.path().join(SETUP_PROMPT_STATE);
        let (result, out) = offer(dir.path(), &state, "y\n");
        assert!(matches!(result, SetupOffer::AlreadyEnabled), "{result:?}");
        assert_eq!(out, "");
        assert!(state.exists());
    }

    fn test_env(vars: &[(&str, &std::path::Path)]) -> impl Fn(&str) -> Option<OsString> {
        let vars: Vec<(String, OsString)> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.as_os_str().to_owned()))
            .collect();
        move |key| vars.iter().find(|(k, _)| k == key).map(|(_, v)| v.clone())
    }

    #[test]
    fn shell_is_read_from_the_shell_path() {
        assert_eq!(shell_from_path("/bin/zsh".as_ref()), Some("zsh"));
        assert_eq!(
            shell_from_path("/opt/homebrew/bin/bash".as_ref()),
            Some("bash")
        );
        assert_eq!(shell_from_path("/usr/bin/fish".as_ref()), Some("fish"));
        assert_eq!(
            shell_from_path("C:\\Program Files\\Git\\usr\\bin\\bash.exe".as_ref()),
            Some("bash")
        );
        assert_eq!(
            shell_from_path("/usr/local/bin/pwsh".as_ref()),
            Some("powershell")
        );
        assert_eq!(shell_from_path("/bin/sh".as_ref()), None);
        assert_eq!(shell_from_path("".as_ref()), None);
    }

    #[test]
    fn the_running_shell_is_the_nearest_shell_parent() {
        // pid → (parent, name)
        let tree = |procs: &'static [(u32, u32, &'static str)]| {
            move |pid: u32| {
                procs
                    .iter()
                    .find(|(p, _, _)| *p == pid)
                    .map(|(_, parent, name)| (*parent, name.to_string()))
            }
        };
        // bash started inside zsh: bash wins.
        let nested = tree(&[(30, 20, "acme"), (20, 10, "bash"), (10, 1, "-zsh")]);
        assert_eq!(running_shell(30, &nested), Some(Some("bash")));
        // npm's node launcher and pnpm's `sh` shim are skipped.
        let npm = tree(&[
            (40, 30, "acme"),
            (30, 20, "node"),
            (20, 10, "sh"),
            (10, 1, "/bin/zsh"),
        ]);
        assert_eq!(running_shell(40, &npm), Some(Some("zsh")));
        let fish = tree(&[(20, 10, "acme"), (10, 1, "/opt/homebrew/bin/fish")]);
        assert_eq!(running_shell(20, &fish), Some(Some("fish")));
        let pwsh = tree(&[(20, 10, "acme"), (10, 1, "pwsh")]);
        assert_eq!(running_shell(20, &pwsh), Some(Some("powershell")));
        let windows = tree(&[(20, 10, "acme.exe"), (10, 4, "powershell.exe")]);
        assert_eq!(running_shell(20, &windows), Some(Some("powershell")));
        // Another shell is running: don't set up the one in `$SHELL`.
        let nu = tree(&[(20, 10, "acme"), (10, 1, "nu")]);
        assert_eq!(running_shell(20, &nu), Some(None));
        // No shell above (an IDE task, cron): fall back to `$SHELL`.
        let none = tree(&[(20, 10, "acme"), (10, 1, "launchd")]);
        assert_eq!(running_shell(20, &none), None);
        assert_eq!(running_shell(20, &|_| None), None);
    }

    #[test]
    fn process_info_is_parsed() {
        assert_eq!(
            parse_proc_stat("123 (zsh) S 45 123 123 0 -1"),
            Some((45, "zsh".to_string()))
        );
        assert_eq!(
            parse_proc_stat("9 (my (odd) cli) R 7 9"),
            Some((7, "my (odd) cli".to_string()))
        );
        assert_eq!(parse_ps("  4567 -zsh\n"), Some((4567, "-zsh".to_string())));
        assert_eq!(
            parse_ps("1 /Applications/Visual Studio Code.app/Contents/MacOS/Electron"),
            Some((
                1,
                "/Applications/Visual Studio Code.app/Contents/MacOS/Electron".to_string()
            ))
        );
        assert_eq!(parse_ps(""), None);
        assert_eq!(shell_name("-zsh"), "zsh");
        assert_eq!(shell_name("/usr/local/bin/bash"), "bash");
    }

    #[test]
    fn this_process_tree_can_be_read() {
        if cfg!(unix) {
            assert!(process_info(std::process::id()).is_some());
        }
    }

    #[test]
    fn startup_snippet_wraps_the_binary() {
        for shell in ["zsh", "bash"] {
            let snippet = startup_snippet(shell, "acme");
            assert!(snippet.contains("  function acme {\n"), "{snippet}");
            assert!(
                snippet.contains("eval \"$(command acme completion)\""),
                "{snippet}"
            );
            assert!(snippet.contains("command acme \"$@\""), "{snippet}");
        }
        let fish = fish_wrapper("acme");
        assert!(fish.contains("function acme\n"), "{fish}");
        assert!(fish.contains("command acme completion | source"), "{fish}");
        assert!(fish.contains("command acme $argv"), "{fish}");
    }

    #[test]
    fn enabling_fish_writes_the_completion_and_the_wrapper() {
        let home = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let enabled = enable_completion_with("fish", "acme", &env, false).unwrap();
        assert!(!enabled.already_enabled);
        let fish = home.path().join(".config/fish");
        assert!(fish.join("completions/acme.fish").is_file());
        assert_eq!(
            std::fs::read_to_string(fish.join("functions/acme.fish")).unwrap(),
            fish_wrapper("acme")
        );
        assert!(
            enable_completion_with("fish", "acme", &env, false)
                .unwrap()
                .already_enabled
        );
    }

    #[test]
    fn completion_targets_each_shells_startup_file() {
        let home = std::path::Path::new("/home/u");
        let env = test_env(&[("HOME", home)]);
        let target = |shell, macos| completion_target(shell, "acme", &env, macos);
        assert_eq!(target("zsh", false), Some(home.join(".zshrc")));
        assert_eq!(target("bash", false), Some(home.join(".bashrc")));
        assert_eq!(target("bash", true), Some(home.join(".bash_profile")));
        let real_home = tempfile::tempdir().unwrap();
        let env_real = test_env(&[("HOME", real_home.path())]);
        std::fs::write(real_home.path().join(".profile"), "").unwrap();
        assert_eq!(
            completion_target("bash", "acme", &env_real, true),
            Some(real_home.path().join(".profile"))
        );
        std::fs::write(real_home.path().join(".bash_login"), "").unwrap();
        assert_eq!(
            completion_target("bash", "acme", &env_real, true),
            Some(real_home.path().join(".bash_login"))
        );
        assert_eq!(
            target("fish", false),
            Some(home.join(".config/fish/completions/acme.fish"))
        );
        let zdotdir = std::path::Path::new("/home/u/.config/zsh");
        let xdg = std::path::Path::new("/xdg");
        let env = test_env(&[
            ("HOME", home),
            ("ZDOTDIR", zdotdir),
            ("XDG_CONFIG_HOME", xdg),
        ]);
        assert_eq!(
            completion_target("zsh", "acme", &env, false),
            Some(zdotdir.join(".zshrc"))
        );
        assert_eq!(
            completion_target("fish", "acme", &env, false),
            Some(xdg.join("fish/completions/acme.fish"))
        );
        assert_eq!(
            completion_target("zsh", "acme", &test_env(&[]), false),
            None
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn enabling_powershell_creates_the_profile_and_its_folder() {
        let home = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let profile = home.path().join(".config/powershell/profile.ps1");
        assert!(!completion_enabled("powershell", "acme", &env, false));
        let first = enable_completion_with("powershell", "acme", &env, false).unwrap();
        assert_eq!(first.path, profile);
        assert!(!first.already_enabled);
        let text = std::fs::read_to_string(&profile).unwrap();
        assert_eq!(
            text,
            "# acme shell completion\n\
             if (Get-Command acme -CommandType Application -ErrorAction Ignore) {\n  \
             acme completion powershell | Out-String | Invoke-Expression\n\
             }\n"
        );
        assert!(completion_enabled("powershell", "acme", &env, false));
        let second = enable_completion_with("powershell", "acme", &env, false).unwrap();
        assert!(second.already_enabled);
        assert_eq!(std::fs::read_to_string(&profile).unwrap(), text);
    }

    #[cfg(not(windows))]
    #[test]
    fn enabling_keeps_a_utf16_profile_in_utf16() {
        let home = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let dir = home.path().join(".config/powershell");
        std::fs::create_dir_all(&dir).unwrap();
        let profile = dir.join("profile.ps1");
        let utf16 =
            |text: &str| -> Vec<u8> { text.encode_utf16().flat_map(u16::to_le_bytes).collect() };
        let mut bytes = vec![0xFF, 0xFE];
        bytes.extend(utf16("Set-Alias g git"));
        std::fs::write(&profile, &bytes).unwrap();
        let enabled = enable_completion_with("powershell", "acme", &env, false).unwrap();
        assert!(!enabled.already_enabled);
        let (text, is_utf16) = read_startup_file(&profile).unwrap();
        assert!(is_utf16);
        assert!(
            text.starts_with("Set-Alias g git\n\n# acme shell completion\n"),
            "{text}"
        );
        assert!(completion_enabled("powershell", "acme", &env, false));
        assert!(
            enable_completion_with("powershell", "acme", &env, false)
                .unwrap()
                .already_enabled
        );
    }

    #[test]
    fn utf32_startup_files_are_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("profile.ps1");
        std::fs::write(&path, [0xFF, 0xFE, 0, 0, b'a', 0, 0, 0]).unwrap();
        assert_eq!(
            read_startup_file(&path).unwrap_err().kind(),
            std::io::ErrorKind::InvalidData
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn powershell_profile_follows_xdg_config_home() {
        let home = tempfile::tempdir().unwrap();
        let xdg = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path()), ("XDG_CONFIG_HOME", xdg.path())]);
        assert_eq!(
            completion_target("powershell", "acme", &env, false),
            Some(xdg.path().join("powershell/profile.ps1"))
        );
    }

    #[cfg(not(windows))]
    #[test]
    fn powershell_setup_added_by_hand_counts_as_enabled() {
        let home = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let dir = home.path().join(".config/powershell");
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("profile.ps1"),
            "Register-ArgumentCompleter -Native -CommandName acme -ScriptBlock {}\n\
             # acme completion powershell | Out-String | Invoke-Expression\n",
        )
        .unwrap();
        assert!(!completion_enabled("powershell", "acme", &env, false));
        std::fs::write(
            dir.join("profile.ps1"),
            "acme completion powershell | Out-String | Invoke-Expression\n",
        )
        .unwrap();
        assert!(completion_enabled("powershell", "acme", &env, false));
    }

    #[test]
    fn enabling_appends_to_the_startup_file_once() {
        let home = tempfile::tempdir().unwrap();
        let rc = home.path().join(".zshrc");
        std::fs::write(&rc, "export EDITOR=vim").unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let first = enable_completion_with("zsh", "acme", &env, false).unwrap();
        assert_eq!(first.path, rc);
        assert!(!first.already_enabled);
        let second = enable_completion_with("zsh", "acme", &env, false).unwrap();
        assert!(second.already_enabled);
        let text = std::fs::read_to_string(&rc).unwrap();
        assert!(
            text.starts_with("export EDITOR=vim\n\n# acme shell completion\n"),
            "{text}"
        );
        assert_eq!(
            text.matches("source <(acme completion zsh)").count(),
            1,
            "{text}"
        );
    }

    #[test]
    fn enabling_bash_creates_the_startup_file() {
        let home = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let enabled = enable_completion_with("bash", "acme", &env, false).unwrap();
        assert!(!enabled.already_enabled);
        let text = std::fs::read_to_string(home.path().join(".bashrc")).unwrap();
        assert!(text.contains("eval \"$(acme completion bash)\""), "{text}");
    }

    #[test]
    fn a_hand_added_completion_line_counts_as_enabled() {
        let home = tempfile::tempdir().unwrap();
        let rc = home.path().join(".zshrc");
        std::fs::write(&rc, "source <(acme completion zsh)\n").unwrap();
        let env = test_env(&[("HOME", home.path())]);
        assert!(
            enable_completion_with("zsh", "acme", &env, false)
                .unwrap()
                .already_enabled
        );
        assert!(!mentions_completion(
            "source <(my-acme completion zsh)",
            "acme",
            "zsh"
        ));
        assert!(!mentions_completion(
            "source <(acme completion bash)",
            "acme",
            "zsh"
        ));
        assert!(!mentions_completion(
            "# source <(acme completion zsh)\nexport A=1 # acme completion zsh",
            "acme",
            "zsh"
        ));
        assert!(mentions_completion(
            "  source <(acme completion zsh) # completion",
            "acme",
            "zsh"
        ));
    }

    #[test]
    fn enabling_fish_writes_the_registration_script() {
        let home = tempfile::tempdir().unwrap();
        let env = test_env(&[("HOME", home.path())]);
        let enabled = enable_completion_with("fish", "acme", &env, false).unwrap();
        let mut expected = Vec::new();
        write_registration("fish", "acme", &mut expected).unwrap();
        assert_eq!(std::fs::read(&enabled.path).unwrap(), expected);
        assert!(
            enable_completion_with("fish", "acme", &env, false)
                .unwrap()
                .already_enabled
        );
    }

    fn sample_cli() -> Command {
        Command::new("my-cli")
            .arg(
                clap::Arg::new("verbose")
                    .long("verbose")
                    .global(true)
                    .action(clap::ArgAction::SetTrue),
            )
            .subcommand(
                Command::new("messages")
                    .about("Manage messages")
                    .subcommand(
                        Command::new("list")
                            .about("List messages")
                            .visible_aliases(["ls", "all"]),
                    )
                    .subcommand(Command::new("create").about("Create a message")),
            )
            .subcommand(Command::new("calls").about("Manage calls"))
            .subcommand(Command::new("secret").hide(true))
    }

    fn os(slice: &[&str]) -> Vec<OsString> {
        slice.iter().map(OsString::from).collect()
    }

    fn complete_fish(words: &[&str]) -> String {
        complete_fish_with(sample_cli(), words)
    }

    fn complete_fish_with(mut cmd: Command, words: &[&str]) -> String {
        let mut argv = os(&["my-cli", "--"]);
        argv.extend(os(words));
        let mut out = Vec::new();
        write_dynamic_completions("fish", &mut cmd, argv, &mut out).unwrap();
        String::from_utf8(out).unwrap()
    }

    #[test]
    fn dynamic_completion_offers_known_flag_values() {
        let cmd = Command::new("my-cli").arg(
            clap::Arg::new("format")
                .long("format")
                .add(value_candidates(&["json", "table"])),
        );
        let out = complete_fish_with(cmd.clone(), &["my-cli", "--format", ""]);
        assert_eq!(out.lines().collect::<Vec<_>>(), ["json", "table"], "{out}");
        let out = complete_fish_with(cmd, &["my-cli", "--format=t"]);
        assert_eq!(out.trim(), "--format=table", "{out}");
    }

    #[test]
    fn complete_env_var_is_namespaced_by_binary() {
        assert_eq!(complete_env_var("my-cli"), "MY_CLI_COMPLETE");
        assert_eq!(complete_env_var("twilio"), "TWILIO_COMPLETE");
    }

    #[test]
    fn flag_value_naming_a_subcommand_is_read_as_the_value() {
        let cli = || {
            sample_cli().arg(
                clap::Arg::new("profile")
                    .long("profile")
                    .short('p')
                    .global(true)
                    .action(clap::ArgAction::Set),
            )
        };
        let group = complete_fish_with(cli(), &["my-cli", "messages", ""]);
        for words in [
            &["my-cli", "messages", "--profile", "list", ""][..],
            &["my-cli", "messages", "-p", "list", ""],
            &["my-cli", "--profile", "messages", "messages", ""],
            &["my-cli", "messages", "--profile=list", ""],
        ] {
            assert_eq!(complete_fish_with(cli(), words), group, "{words:?}");
        }
        let leaf = complete_fish_with(cli(), &["my-cli", "messages", "list", ""]);
        assert_ne!(leaf, group);
        assert_eq!(
            complete_fish_with(cli(), &["my-cli", "messages", "--verbose", "list", ""]),
            leaf,
            "flags without a value must not swallow the next word"
        );
        assert_eq!(
            complete_fish_with(cli(), &["my-cli", "--profile", "x", "messages", "list", ""]),
            leaf
        );
    }

    #[test]
    fn dynamic_completion_lists_top_level_subcommands() {
        let out = complete_fish(&["my-cli", ""]);
        assert!(out.contains("messages\tManage messages"), "{out}");
        assert!(out.contains("calls\tManage calls"), "{out}");
        assert!(
            !out.contains("secret"),
            "hidden commands must not be offered: {out}"
        );
        assert!(
            !out.contains("list"),
            "nested commands must not leak to the root: {out}"
        );
    }

    #[test]
    fn dynamic_completion_lists_nested_subcommands_by_prefix() {
        let out = complete_fish(&["my-cli", "messages", "cr"]);
        assert_eq!(
            out.lines().collect::<Vec<_>>(),
            vec!["create\tCreate a message"]
        );
    }

    #[test]
    fn dynamic_completion_offers_global_flags() {
        let out = complete_fish(&["my-cli", "messages", "list", "--ver"]);
        assert!(out.contains("--verbose"), "{out}");
    }

    fn values(out: &str) -> Vec<&str> {
        out.lines().map(|l| l.split('\t').next().unwrap()).collect()
    }

    #[test]
    fn dynamic_completion_lists_only_subcommands_while_choosing_one() {
        assert_eq!(
            values(&complete_fish(&["my-cli", ""])),
            vec!["messages", "calls"]
        );
        assert_eq!(
            values(&complete_fish(&["my-cli", "--verbose", "messages", ""])),
            vec!["list", "create"]
        );
    }

    #[test]
    fn dynamic_completion_lists_subcommands_under_their_real_name() {
        let out = complete_fish(&["my-cli", "messages", ""]);
        assert!(out.contains("list\tList messages"), "{out}");
        assert!(!out.contains("ls") && !out.contains("all"), "{out}");
    }

    #[test]
    fn dynamic_completion_still_completes_typed_aliases() {
        assert_eq!(
            values(&complete_fish(&["my-cli", "messages", "a"])),
            vec!["all"]
        );
        assert_eq!(
            values(&complete_fish(&["my-cli", "ls"])),
            Vec::<&str>::new()
        );
        assert_eq!(
            values(&complete_fish(&["my-cli", "messages", "ls", "--ver"])),
            vec!["--verbose"]
        );
    }

    #[test]
    fn dynamic_completion_offers_aliases_whose_command_name_does_not_match() {
        let cli = || {
            Command::new("my-cli").subcommand(
                Command::new("serverless")
                    .subcommand(Command::new("deploy"))
                    .subcommand(Command::new("delete"))
                    .subcommand(Command::new("start").visible_aliases(["dev", "run"])),
            )
        };
        let complete = |w: &str| {
            complete_fish_with(cli(), &["my-cli", "serverless", w])
                .lines()
                .map(|l| l.split('\t').next().unwrap().to_string())
                .collect::<Vec<_>>()
        };
        assert_eq!(complete(""), vec!["deploy", "delete", "start"]);
        assert_eq!(complete("de"), vec!["deploy", "delete", "dev"]);
        assert_eq!(complete("dev"), vec!["dev"]);
        assert_eq!(complete("r"), vec!["run"]);
        assert_eq!(complete("st"), vec!["start"]);
    }

    #[test]
    fn dynamic_completion_offers_flags_once_dash_is_typed() {
        let out = complete_fish(&["my-cli", "messages", "--"]);
        assert!(out.contains("--verbose"), "{out}");
        assert!(out.contains("--help"), "{out}");
    }

    #[test]
    fn short_description_keeps_the_first_sentence_within_the_limit() {
        assert_eq!(short_description("Print help"), "Print help");
        assert_eq!(
            short_description("Create a project. Runs the wizard.\nMore text"),
            "Create a project"
        );
        assert_eq!(
            short_description(
                "List Services, environments, builds, Functions, Assets or variables"
            ),
            "List Services, environments, builds, Functions…"
        );
        assert!(short_description(&"é".repeat(80)).chars().count() <= MAX_COMPLETION_DESCRIPTION);
    }

    #[test]
    fn dynamic_completion_shortens_descriptions() {
        let cli =
            Command::new("my-cli").subcommand(Command::new("list").about(
                "List Services, environments, builds, Functions, Assets or variables. Extra.",
            ));
        let out = complete_fish_with(cli, &["my-cli", ""]);
        assert!(
            out.contains("list\tList Services, environments, builds, Functions…"),
            "{out}"
        );
    }

    #[test]
    fn completion_focus_word_follows_the_first_word() {
        let focus = |w: &[&str]| {
            let mut argv = os(&["my-cli", "--", "my-cli"]);
            argv.extend(os(w));
            completion_focus_word("fish", &argv)
        };
        assert_eq!(focus(&["core", ""]), Some(Some("core".to_string())));
        assert_eq!(
            focus(&["core", "messages", "li"]),
            Some(Some("core".to_string()))
        );
        assert_eq!(focus(&["co"]), Some(None));
        assert_eq!(focus(&[""]), Some(None));
        assert_eq!(focus(&["-"]), None);
        assert_eq!(focus(&["--profile", "prod", ""]), None);
        assert_eq!(completion_focus_word("fish", &os(&["my-cli"])), None);
    }

    #[test]
    fn tidy_tolerates_out_of_range_index() {
        let words = os(&["my-cli", "messages", ""]);
        for index in [0, 99] {
            let cmd = tidy_for_completion(sample_cli(), &words, index);
            assert!(cmd.find_subcommand("messages").is_some());
        }
    }

    #[test]
    fn dynamic_completion_leaves_the_caller_with_the_full_tree() {
        let mut cmd = sample_cli();
        let mut out = Vec::new();
        write_dynamic_completions(
            "fish",
            &mut cmd,
            os(&["my-cli", "--", "my-cli", ""]),
            &mut out,
        )
        .unwrap();
        assert_eq!(cmd.get_name(), "my-cli");
        assert!(cmd.find_subcommand("messages").is_some());
    }

    #[test]
    fn dynamic_completion_tidies_an_already_built_tree() {
        let mut cmd = sample_cli();
        cmd.build();
        assert_eq!(
            values(&complete_fish_with(
                cmd.clone(),
                &["my-cli", "messages", ""]
            )),
            vec!["list", "create"]
        );
        let out = complete_fish_with(cmd, &["my-cli", "messages", "--"]);
        assert!(out.contains("--verbose") && out.contains("--help"), "{out}");
    }

    #[test]
    fn dynamic_completion_offers_flags_on_leaf_commands() {
        let out = complete_fish(&["my-cli", "messages", "list", ""]);
        assert!(out.contains("--verbose"), "{out}");
    }

    #[test]
    fn dynamic_completion_keeps_help_subcommand_working() {
        assert_eq!(
            values(&complete_fish(&["my-cli", "he"])),
            Vec::<&str>::new()
        );
        assert_eq!(
            values(&complete_fish(&["my-cli", "help", "m"])),
            vec!["messages"]
        );
    }

    #[test]
    fn dynamic_completion_without_words_emits_registration() {
        let mut out = Vec::new();
        write_dynamic_completions("bash", &mut sample_cli(), os(&["my-cli"]), &mut out).unwrap();
        assert!(String::from_utf8(out).unwrap().contains("MY_CLI_COMPLETE"));
    }

    #[test]
    fn registration_is_small_and_calls_back_into_binary() {
        for shell in ["bash", "zsh", "fish", "powershell", "elvish"] {
            let mut out = Vec::new();
            write_registration(shell, "my-cli", &mut out).unwrap();
            let script = String::from_utf8(out).unwrap();
            assert!(script.contains("MY_CLI_COMPLETE"), "{shell}: {script}");
            assert!(script.contains("my-cli"), "{shell}: {script}");
            assert!(
                script.len() < 8 * 1024,
                "{shell} script should not embed the command tree"
            );
        }
    }

    #[test]
    fn zsh_registration_supports_fpath_autoload() {
        let mut out = Vec::new();
        write_registration("zsh", "my-cli", &mut out).unwrap();
        let script = String::from_utf8(out).unwrap();
        assert!(script.starts_with("#compdef my-cli"), "{script}");
        assert!(
            script.contains("compdef _clap_dynamic_completer_my_cli my-cli"),
            "{script}"
        );
        assert!(
            script.contains("zstyle ':completion:*:*:my-cli:*' last-prompt false"),
            "{script}"
        );
        assert!(
            script.contains(
                "if [[ ${funcstack[1]-} == _* ]] && (( ${+compstate} )); then\n    _clap_dynamic_completer_my_cli \"$@\"\nfi"
            ),
            "{script}"
        );
    }

    #[test]
    fn zsh_last_prompt_style_matches_bin_name_literally() {
        assert_eq!(zsh_pattern_literal("my-cli_2.0+x"), "my-cli_2.0+x");
        assert_eq!(zsh_pattern_literal("a*b:c"), "a\\*b[:]c");
        assert_eq!(zsh_pattern_literal("it's"), "it'\\''s");
    }

    #[test]
    fn registration_rejects_unknown_shell() {
        let mut out = Vec::new();
        assert!(write_registration("tcsh", "my-cli", &mut out).is_err());
    }

    #[test]
    fn wants_completion_detects_subcommand() {
        assert!(wants_completion(&args(&["box", "completion", "bash"])));
        assert!(wants_completion(&args(&["box", "completion", "zsh"])));
    }

    #[test]
    fn wants_completion_false_for_normal_commands() {
        assert!(!wants_completion(&args(&["box", "files", "get"])));
        assert!(!wants_completion(&args(&["box", "--help"])));
    }

    #[test]
    fn wants_completion_false_when_nested() {
        assert!(!wants_completion(&args(&[
            "box",
            "files",
            "completion",
            "bash"
        ])));
    }

    #[test]
    fn wants_completion_false_when_flag_value() {
        assert!(!wants_completion(&args(&[
            "box",
            "--base-url",
            "completion",
            "files",
        ])));
    }

    #[test]
    fn wants_completion_true_after_eq_flag() {
        assert!(wants_completion(&args(&[
            "box",
            "--base-url=http://localhost",
            "completion",
            "bash",
        ])));
    }

    #[test]
    fn wants_completion_with_boolean_flag() {
        // --dry-run is a boolean flag (SetTrue) and must NOT consume the
        // next token; "completion" is the subcommand, not the flag's value.
        assert!(wants_completion(&args(&[
            "box",
            "--dry-run",
            "completion",
            "bash",
        ])));
    }

    #[test]
    fn wants_completion_with_multiple_boolean_flags() {
        assert!(wants_completion(&args(&[
            "box",
            "--dry-run",
            "--no-retry",
            "completion",
            "zsh",
        ])));
    }

    #[test]
    fn parse_shell_valid() {
        assert_eq!(parse_shell("bash"), Some(Shell::Bash));
        assert_eq!(parse_shell("zsh"), Some(Shell::Zsh));
        assert_eq!(parse_shell("fish"), Some(Shell::Fish));
        assert_eq!(parse_shell("powershell"), Some(Shell::PowerShell));
        assert_eq!(parse_shell("elvish"), Some(Shell::Elvish));
    }

    #[test]
    fn parse_shell_rejects_uppercase() {
        // parse_shell must be case-sensitive, matching clap's value_parser.
        assert_eq!(parse_shell("BASH"), None);
        assert_eq!(parse_shell("Zsh"), None);
        assert_eq!(parse_shell("FISH"), None);
    }

    #[test]
    fn parse_shell_invalid() {
        assert_eq!(parse_shell("nushell"), None);
        assert_eq!(parse_shell(""), None);
    }

    #[test]
    fn fresh_shell_uses_shell_env_when_it_matches() {
        let (program, args) = fresh_shell("zsh", Some(std::ffi::OsStr::new("/opt/bin/zsh")), false);
        assert_eq!(program, "/opt/bin/zsh");
        assert_eq!(args, ["-i"]);
        let (program, _) = fresh_shell("bash", Some(std::ffi::OsStr::new("/bin/zsh")), false);
        assert_eq!(program, "bash");
        let (program, _) = fresh_shell("fish", None, false);
        assert_eq!(program, "fish");
    }

    #[test]
    fn fresh_shell_args_match_where_setup_is_saved() {
        assert_eq!(fresh_shell("bash", None, true).1, ["-l", "-i"]);
        assert_eq!(fresh_shell("bash", None, false).1, ["-i"]);
        assert!(fresh_shell("fish", None, true).1.is_empty());
        assert_eq!(fresh_shell("powershell", None, false).1, ["-NoLogo"]);
        let (program, _) = fresh_shell(
            "powershell",
            Some(std::ffi::OsStr::new("/usr/bin/pwsh")),
            false,
        );
        assert_eq!(program, "/usr/bin/pwsh");
    }

    #[test]
    fn split_command_line_keeps_quoted_paths_whole() {
        assert_eq!(
            split_command_line(r#""C:\Program Files\PowerShell\7\pwsh.exe" -NoLogo"#),
            [r"C:\Program Files\PowerShell\7\pwsh.exe", "-NoLogo"]
        );
        assert!(!interactive_args(&split_command_line(
            r#"powershell.exe -File "C:\my scripts\setup.ps1""#
        )));
        assert!(interactive_args(&split_command_line("pwsh.exe")));
    }

    #[test]
    fn fresh_shell_env_var_is_a_valid_name() {
        assert_eq!(
            fresh_shell_env_var("twilio-cli"),
            "TWILIO_CLI_COMPLETION_SHELL"
        );
    }

    #[test]
    fn interactive_args_reject_scripts_and_commands() {
        let args = |v: &[&str]| v.iter().map(|a| a.to_string()).collect::<Vec<_>>();
        for ok in [
            &["-zsh"][..],
            &["zsh"],
            &["bash", "-l", "-i"],
            &["bash", "--login"],
            &["fish", "-l"],
            &["pwsh", "-NoLogo"],
            &[
                r"C:\Program Files\PowerShell\7\pwsh.exe",
                "-NoExit",
                "-Command",
                ". shellIntegration.ps1",
            ],
            &["powershell.exe", "-noe", "-c", ". shellIntegration.ps1"],
        ] {
            assert!(interactive_args(&args(ok)), "{ok:?}");
        }
        for script in [
            &["bash", "setup.sh"][..],
            &["zsh", "-c", "twilio completion"],
            &["bash", "-lc", "twilio completion"],
            &["fish", "--command", "twilio completion"],
            &["bash", "--", "setup.sh"],
            &["pwsh", "-File", "setup.ps1"],
            &["powershell.exe", "-Command", "acme completion"],
            &["bash", "-noexit", "-c", "acme completion"],
        ] {
            assert!(!interactive_args(&args(script)), "{script:?}");
        }
    }
}
