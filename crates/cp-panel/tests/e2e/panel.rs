use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

pub const WAIT: Duration = Duration::from_secs(30);
const READY_MARK: &str = "cp-e2e-ready-";

pub fn poll<T>(within: Duration, mut ask: impl FnMut() -> Option<T>) -> Option<T> {
    let deadline = Instant::now() + within;
    loop {
        if let Some(found) = ask() {
            return Some(found);
        }
        if Instant::now() >= deadline {
            return None;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}

pub fn until<T>(what: &str, ask: impl FnMut() -> Option<T>) -> T {
    poll(WAIT, ask).unwrap_or_else(|| panic!("gave up waiting for {what}"))
}

fn panel_exe() -> PathBuf {
    std::env::var_os("CP_PANEL_BIN").map_or_else(
        || PathBuf::from(env!("CARGO_BIN_EXE_cp-panel")),
        PathBuf::from,
    )
}

pub struct Sandbox {
    root: tempfile::TempDir,
}

impl Sandbox {
    pub fn new() -> Self {
        let root = tempfile::Builder::new()
            .prefix("cp-e2e-")
            .tempdir()
            .expect("a scratch folder");
        for sub in ["home", "temp", "signals"] {
            std::fs::create_dir_all(root.path().join(sub)).expect("a scratch subfolder");
        }
        Self { root }
    }

    pub fn path(&self) -> &Path {
        self.root.path()
    }

    pub fn db(&self) -> PathBuf {
        self.path().join("history").join("history.db")
    }

    pub fn signals(&self) -> PathBuf {
        self.path().join("signals")
    }

    #[cfg(target_os = "windows")]
    pub fn data_dir(&self) -> PathBuf {
        self.path().join("home").join(".copanda")
    }

    #[cfg(target_os = "macos")]
    pub fn data_dir(&self) -> PathBuf {
        self.path()
            .join("home")
            .join("Library")
            .join("Application Support")
            .join("CopyPaste")
    }

    pub fn log(&self) -> PathBuf {
        self.data_dir().join("logs").join("cp-panel.log")
    }

    pub fn log_text(&self) -> String {
        std::fs::read_to_string(self.log()).unwrap_or_default()
    }

    pub fn command(&self) -> Command {
        let mut command = Command::new(panel_exe());
        let home = self.path().join("home");
        let temp = self.path().join("temp");
        command
            .env("TEMP", &temp)
            .env("TMP", &temp)
            .env("TMPDIR", &temp)
            .env("CP_PANEL_SIGNALS", self.signals())
            .env("RUST_BACKTRACE", "1");
        #[cfg(target_os = "windows")]
        command
            .env("LOCALAPPDATA", &home)
            .env("APPDATA", home.join("roaming"))
            .env("USERPROFILE", &home);
        #[cfg(target_os = "macos")]
        command.env("HOME", &home);
        command
    }

    pub fn start(&self) -> Panel {
        self.start_over(&self.db())
    }

    pub fn start_over(&self, db: &Path) -> Panel {
        let mut command = self.command();
        command.arg("--serve").arg("--db").arg(db);
        let mut panel = Panel::spawn(command, db, self.log());
        panel.ready();
        panel
    }

    pub fn artifacts(&self) -> Option<PathBuf> {
        std::env::var_os("CP_E2E_KEEP").map(PathBuf::from)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let Some(keep) = self.artifacts() else {
            return;
        };
        static TURN: AtomicU32 = AtomicU32::new(0);
        let name = format!(
            "{}-{}.log",
            std::process::id(),
            TURN.fetch_add(1, Ordering::Relaxed)
        );
        let _ = std::fs::create_dir_all(&keep);
        let _ = std::fs::copy(self.log(), keep.join(name));
    }
}

const NOTED_LINES: usize = 20;

fn noted(log: &Path) -> String {
    let Ok(text) = std::fs::read_to_string(log) else {
        return format!("(nothing was noted at {})", log.display());
    };
    let lines: Vec<&str> = text.lines().collect();
    lines[lines.len().saturating_sub(NOTED_LINES)..].join(
        "
",
    )
}

pub struct Panel {
    child: Child,
    stdin: Option<ChildStdin>,
    said: Arc<Mutex<Vec<String>>>,
    closed: Arc<AtomicUsize>,
    db: PathBuf,
    log: PathBuf,
}

const STREAMS: usize = 2;

fn drain(
    from: impl std::io::Read + Send + 'static,
    into: Arc<Mutex<Vec<String>>>,
    closed: Arc<AtomicUsize>,
) {
    std::thread::spawn(move || {
        use std::io::BufRead;
        for line in std::io::BufReader::new(from).lines().map_while(Result::ok) {
            into.lock().expect("the lines").push(line);
        }
        closed.fetch_add(1, Ordering::SeqCst);
    });
}

impl Panel {
    pub fn spawn(mut command: Command, db: &Path, log: PathBuf) -> Self {
        let mut child = command
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .expect("cp-panel starts");
        let said = Arc::new(Mutex::new(Vec::new()));
        let closed = Arc::new(AtomicUsize::new(0));
        drain(
            child.stdout.take().expect("stdout"),
            said.clone(),
            closed.clone(),
        );
        drain(
            child.stderr.take().expect("stderr"),
            said.clone(),
            closed.clone(),
        );
        Self {
            stdin: child.stdin.take(),
            child,
            said,
            closed,
            db: db.to_path_buf(),
            log,
        }
    }

    fn gone(&self) -> bool {
        self.closed.load(Ordering::SeqCst) >= STREAMS
    }

    fn ready(&mut self) {
        let said = self.said.clone();
        keeps_copies(&self.db, &move || {
            said.lock().expect("the lines").join(
                "
",
            )
        });
    }

    pub fn said(&self) -> Vec<String> {
        self.said.lock().expect("the lines").clone()
    }

    pub fn order(&mut self, line: &str) {
        let stdin = self.stdin.as_mut().expect("stdin is open");
        writeln!(stdin, "{line}").expect("the order is written");
        stdin.flush().expect("the order is sent");
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn wait_exit(&mut self, within: Duration) -> std::process::ExitStatus {
        poll(within, || self.child.try_wait().ok().flatten()).expect("cp-panel exits")
    }

    pub fn quit(mut self) -> std::process::ExitStatus {
        self.order("quit");
        self.wait_exit(Duration::from_secs(20))
    }

    pub fn copies(&self) -> Vec<Copy> {
        copies_in(&self.db)
    }

    pub fn wait_for(&self, what: &str, mut ask: impl FnMut(&[Copy]) -> bool) -> Vec<Copy> {
        let mut ended = false;
        poll(WAIT, || {
            let copies = self.copies();
            if ask(&copies) {
                return Some(Some(copies));
            }
            ended = self.gone();
            ended.then_some(None)
        })
        .flatten()
        .unwrap_or_else(|| {
            let why = if ended {
                "the panel ended while waiting"
            } else {
                "gave up waiting"
            };
            panic!(
                "{why} for {what}
kept:
{}
said:
{}
noted:
{}",
                described(&self.copies()),
                self.said().join(
                    "
"
                ),
                noted(&self.log)
            )
        })
    }

    pub fn wait_copy(&self, text: &str) -> Copy {
        let copies = self.wait_for(&format!("{text:.20?} to be kept"), |copies| {
            copies.iter().any(|one| one.text == text)
        });
        copies
            .into_iter()
            .find(|one| one.text == text)
            .expect("the copy is there")
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        drop(self.stdin.take());
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Debug, Clone)]
pub struct Copy {
    pub id: i64,
    pub kind: Option<cp_core::kind::Kind>,
    pub text: String,
    pub preview: String,
    pub thumb: Option<String>,
    pub touched: i64,
    pub item: cp_core::item::Item,
}

fn described(copies: &[Copy]) -> String {
    copies
        .iter()
        .map(|one| {
            let formats: Vec<String> = one
                .item
                .formats
                .iter()
                .map(|format| match &format.payload {
                    cp_core::item::Payload::Absent => format!("{} absent", format.id),
                    other => format!("{} {:?}", format.id, other.size()),
                })
                .collect();
            format!(
                "  {} {:?} [{}] {:.40?}",
                one.id,
                one.kind,
                formats.join(", "),
                one.text
            )
        })
        .collect::<Vec<_>>()
        .join(
            "
",
        )
}

fn text_in(item: &cp_core::item::Item) -> String {
    use cp_core::item::Payload;
    for id in ["CF_UNICODETEXT", "public.utf8-plain-text", "text/plain"] {
        let Some(Payload::Inline(bytes) | Payload::Blob(bytes)) =
            item.format(id).map(|one| &one.payload)
        else {
            continue;
        };
        if id == "CF_UNICODETEXT" {
            let units: Vec<u16> = bytes
                .as_chunks::<2>()
                .0
                .iter()
                .map(|pair| u16::from_le_bytes(*pair))
                .take_while(|unit| *unit != 0)
                .collect();
            return String::from_utf16_lossy(&units);
        }
        return String::from_utf8_lossy(bytes).into_owned();
    }
    String::new()
}

pub fn copies_in(db: &Path) -> Vec<Copy> {
    rows_in(db, false)
}

fn rows_in(db: &Path, probes: bool) -> Vec<Copy> {
    use rusqlite::{Connection, OpenFlags};
    let Ok(conn) = Connection::open_with_flags(db, OpenFlags::SQLITE_OPEN_READ_ONLY) else {
        return Vec::new();
    };
    let _ = conn.busy_timeout(Duration::from_secs(2));
    read_rows(&conn, db.parent().map(|dir| dir.join("blobs")), probes).unwrap_or_default()
}

fn read_rows(
    conn: &rusqlite::Connection,
    blobs: Option<PathBuf>,
    probes: bool,
) -> rusqlite::Result<Vec<Copy>> {
    let mut items = conn.prepare(
        "SELECT id, kind, preview_text, thumb_path, MAX(modified_at, COALESCE(last_used_at, 0))
         FROM items WHERE deleted_at IS NULL ORDER BY 5 DESC, id DESC",
    )?;
    let mut formats = conn.prepare(
        "SELECT format, size_bytes, inline_data, digest FROM item_formats
         WHERE item_id = ?1 ORDER BY format",
    )?;
    let rows = items.query_map([], |row| {
        Ok((
            row.get::<_, i64>(0)?,
            row.get::<_, Option<String>>(1)?,
            row.get::<_, Option<String>>(2)?,
            row.get::<_, Option<String>>(3)?,
            row.get::<_, i64>(4)?,
        ))
    })?;
    let mut copies = Vec::new();
    for row in rows {
        let (id, kind, preview, thumb, touched) = row?;
        let preview = preview.unwrap_or_default();
        if !probes && preview.starts_with(READY_MARK) {
            continue;
        }
        let mut item_formats = Vec::new();
        let held = formats.query_map([id], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, Option<i64>>(1)?,
                row.get::<_, Option<Vec<u8>>>(2)?,
                row.get::<_, Option<String>>(3)?,
            ))
        })?;
        for format in held {
            let (format, size, inline, digest) = format?;
            let payload = match (inline, digest) {
                (Some(bytes), _) => cp_core::item::Payload::Inline(bytes),
                (None, Some(digest)) => match blob_at(blobs.as_deref(), &digest) {
                    Some(bytes) => cp_core::item::Payload::Blob(bytes),
                    None => cp_core::item::Payload::Announced {
                        size: size.map(|size| size as usize),
                    },
                },
                (None, None) => cp_core::item::Payload::Absent,
            };
            item_formats.push(cp_core::item::Format {
                id: format,
                payload,
            });
        }
        let item = cp_core::item::Item {
            kind: kind.as_deref().and_then(cp_core::kind::Kind::from_name),
            formats: item_formats,
        };
        copies.push(Copy {
            id,
            kind: item.kind,
            text: text_in(&item),
            preview,
            thumb,
            touched,
            item,
        });
    }
    Ok(copies)
}

fn blob_at(root: Option<&Path>, digest: &str) -> Option<Vec<u8>> {
    if digest.len() < 4 || !digest.is_ascii() {
        return None;
    }
    let path = root?.join(&digest[0..2]).join(&digest[2..4]).join(digest);
    std::fs::read(path).ok()
}

impl Sandbox {
    pub fn start_without_db(&self) -> Panel {
        let mut command = self.command();
        command.arg("--serve");
        Panel::spawn(
            command,
            &self.path().join("none").join("history.db"),
            self.log(),
        )
    }

    pub fn start_where(&self, dir: &Path) -> Panel {
        let mut command = self.command();
        command.arg("--serve");
        let mut panel = Panel::spawn(command, &dir.join("history.db"), self.log());
        panel.ready();
        panel
    }

    pub fn point_history_at(&self, dir: &Path) {
        std::fs::create_dir_all(self.data_dir()).expect("the usual folder");
        std::fs::write(
            self.data_dir().join(cp_core::elsewhere::POINTER),
            dir.to_string_lossy().as_bytes(),
        )
        .expect("the pointer");
    }
}

pub fn keeps_copies(db: &Path, said: &dyn Fn() -> String) {
    static PROBES: AtomicU32 = AtomicU32::new(0);
    let probe = format!(
        "{READY_MARK}{}-{}",
        std::process::id(),
        PROBES.fetch_add(1, Ordering::Relaxed)
    );
    let deadline = Instant::now() + WAIT;
    while Instant::now() < deadline {
        crate::clip::set_text(&probe);
        let landed = poll(Duration::from_secs(3), || {
            rows_in(db, true)
                .iter()
                .any(|one| one.text == probe)
                .then_some(())
        });
        if landed.is_some() {
            return;
        }
    }
    panic!(
        "nothing kept the first copy:
{}",
        said()
    );
}

pub struct App {
    child: Child,
    #[cfg_attr(not(windows), allow(dead_code))]
    log: PathBuf,
}

impl App {
    pub fn start(sandbox: &Sandbox) -> Option<Self> {
        let exe = std::env::var_os("CP_GUI_BIN")
            .map(PathBuf::from)
            .or_else(|| {
                let beside =
                    panel_exe().with_file_name(format!("cp-gui{}", std::env::consts::EXE_SUFFIX));
                beside.is_file().then_some(beside)
            })?;
        let mut command = Command::new(exe);
        command
            .envs(
                sandbox
                    .command()
                    .get_envs()
                    .filter_map(|(key, value)| Some((key, value?))),
            )
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        #[cfg(unix)]
        std::os::unix::process::CommandExt::process_group(&mut command, 0);
        let child = command.spawn().expect("the app starts");
        Some(Self {
            child,
            log: sandbox.log(),
        })
    }

    pub fn alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn stop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

impl Drop for App {
    fn drop(&mut self) {
        self.stop();
        #[cfg(unix)]
        let _ = Command::new("kill")
            .args(["-9", "--", &format!("-{}", self.child.id())])
            .output();
        #[cfg(windows)]
        {
            let log = std::fs::read_to_string(&self.log).unwrap_or_default();
            let panels = log
                .lines()
                .filter(|line| line.contains("starting over"))
                .filter_map(|line| line.split_whitespace().nth(1));
            for pid in panels {
                let _ = Command::new("taskkill")
                    .args(["/F", "/FI", &format!("PID eq {pid}")])
                    .args(["/FI", "IMAGENAME eq cp-panel.exe"])
                    .output();
            }
        }
    }
}
