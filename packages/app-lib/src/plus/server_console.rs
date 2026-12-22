//! Runs a server pack Pawrinth made, with its console in the app. Only the folder
//! Pawrinth last made for an instance is run, so nothing else can be started this way.
//! The Minecraft EULA is accepted only when someone clicks I agree.
//!
//! shortcut: a server still running when Pawrinth quits keeps running without a
//! console; stopping servers on quit needs a hook in the app's exit.

use crate::ErrorKind;
use crate::State;
use anyhow::bail;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncWriteExt, BufReader};
use tokio::process::{ChildStdin, Command};
use tokio::sync::Notify;

const MADE_FILE: &str = "server-packs.json";
const MAX_LINES: usize = 2000;
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

#[derive(Clone, Debug, Serialize, Deserialize)]
struct Made {
    folder: PathBuf,
    java_version: Option<u32>,
}

#[derive(Default)]
struct Console {
    lines: VecDeque<String>,
    /// The number of the first line kept.
    first: u64,
    running: bool,
    stdin: Option<Arc<tokio::sync::Mutex<ChildStdin>>>,
    kill: Option<Arc<Notify>>,
}

impl Console {
    fn push(&mut self, line: String) {
        if self.lines.len() == MAX_LINES {
            self.lines.pop_front();
            self.first += 1;
        }
        self.lines.push_back(line);
    }
}

static MADE: LazyLock<tokio::sync::Mutex<()>> =
    LazyLock::new(|| tokio::sync::Mutex::new(()));
static CONSOLES: LazyLock<Mutex<HashMap<String, Console>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

fn consoles() -> std::sync::MutexGuard<'static, HashMap<String, Console>> {
    CONSOLES.lock().unwrap_or_else(PoisonError::into_inner)
}

#[derive(Clone, Debug, Serialize)]
pub struct ConsoleStatus {
    /// The server pack Pawrinth last made for the instance, if it's still there.
    pub folder: Option<String>,
    pub running: bool,
    pub needs_eula: bool,
    /// The lines from number `since` on.
    pub lines: Vec<String>,
    /// The number to ask from next time.
    pub next: u64,
}

async fn read_made(state: &State) -> HashMap<String, Made> {
    match tokio::fs::read(state.directories.config_dir.join(MADE_FILE)).await {
        Ok(bytes) => serde_json::from_slice(&bytes).unwrap_or_default(),
        Err(_) => HashMap::new(),
    }
}

/// Remembers the server pack just made for an instance, so its console can run it.
pub(super) async fn remember(
    instance_id: &str,
    folder: &Path,
    java_version: Option<u32>,
    state: &State,
) -> crate::Result<()> {
    let _guard = MADE.lock().await;
    let mut made = read_made(state).await;
    made.insert(
        instance_id.to_string(),
        Made {
            folder: folder.to_path_buf(),
            java_version,
        },
    );
    crate::util::io::write(
        state.directories.config_dir.join(MADE_FILE),
        serde_json::to_vec(&made)?,
    )
    .await?;
    Ok(())
}

async fn made_for(instance_id: &str, state: &State) -> Option<Made> {
    read_made(state)
        .await
        .remove(instance_id)
        .filter(|made| made.folder.join(script_name()).is_file())
}

fn script_name() -> &'static str {
    if cfg!(windows) {
        "start.bat"
    } else {
        "start.sh"
    }
}

fn eula_accepted(text: &str) -> bool {
    text.lines()
        .any(|line| line.trim().eq_ignore_ascii_case("eula=true"))
}

async fn needs_eula(folder: &Path) -> bool {
    !tokio::fs::read_to_string(folder.join("eula.txt"))
        .await
        .is_ok_and(|text| eula_accepted(&text))
}

pub async fn status(
    instance_id: &str,
    since: u64,
) -> crate::Result<ConsoleStatus> {
    let state = State::get().await?;
    let made = made_for(instance_id, &state).await;
    let needs_eula = match &made {
        Some(made) => needs_eula(&made.folder).await,
        None => false,
    };
    let consoles = consoles();
    let console = consoles.get(instance_id);
    let (lines, next, running) =
        console.map_or((Vec::new(), 0, false), |console| {
            let skip = since.saturating_sub(console.first) as usize;
            (
                console.lines.iter().skip(skip).cloned().collect(),
                console.first + console.lines.len() as u64,
                console.running,
            )
        });
    Ok(ConsoleStatus {
        folder: made.map(|made| made.folder.to_string_lossy().into_owned()),
        running,
        needs_eula,
        lines,
        next,
    })
}

/// Writes `eula=true`, after someone agreed to the Minecraft EULA in the app.
pub async fn accept_eula(instance_id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    let Some(made) = made_for(instance_id, &state).await else {
        bail!(ErrorKind::InputError(
            "make a server pack first".to_string()
        ));
    };
    tokio::fs::write(
        made.folder.join("eula.txt"),
        "# Agreed to in Pawrinth: https://aka.ms/MinecraftEULA\neula=true\n",
    )
    .await?;
    Ok(())
}

/// Drops terminal colour codes such as `ESC[32m`, which some mods print and the
/// console would otherwise show as `[32m`.
fn without_colour_codes(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c != '\u{1b}' {
            kept.push(c);
        } else if chars.clone().next() == Some('[') {
            chars
                .by_ref()
                .find(|c| ('@'..='~').contains(c) && *c != '[');
        }
    }
    kept
}

async fn read_lines(instance_id: String, output: impl AsyncRead + Unpin) {
    let mut reader = BufReader::new(output);
    let mut line = Vec::new();
    while reader
        .read_until(b'\n', &mut line)
        .await
        .is_ok_and(|read| read > 0)
    {
        let text =
            without_colour_codes(String::from_utf8_lossy(&line).trim_end());
        if let Some(console) = consoles().get_mut(&instance_id) {
            console.push(text);
        }
        line.clear();
    }
}

pub async fn start(instance_id: &str) -> crate::Result<()> {
    let state = State::get().await?;
    let Some(made) = made_for(instance_id, &state).await else {
        bail!(ErrorKind::InputError(
            "make a server pack first".to_string()
        ));
    };
    if needs_eula(&made.folder).await {
        bail!(ErrorKind::InputError(
            "agree to the Minecraft EULA first".to_string()
        ));
    }
    if consoles()
        .get(instance_id)
        .is_some_and(|console| console.running)
    {
        return Ok(());
    }

    let mut path = std::env::var_os("PATH").unwrap_or_default();
    if let Some(major) = made.java_version {
        let java = match crate::state::JavaVersion::get(major, &state.pool)
            .await?
        {
            Some(java) if Path::new(&java.path).is_file() => {
                PathBuf::from(java.path)
            }
            _ => {
                crate::api::jre::auto_install_java_with_loading(major, false)
                    .await?
            }
        };
        if let Some(bin) = java.parent() {
            let mut paths = vec![bin.to_path_buf()];
            paths.extend(std::env::split_paths(&path));
            path = std::env::join_paths(paths)?;
        }
    }

    let mut command = if cfg!(windows) {
        let mut command = Command::new("cmd");
        command.args(["/D", "/C", script_name()]);
        command
    } else {
        let mut command = Command::new("sh");
        command.arg(script_name());
        command
    };
    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);
    let mut child = command
        .current_dir(&made.folder)
        .env("PATH", path)
        .env("PAWRINTH_CONSOLE", "1")
        // Set, it stops `cmd` finding `start.bat` and Forge's `run.bat` in the folder.
        .env_remove("NoDefaultCurrentDirectoryInExePath")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let kill = Arc::new(Notify::new());
    consoles().insert(
        instance_id.to_string(),
        Console {
            running: true,
            stdin: child
                .stdin
                .take()
                .map(|stdin| Arc::new(tokio::sync::Mutex::new(stdin))),
            kill: Some(kill.clone()),
            ..Console::default()
        },
    );
    if let Some(stdout) = child.stdout.take() {
        tokio::spawn(read_lines(instance_id.to_string(), stdout));
    }
    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(read_lines(instance_id.to_string(), stderr));
    }
    let instance_id = instance_id.to_string();
    tokio::spawn(async move {
        let pid = child.id();
        let status = tokio::select! {
            status = child.wait() => status,
            () = kill.notified() => {
                kill_tree(&mut child, pid).await;
                child.wait().await
            }
        };
        if let Some(console) = consoles().get_mut(&instance_id) {
            console.running = false;
            console.stdin = None;
            console.kill = None;
            console.push(match status.ok().and_then(|status| status.code()) {
                Some(code) => {
                    format!("[Pawrinth] The server stopped (exit code {code}).")
                }
                None => "[Pawrinth] The server stopped.".to_string(),
            });
        }
    });
    Ok(())
}

/// Ends the script and the Java it started, which Windows doesn't end with it.
async fn kill_tree(child: &mut tokio::process::Child, pid: Option<u32>) {
    #[cfg(windows)]
    if let Some(pid) = pid {
        let mut taskkill = Command::new("taskkill");
        taskkill
            .args(["/T", "/F", "/PID", &pid.to_string()])
            .creation_flags(CREATE_NO_WINDOW)
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        if taskkill.status().await.is_ok_and(|status| status.success()) {
            return;
        }
    }
    let _ = pid;
    let _ = child.start_kill();
}

/// Types a line into the server's console. `stop` also closes the input, so a start
/// script that waits for a key afterwards ends too.
pub async fn send(instance_id: &str, line: &str) -> crate::Result<()> {
    let line = line.trim();
    let stdin = consoles()
        .get(instance_id)
        .and_then(|console| console.stdin.clone());
    let Some(stdin) = stdin else {
        bail!(ErrorKind::InputError(
            "the server isn't running".to_string()
        ));
    };
    stdin
        .lock()
        .await
        .write_all(format!("{line}\n").as_bytes())
        .await?;
    if line.eq_ignore_ascii_case("stop")
        && let Some(console) = consoles().get_mut(instance_id)
    {
        console.stdin = None;
        console.push("[Pawrinth] Stopping the server…".to_string());
    }
    Ok(())
}

/// Ends the server at once, for one that doesn't stop when asked.
pub fn force_stop(instance_id: &str) {
    if let Some(kill) = consoles()
        .get(instance_id)
        .and_then(|console| console.kill.clone())
    {
        kill.notify_one();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_an_agreed_eula_counts() {
        assert!(eula_accepted("#comment\neula=true\n"));
        assert!(eula_accepted("eula=TRUE"));
        assert!(!eula_accepted("eula=false\n"));
        assert!(!eula_accepted("#eula=true"));
    }

    #[test]
    fn colour_codes_are_left_out() {
        assert_eq!(
            without_colour_codes("[\u{1b}[32mINFO\u{1b}[0m] (sable) ready"),
            "[INFO] (sable) ready"
        );
        assert_eq!(
            without_colour_codes("\u{1b}[1;31mred\u{1b}[m [plain]"),
            "red [plain]"
        );
    }

    #[test]
    fn the_console_keeps_only_the_newest_lines() {
        let mut console = Console::default();
        for number in 0..MAX_LINES + 5 {
            console.push(number.to_string());
        }
        assert_eq!(console.lines.len(), MAX_LINES);
        assert_eq!(console.first, 5);
        assert_eq!(console.lines.front().map(String::as_str), Some("5"));
    }
}
