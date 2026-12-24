use crate::asked::{Asked, heard};
use cp_core::trouble::Trouble as Reason;
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};
use tauri::{AppHandle, Emitter, Manager, Runtime};
use tauri_plugin_shell::ShellExt;
use tauri_plugin_shell::process::{CommandChild, CommandEvent};

#[derive(Default)]
pub struct Sidecar(Mutex<Option<Lit>>);

// asked of the child itself, its number can wait on a lock held for as long as the panel lives
struct Lit {
    whose: u32,
    child: CommandChild,
}

#[derive(Default)]
pub struct Trouble(Mutex<Option<Reason>>);

#[derive(Default)]
pub struct Relights(Mutex<Tries>);

#[derive(Default)]
pub struct Parting {
    turn: Mutex<Turn>,
    nudge: Condvar,
}

#[derive(Default)]
struct Turn {
    leaving: bool,
    coming_back: bool,
}

impl Parting {
    fn taken(&self) -> MutexGuard<'_, Turn> {
        self.turn.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn leaves(&self) {
        self.taken().leaving = true;
        self.nudge.notify_all();
    }

    fn unless_leaving<T>(&self, light: impl FnOnce() -> T) -> Option<T> {
        let turn = self.taken();
        if turn.leaving {
            return None;
        }
        let lit = light();
        self.nudge.notify_all();
        Some(lit)
    }

    fn returns<T>(&self, light: impl FnOnce() -> T) -> T {
        let mut turn = self.taken();
        turn.leaving = false;
        let lit = light();
        self.nudge.notify_all();
        lit
    }
}

#[must_use = "the panel comes back as soon as this is dropped"]
pub struct Aside<F: FnOnce()>(Option<F>);

impl<F: FnOnce()> Drop for Aside<F> {
    fn drop(&mut self) {
        if let Some(back) = self.0.take() {
            back();
        }
    }
}

#[derive(Default)]
struct Tries {
    count: u32,
    last: Option<std::time::Instant>,
}

pub fn trouble<R: Runtime>(app: &AppHandle<R>) -> Option<Reason> {
    app.try_state::<Trouble>()
        .and_then(|state| state.0.lock().ok().and_then(|held| *held))
}

fn heard_from_panel<R: Runtime>(app: &AppHandle<R>, said: &str) {
    if said == "settings" {
        crate::tray::surface_at(app, Some("keys"));
        return;
    }
    if said == "update" {
        crate::tray::surface_at(app, Some("about"));
        return;
    }
    if let Some(what) = said.strip_prefix("well ") {
        if let Some(reason) = Reason::from_key(what) {
            settled(app, reason);
        }
        return;
    }
    if let Some((number, done)) = cp_core::emptying::answered(said) {
        if let Some(asked) = app.try_state::<Asked>() {
            asked.answer(number, done);
        }
        return;
    }
    if said == "shown" {
        let _ = app.emit("panel-shown", ());
        return;
    }
    if said.split_whitespace().next() == Some("emptied") {
        let _ = app.emit("emptied", ());
        return;
    }
    let Some(what) = said.strip_prefix("trouble ") else {
        return;
    };
    crate::note::note(&format!("the panel says: {what}"));
    if let Some(reason) = Reason::from_key(what) {
        trouble_is(app, reason);
    }
}

fn settled<R: Runtime>(app: &AppHandle<R>, reason: Reason) {
    if let Some(state) = app.try_state::<Trouble>()
        && let Ok(mut held) = state.0.lock()
        && *held == Some(reason)
    {
        held.take();
        crate::tray::tell(app, None);
    }
}

fn all_is_well<R: Runtime>(app: &AppHandle<R>) {
    if let Some(state) = app.try_state::<Trouble>()
        && let Ok(mut held) = state.0.lock()
    {
        held.take();
    }
    crate::tray::tell(app, None);
}

pub fn raise<R: Runtime>(app: &AppHandle<R>) {
    app.manage(Sidecar::default());
    app.manage(Trouble::default());
    app.manage(Relights::default());
    app.manage(Parting::default());
    app.manage(Asked::default());
    match light(app) {
        Ok(()) => crate::note::note("the panel waits in the background"),
        Err(why) => crate::note::note(&format!("the panel did not start: {why}")),
    }
}

pub fn show<R: Runtime>(app: &AppHandle<R>) {
    match shown(app) {
        Showing::Done | Showing::Waiting => {}
        Showing::Aside => crate::tray::surface(app),
        Showing::Away => crate::tray::surface_at(app, Some("backup")),
        Showing::GaveUp => {
            gave_up(app, Reason::Unsteady);
        }
        Showing::Refused => {
            crate::note::note("the panel would not show itself, not even freshly started");
            gave_up(app, Reason::Unanswering);
        }
    }
}

enum Showing {
    Done,
    Waiting,
    Aside,
    Away,
    GaveUp,
    Refused,
}

fn shown<R: Runtime>(app: &AppHandle<R>) -> Showing {
    if parting(app) || crate::backup::underway(app) {
        return Showing::Aside;
    }
    allow(app);
    if say(app, "show").is_ok() {
        return Showing::Done;
    }
    if crate::elsewhere::away() {
        return Showing::Away;
    }
    let Some(state) = app.try_state::<Parting>() else {
        return Showing::Refused;
    };
    let lit = state.unless_leaving(|| match asked_again(app) {
        crate::reviving::Verdict::Wait { .. } => Err(Showing::Waiting),
        crate::reviving::Verdict::Enough { .. } => Err(Showing::GaveUp),
        crate::reviving::Verdict::Light { .. } => light(app).map_err(|_| Showing::Refused),
    });
    match lit {
        None => return Showing::Aside,
        Some(Err(why)) => return why,
        Some(Ok(())) => {}
    }
    allow(app);
    if say(app, "show").is_ok() {
        Showing::Done
    } else {
        Showing::Refused
    }
}

fn asked_again<R: Runtime>(app: &AppHandle<R>) -> crate::reviving::Verdict {
    let granted = crate::reviving::Verdict::Light { tries: 1 };
    let Some(state) = app.try_state::<Relights>() else {
        return granted;
    };
    let Ok(mut tries) = state.0.lock() else {
        return granted;
    };
    let now = std::time::Instant::now();
    let since = tries.last.map(|then| now.duration_since(then));
    let verdict = crate::reviving::asked_again(tries.count, since);
    match verdict {
        crate::reviving::Verdict::Light { tries: count } => {
            tries.count = count;
            tries.last = Some(now);
            crate::note::note(&format!("the panel is being restarted, attempt {count}"));
        }
        crate::reviving::Verdict::Wait { .. } => {
            crate::note::note("the panel was just restarted, so this restart waits its turn");
        }
        crate::reviving::Verdict::Enough { .. } => {
            crate::note::note(&format!(
                "the panel was restarted {} times without holding, so it will not be again for {} seconds",
                crate::reviving::AT_MOST,
                crate::reviving::FORGETS_AFTER.as_secs()
            ));
        }
    }
    verdict
}

fn bring_back<R: Runtime>(app: &AppHandle<R>) {
    let Some(state) = app.try_state::<Parting>() else {
        return;
    };
    let Ok(mut turn) = state.turn.lock() else {
        return;
    };
    if turn.leaving || turn.coming_back {
        return;
    }
    turn.coming_back = true;
    drop(turn);
    let reviving = app.clone();
    std::thread::spawn(move || come_back(&reviving));
}

fn come_back<R: Runtime>(app: &AppHandle<R>) {
    let Some(state) = app.try_state::<Parting>() else {
        return;
    };
    let Ok(mut turn) = state.turn.lock() else {
        return;
    };
    let mut told = false;
    let mut missed = false;
    loop {
        if turn.leaving || still_there(app) {
            break;
        }
        if crate::elsewhere::away() {
            missed = true;
            if trouble(app) != Some(Reason::Unreachable) {
                gave_up(app, Reason::Unreachable);
            }
            turn = match state
                .nudge
                .wait_timeout(turn, crate::reviving::LOOKS_FOR_THE_FOLDER_EVERY)
            {
                Ok((turn, _)) => turn,
                Err(_) => return,
            };
            continue;
        }
        let left = match asked_again(app) {
            crate::reviving::Verdict::Light { .. } => {
                back(app);
                break;
            }
            crate::reviving::Verdict::Wait { left } => left,
            crate::reviving::Verdict::Enough { left } => {
                if !told {
                    gave_up(app, Reason::Unsteady);
                    told = true;
                }
                left
            }
        };
        turn = match state.nudge.wait_timeout(turn, left) {
            Ok((turn, _)) => turn,
            Err(_) => return,
        };
    }
    turn.coming_back = false;
    let recovered = missed && !turn.leaving;
    drop(turn);
    if recovered && still_there(app) {
        crate::elsewhere::found(app);
    }
}

fn back<R: Runtime>(app: &AppHandle<R>) {
    match light(app) {
        Ok(()) => crate::note::note("the panel is back and watches the clipboard again"),
        Err(why) => {
            crate::note::note(&format!("the panel could not come back: {why}"));
            gave_up(app, Reason::Stopped);
        }
    }
}

fn gave_up<R: Runtime>(app: &AppHandle<R>, reason: Reason) {
    crate::note::note(reason.worded_in(cp_core::language::Language::EN));
    trouble_is(app, reason);
    crate::tray::tell(app, Some(reason));
}

fn parting<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Parting>()
        .is_some_and(|state| state.taken().leaving)
}

fn forgive<R: Runtime>(app: &AppHandle<R>) {
    if let Some(state) = app.try_state::<Relights>()
        && let Ok(mut tries) = state.0.lock()
    {
        tries.count = 0;
        tries.last = None;
    }
}

fn trouble_is<R: Runtime>(app: &AppHandle<R>, reason: Reason) {
    if let Some(state) = app.try_state::<Trouble>()
        && let Ok(mut held) = state.0.lock()
    {
        *held = Some(reason);
    }
}

fn allow<R: Runtime>(app: &AppHandle<R>) {
    #[cfg(target_os = "windows")]
    if let Some(state) = app.try_state::<Sidecar>()
        && let Ok(held) = state.0.lock()
        && let Some(lit) = held.as_ref()
    {
        cp_win_sys::frontmost::let_it_come_forward(lit.whose);
    }
    #[cfg(not(target_os = "windows"))]
    let _ = app;
}

pub fn paste_plain<R: Runtime>(app: &AppHandle<R>) {
    ask(app, "plain");
}

pub fn choose<R: Runtime>(app: &AppHandle<R>) {
    ask(app, "forms");
}

fn ask<R: Runtime>(app: &AppHandle<R>, what: &str) {
    allow(app);
    if say(app, what).is_err() {
        crate::note::note(&format!(
            "the panel was not listening, so «{what}» went unanswered and it is brought back"
        ));
        bring_back(app);
    }
}

pub fn hide<R: Runtime>(app: &AppHandle<R>) {
    if let Err(Said::Broken) = say(app, "hide") {
        bring_back(app);
    }
}

pub fn empty_order(span: Option<&str>) -> Option<&'static str> {
    match span {
        None | Some("all") => Some("empty"),
        Some("hour") => Some("empty hour"),
        Some("week") => Some("empty week"),
        Some("month") => Some("empty month"),
        Some(_) => None,
    }
}

pub async fn empty<R: Runtime>(app: &AppHandle<R>, span: Option<&str>) -> Result<(), String> {
    let order =
        empty_order(span).ok_or_else(|| "that span of the history is unknown".to_owned())?;
    emptying(app, order).await
}

pub async fn empty_kind<R: Runtime>(app: &AppHandle<R>, kind: &str) -> Result<(), String> {
    let kind = cp_core::Kind::from_name(kind).ok_or_else(|| "that kind is unknown".to_owned())?;
    emptying(app, &cp_core::emptying::order_for(kind)).await
}

async fn emptying<R: Runtime>(app: &AppHandle<R>, order: &str) -> Result<(), String> {
    let mut answer = None;
    say_to(app, |whose| {
        let (number, told) = app.try_state::<Asked>()?.wait(whose)?;
        answer = Some(told);
        Some(cp_core::emptying::numbered(order, number))
    })
    .map_err(|said| {
        if let Said::Broken = said {
            bring_back(app);
        }
        "the panel is not listening".to_owned()
    })?;
    heard(answer.ok_or("nobody waits for the panel's answer")?).await
}

pub fn sweep<R: Runtime>(app: &AppHandle<R>) {
    let Err(said) = say(app, "sweep") else {
        return;
    };
    crate::note::note(
        "the panel was not listening, so what the new settings let go waits until it is back",
    );
    if let Said::Broken = said {
        bring_back(app);
    }
}

pub fn tagged<R: Runtime>(app: &AppHandle<R>) {
    if let Err(Said::Broken) = say(app, "tagged") {
        bring_back(app);
    }
}

const GOES_IN: std::time::Duration = std::time::Duration::from_millis(2_500);

const _: () = assert!(
    GOES_IN.as_millis()
        > cp_core::closing::PATIENCE.as_millis() + cp_core::closing::A_MOMENT.as_millis()
);
const LOOKS_EVERY: std::time::Duration = std::time::Duration::from_millis(15);

pub fn aside<R: Runtime>(app: &AppHandle<R>) -> Aside<impl FnOnce() + Send + use<R>> {
    let kept = app.clone();
    let aside = Aside(Some(move || relight(&kept)));
    quit(app);
    aside
}

pub fn quit<R: Runtime>(app: &AppHandle<R>) {
    if let Some(state) = app.try_state::<Parting>() {
        state.leaves();
    }
    let _ = say(app, "quit");
    let until = std::time::Instant::now() + GOES_IN;
    while std::time::Instant::now() < until && still_there(app) {
        std::thread::sleep(LOOKS_EVERY);
    }
    if let Some(state) = app.try_state::<Sidecar>()
        && let Ok(mut held) = state.0.lock()
        && let Some(Lit { child, .. }) = held.take()
    {
        crate::note::note("the panel would not leave on its own and had to be closed");
        let _ = child.kill();
    }
}

fn still_there<R: Runtime>(app: &AppHandle<R>) -> bool {
    app.try_state::<Sidecar>()
        .and_then(|state| state.0.lock().ok().map(|held| held.is_some()))
        .unwrap_or(false)
}

fn relight<R: Runtime>(app: &AppHandle<R>) {
    forgive(app);
    let Some(state) = app.try_state::<Parting>() else {
        return;
    };
    if let Err(why) = state.returns(|| light(app)) {
        crate::note::note(&format!("the panel did not come back: {why}"));
        bring_back(app);
    }
}

fn light<R: Runtime>(app: &AppHandle<R>) -> Result<(), tauri_plugin_shell::Error> {
    let (mut events, child) = app.shell().sidecar("cp-panel")?.args(["--serve"]).spawn()?;
    let whose = child.pid();
    if let Some(state) = app.try_state::<Sidecar>()
        && let Ok(mut held) = state.0.lock()
        && let Some(old) = held.replace(Lit { whose, child })
    {
        let _ = old.child.kill();
    }
    all_is_well(app);
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(event) = events.recv().await {
            match event {
                CommandEvent::Stdout(line) => {
                    heard_from_panel(&handle, String::from_utf8_lossy(&line).trim());
                }
                CommandEvent::Stderr(line) => {
                    for said in String::from_utf8_lossy(&line).lines() {
                        let said = said.trim();
                        if !said.is_empty() {
                            crate::note::note(&format!("the panel said: {said}"));
                        }
                    }
                }
                CommandEvent::Terminated(how) => {
                    let leaving = parting(&handle);
                    let ours = forget(&handle, whose);
                    if ours && !leaving {
                        let fell = crate::reviving::fell(how.code, how.signal);
                        crate::note::note(&format!(
                            "the panel closed on its own, code {:?}, signal {:?}, fell {fell}",
                            how.code, how.signal
                        ));
                        if fell {
                            trouble_is(&handle, Reason::Stopped);
                            bring_back(&handle);
                        } else if trouble(&handle).is_none_or(Reason::still_keeping) {
                            trouble_is(&handle, Reason::Stopped);
                        }
                    }
                    break;
                }
                _ => {}
            }
        }
        if let Some(asked) = handle.try_state::<Asked>() {
            asked.nobody_answers(whose);
        }
    });
    Ok(())
}

fn say<R: Runtime>(app: &AppHandle<R>, what: &str) -> Result<(), Said> {
    say_to(app, |_| Some(what.to_owned()))
}

fn say_to<R: Runtime>(
    app: &AppHandle<R>,
    what: impl FnOnce(u32) -> Option<String>,
) -> Result<(), Said> {
    let state = app.try_state::<Sidecar>().ok_or(Said::Gone)?;
    let mut held = state.0.lock().map_err(|_| Said::Gone)?;
    let lit = held.as_mut().ok_or(Said::Gone)?;
    let what = what(lit.whose).ok_or(Said::Gone)?;
    if lit.child.write(format!("{what}\n").as_bytes()).is_err() {
        if let Some(Lit { child, .. }) = held.take() {
            crate::note::note("the panel stopped listening, so it was closed");
            let _ = child.kill();
        }
        return Err(Said::Broken);
    }
    Ok(())
}

fn forget<R: Runtime>(app: &AppHandle<R>, whose: u32) -> bool {
    if let Some(state) = app.try_state::<Sidecar>()
        && let Ok(mut held) = state.0.lock()
        && held.as_ref().is_some_and(|lit| lit.whose == whose)
    {
        held.take();
        return true;
    }
    false
}

#[derive(Debug)]
pub enum Said {
    Gone,
    Broken,
}

#[cfg(test)]
#[path = "panel_test.rs"]
mod tests;
