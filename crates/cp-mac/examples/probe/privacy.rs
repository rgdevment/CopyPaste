use cp_core::capture::Late;

const MARKER: &str = "org.nspasteboard.ConcealedType";
const TEXT_TYPE: &str = "public.utf8-plain-text";
const WRITES_THEN_MARKS: &str = "--writes-then-marks";
const CLEARS_THEN_WRITES: &str = "--clears-then-writes";
const READS_TYPES: &str = "--reads-types";
const CLEARED: &str = "cleared";
const WRITTEN: &str = "written";

fn as_another_process(args: &[String]) -> Option<std::process::ExitCode> {
    match args {
        [_, flag, late] if flag == WRITES_THEN_MARKS => Some(writes_then_marks(late)),
        [_, flag] if flag == CLEARS_THEN_WRITES => Some(clears_then_writes()),
        [_, flag] if flag == READS_TYPES => Some(reads_types()),
        _ => None,
    }
}

fn say(word: &str) {
    use std::io::Write;
    let mut out = std::io::stdout().lock();
    let _ = writeln!(out, "{word}");
    let _ = out.flush();
}

fn wait_for_the_reader() {
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
}

fn writes_then_marks(late: &str) -> std::process::ExitCode {
    let pb = Pasteboard::general_from_any_thread();
    if !pb.write_text("secreto en dos pasos") {
        return std::process::ExitCode::FAILURE;
    }
    say(WRITTEN);
    match late.parse::<u64>() {
        Ok(ms) => std::thread::sleep(Duration::from_millis(ms)),
        Err(_) => wait_for_the_reader(),
    }
    if !pb.add_string(MARKER, "") {
        return std::process::ExitCode::FAILURE;
    }
    std::process::ExitCode::SUCCESS
}

fn clears_then_writes() -> std::process::ExitCode {
    let pb = Pasteboard::general_from_any_thread();
    pb.write_items(&[]);
    say(CLEARED);
    wait_for_the_reader();
    if !pb.add_string(TEXT_TYPE, "secreto escrito después de vaciar") || !pb.add_string(MARKER, "")
    {
        return std::process::ExitCode::FAILURE;
    }
    say(WRITTEN);
    std::process::ExitCode::SUCCESS
}

fn reads_types() -> std::process::ExitCode {
    say(&format!(
        "{:?}",
        Pasteboard::general_from_any_thread().types()
    ));
    std::process::ExitCode::SUCCESS
}

const HEARING: Duration = Duration::from_secs(5);

struct Other {
    child: std::process::Child,
    said: std::sync::mpsc::Receiver<String>,
    done: bool,
}

impl Other {
    fn start(args: &[&str]) -> Result<Self, String> {
        let me = std::env::current_exe()
            .map_err(|why| format!("the probe cannot find itself: {why}"))?;
        let mut child = std::process::Command::new(me)
            .args(args)
            .stdin(std::process::Stdio::piped())
            .stdout(std::process::Stdio::piped())
            .spawn()
            .map_err(|why| format!("the other process did not start: {why}"))?;
        let Some(out) = child.stdout.take() else {
            let _ = child.kill();
            let _ = child.wait();
            return Err("the other process has no output to listen to".into());
        };
        let (tell, said) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            use std::io::BufRead;
            for line in std::io::BufReader::new(out).lines().map_while(Result::ok) {
                if tell.send(line).is_err() {
                    break;
                }
            }
        });
        Ok(Self {
            child,
            said,
            done: false,
        })
    }

    fn line(&self) -> Result<String, String> {
        use std::sync::mpsc::RecvTimeoutError;
        match self.said.recv_timeout(HEARING) {
            Ok(line) => Ok(line),
            Err(RecvTimeoutError::Disconnected) => {
                Err("the other process ended without a word".into())
            }
            Err(RecvTimeoutError::Timeout) => Err(format!(
                "the other process said nothing in {} s",
                HEARING.as_secs()
            )),
        }
    }

    fn heard(&self, word: &str) -> Result<(), String> {
        match self.line()? {
            said if said == word => Ok(()),
            said => Err(format!("the other process said {said:?} instead of {word}")),
        }
    }

    fn go_on(&mut self) -> Result<(), String> {
        use std::io::Write;
        let asked = self
            .child
            .stdin
            .as_mut()
            .ok_or("the other process cannot be told to go on")?;
        writeln!(asked).map_err(|why| format!("the other process was not told to go on: {why}"))
    }

    fn finished(mut self) -> Result<(), String> {
        self.done = true;
        drop(self.child.stdin.take());
        let status = self
            .child
            .wait()
            .map_err(|why| format!("the other process was lost: {why}"))?;
        match status.success() {
            true => Ok(()),
            false => Err(format!("the other process failed to write: {status}")),
        }
    }
}

impl Drop for Other {
    fn drop(&mut self) {
        if !self.done {
            let _ = self.child.kill();
            let _ = self.child.wait();
        }
    }
}

fn seen_elsewhere() -> Result<String, String> {
    let reader = Other::start(&[READS_TYPES])?;
    let line = reader.line()?;
    reader.finished()?;
    Ok(line)
}

fn marked_late_or_not(b: &mut Battery, pb: &Pasteboard) {
    b.case(
        "B9",
        "a marker another process adds without raising the counter is seen",
        || {
            let before = pb.change_count();
            let mut writer = Other::start(&[WRITES_THEN_MARKS, "wait"])?;
            writer.heard(WRITTEN)?;
            let written = pb.change_count();
            if written == before {
                return Err("the text was written and the counter did not rise".into());
            }
            let first = pb.types();
            if !first.iter().any(|one| one == TEXT_TYPE) {
                return Err(format!(
                    "the text was written and this process sees {first:?}, another one {}",
                    seen_elsewhere()?
                ));
            }
            if first.iter().any(|one| one == MARKER) {
                return Err("the marker was there before it was written".into());
            }
            writer.go_on()?;
            writer.finished()?;
            let at_once = pb.types().iter().any(|one| one == MARKER);
            let began = Instant::now();
            let late = cp_mac::capture::marked_late_since(written, || false);
            let took = began.elapsed();
            let counted = pb.change_count();
            let elsewhere = seen_elsewhere()?;
            println!(
                "            (the counter: {written} then {counted}; the marker at once: {at_once}; the late look took {} ms and ended {late:?}, another process sees {elsewhere})",
                took.as_millis()
            );
            match late {
                Late::Marked(_) => Ok(()),
                other => Err(format!(
                    "the marker is down and the late look on the same count ended {other:?}"
                )),
            }
        },
    );

    for (id, late_by) in [("B7", 0u64), ("B8", 10), ("B10", 300)] {
        b.case(
            id,
            &format!("a marker written {late_by} ms after its text leaves the item out"),
            || {
                let before = pb.change_count();
                let writer = Other::start(&[WRITES_THEN_MARKS, &late_by.to_string()])?;
                writer.heard(WRITTEN)?;
                let written = pb.change_count();
                if written == before {
                    return Err("the text was written and the counter did not rise".into());
                }
                let began = Instant::now();
                let got = capture_within(PATIENCE);
                let took = began.elapsed();
                let late = match &got {
                    Captured::Kept(_) => {
                        let at = cp_mac::capture::kept_at().ok_or("a kept copy left no count")?;
                        if at != written {
                            return Err(format!("it was kept at {at}, the text was written at {written}"));
                        }
                        Some(cp_mac::capture::marked_late_since(at, || false))
                    }
                    _ => None,
                };
                writer.finished()?;
                println!(
                    "            (the counter: {written} then {}; the capture took {} ms and was {}, then {late:?})",
                    pb.change_count(),
                    took.as_millis(),
                    match &got {
                        Captured::Refused(_) => "refused",
                        Captured::Kept(_) => "kept",
                        _ => "something else",
                    }
                );
                match (got, late) {
                    (Captured::Refused(_), _) => Ok(()),
                    (Captured::Kept(_), Some(Late::Marked(_))) => Ok(()),
                    (Captured::Kept(_), late) => Err(format!(
                        "the text was captured before its marker and the late look ended {late:?}"
                    )),
                    (other, _) => Err(format!("{other:?} arrived instead of a refusal")),
                }
            },
        );
    }

    b.case(
        "B11",
        "a copy nobody marks stays, and the late look lets it be",
        || {
            pb.write_text("nobody marks this one");
            let began = Instant::now();
            capture(pb)
                .kept()
                .ok_or("an ordinary text has to be captured")?;
            let took = began.elapsed();
            if took >= PATIENCE {
                return Err(format!("the capture took {} ms", took.as_millis()));
            }
            let at = cp_mac::capture::kept_at().ok_or("a kept copy left no count")?;
            match cp_mac::capture::marked_late_since(at, || false) {
                Late::Quiet => Ok(()),
                other => Err(format!("the late look ended {other:?}")),
            }
        },
    );

    b.case(
        "B12",
        "the late look stops once a newer copy arrives",
        || {
            pb.write_text("the older one");
            capture(pb)
                .kept()
                .ok_or("an ordinary text has to be captured")?;
            let at = cp_mac::capture::kept_at().ok_or("a kept copy left no count")?;
            pb.write_types(&[("public.utf8-plain-text", "the newer one"), (MARKER, "")]);
            match cp_mac::capture::marked_late_since(at, || false) {
                Late::Moved => Ok(()),
                other => Err(format!(
                    "a marker on the newer copy ended {other:?} for the older one"
                )),
            }
        },
    );

    b.case(
        "B13",
        "a marked copy read between its clearing and its text is not kept",
        || {
            let mut writer = Other::start(&[CLEARS_THEN_WRITES])?;
            writer.heard(CLEARED)?;
            let cleared_at = pb.change_count();
            let between = pb.types();
            writer.go_on()?;
            writer.heard(WRITTEN)?;
            writer.finished()?;
            let counted = pb.change_count();
            let after = pb.types();
            let elsewhere = seen_elsewhere()?;
            let got = capture(pb);
            let late = match &got {
                Captured::Kept(_) => {
                    let at = cp_mac::capture::kept_at().ok_or("a kept copy left no count")?;
                    Some(cp_mac::capture::marked_late_since(at, || false))
                }
                _ => None,
            };
            println!(
                "            (the counter: {cleared_at} then {counted}; between it saw {between:?}, after {after:?}, another process {elsewhere}; a capture now is {got:?}, then {late:?})"
            );
            match late {
                None | Some(Late::Marked(_)) => Ok(()),
                Some(other) => Err(format!(
                    "the text was kept without its marker and the late look ended {other:?}"
                )),
            }
        },
    );

    b.case("B6", "with no marker it is captured again", || {
        pb.write_text("this one does");
        capture(pb)
            .kept()
            .ok_or("an ordinary text has to be captured")?;
        Ok(())
    });
}
