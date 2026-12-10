const MARKER: &str = "org.nspasteboard.ConcealedType";
const WRITES_THEN_MARKS: &str = "--writes-then-marks";

fn writes_then_marks(late: &str) -> std::process::ExitCode {
    let pb = Pasteboard::general_from_any_thread();
    pb.write_text("secreto en dos pasos");
    match late.parse::<u64>() {
        Ok(ms) => std::thread::sleep(Duration::from_millis(ms)),
        Err(_) => {
            let mut line = String::new();
            let _ = std::io::stdin().read_line(&mut line);
        }
    }
    pb.add_string(MARKER, "");
    std::process::ExitCode::SUCCESS
}

fn another_writer(late: &str) -> Result<std::process::Child, String> {
    let me =
        std::env::current_exe().map_err(|why| format!("the probe cannot find itself: {why}"))?;
    std::process::Command::new(me)
        .args([WRITES_THEN_MARKS, late])
        .stdin(std::process::Stdio::piped())
        .spawn()
        .map_err(|why| format!("the other writer did not start: {why}"))
}

fn rises_from(pb: &Pasteboard, before: i64) -> Result<i64, String> {
    let began = Instant::now();
    while began.elapsed() < Duration::from_secs(5) {
        let now = pb.change_count();
        if now != before {
            return Ok(now);
        }
        std::thread::sleep(Duration::from_millis(1));
    }
    Err("the other writer never wrote".into())
}

fn marked_late_or_not(b: &mut Battery, pb: &Pasteboard) {
    b.case(
        "B9",
        "a marker another process adds without raising the counter is seen",
        || {
            let before = pb.change_count();
            let mut writer = another_writer("wait")?;
            let written = rises_from(pb, before)?;
            let first = pb.types();
            if first.iter().any(|one| one == MARKER) {
                return Err("the marker was there before it was written".into());
            }
            if let Some(mut asked) = writer.stdin.take() {
                use std::io::Write;
                let _ = writeln!(asked);
            }
            writer
                .wait()
                .map_err(|why| format!("the other writer was lost: {why}"))?;
            let counted = pb.change_count();
            let same = pb.types();
            let fresh = Pasteboard::general_from_any_thread().types();
            println!(
                "            (the counter: {written} then {counted}; this pasteboard sees {same:?}, a fresh one {fresh:?})"
            );
            if !same.iter().any(|one| one == MARKER) {
                return Err("the types this process had read are stale: the marker never shows".into());
            }
            Ok(())
        },
    );

    for (id, late_by) in [("B7", 0u64), ("B8", 10)] {
        b.case(
            id,
            &format!("a marker written {late_by} ms after its text leaves the item out"),
            || {
                let before = pb.change_count();
                let mut writer = another_writer(&late_by.to_string())?;
                let written = rises_from(pb, before)?;
                let began = Instant::now();
                let got = capture_within(PATIENCE);
                let took = began.elapsed();
                writer
                    .wait()
                    .map_err(|why| format!("the other writer was lost: {why}"))?;
                println!(
                    "            (the counter: {written} then {}; the capture took {} ms and was {})",
                    pb.change_count(),
                    took.as_millis(),
                    match &got {
                        Captured::Refused(_) => "refused",
                        Captured::Kept(_) => "kept",
                        _ => "something else",
                    }
                );
                match got {
                    Captured::Refused(_) => Ok(()),
                    Captured::Kept(_) => Err("the text was captured before its marker".into()),
                    other => Err(format!("{other:?} arrived instead of a refusal")),
                }
            },
        );
    }

    b.case("B6", "with no marker it is captured again", || {
        pb.write_text("this one does");
        capture(pb)
            .kept()
            .ok_or("an ordinary text has to be captured")?;
        Ok(())
    });
}
