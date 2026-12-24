use tauri::Manager;

mod asked;
mod backup;
#[cfg(any(target_os = "macos", test))]
mod blank;
#[cfg(any(target_os = "macos", test))]
mod bundle;
mod chips;
mod elsewhere;
mod erasing;
mod feed;
#[cfg(windows)]
mod home;
mod keys;
mod links;
mod looks;
mod note;
mod panel;
mod ready;
mod report;
mod reviving;
mod rules;
mod runs;
mod settings;
mod shop;
mod shots;
mod staged;
#[cfg(windows)]
mod store;
mod tag_rules;
mod tray;
mod trust;
mod update;
mod waking;
mod welcome;

pub fn run() {
    runs::began();
    note::catch_panics();
    #[cfg(target_os = "macos")]
    if bundle::settle() {
        return;
    }
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder
        .manage(blank::Falls::default())
        .on_web_content_process_terminate(blank::rescue);
    let app = builder
        .plugin(tauri_plugin_single_instance::init(|app, argv, cwd| {
            again(app, &argv, &cwd);
        }))
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            settings::settings,
            settings::keep,
            settings::looks,
            elsewhere::where_it_lives,
            elsewhere::move_data,
            settings::storage_used,
            rules::held,
            erasing::would_erase,
            settings::former,
            settings::notices,
            settings::licences,
            links::open_web,
            links::linkunbound_here,
            waking::waking,
            waking::wake,
            keys::keys,
            keys::spare,
            trust::trust,
            trust::ask_trust,
            shots::screenshots,
            backup::save_backup,
            backup::peek_backup,
            backup::load_backup,
            backup::backup_sealed,
            backup::bring_former,
            backup::drop_former,
            report::save_report,
            note::note_fault,
            report::open_log,
            update::update_ready,
            update::install_route,
            update::update_install,
            empty,
            empty_kind,
            trouble,
            relabel,
            welcome::greeting,
            welcome::tour,
            welcome::open_settings,
            ready::glance,
            ready::show_panel,
            chips::chips_seen,
            chips::tag_named,
            tag_rules::tag_matches,
            tag_rules::tag_kept,
            tag_rules::tag_forgotten
        ])
        .manage(update::Installing::default())
        .manage(backup::Crossing::default())
        .setup(|app| {
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            #[cfg(windows)]
            home::settle();
            let fresh = settings::settle();
            report::scrub_logs();
            runs::start(&app.package_info().version.to_string());
            backup::sweep_unfinished();
            staged::apply_at_start(app.handle());
            let kept = settings::settings().ok();
            let language = tray::language_for(kept.as_ref().and_then(|one| one.locale.as_deref()));
            #[cfg(target_os = "macos")]
            if let Err(why) = tray::settle_menu(app.handle(), language) {
                note::note(&format!("the menu kept its quit key: {why}"));
            }
            if tray::raise(app.handle(), language).is_none() {
                tray::surface(app.handle());
            }
            waking::settle();
            if fresh {
                waking::on_first_run();
            }
            panel::raise(app.handle());
            keys::raise(app.handle(), &kept.unwrap_or_else(keys::unread));
            welcome::raise(app.handle(), fresh);
            update::keep_looking(app.handle());
            app.manage(Started);
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("CoPanda could not start");

    app.run(|app, event| match event {
        tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } => api.prevent_exit(),
        tauri::RunEvent::Exit => {
            runs::ended();
            tray::forget();
            panel::quit(app);
        }
        tauri::RunEvent::WindowEvent {
            event: tauri::WindowEvent::ThemeChanged(_),
            ..
        } => looks::wear(app),
        #[cfg(target_os = "macos")]
        tauri::RunEvent::Reopen {
            has_visible_windows: false,
            ..
        } => welcome::reopened(app),
        _ => {}
    });
}

struct Started;

fn again(app: &tauri::AppHandle, argv: &[String], _cwd: &str) {
    if app.try_state::<Started>().is_none() {
        note::note(&format!(
            "a second start came while this one was starting and was let go, with {} arguments",
            argv.len().saturating_sub(1)
        ));
        return;
    }
    let app = app.clone();
    std::thread::spawn(move || {
        let here = app.clone();
        let _ = app.run_on_main_thread(move || welcome::reopened(&here));
    });
}

#[tauri::command]
async fn empty(app: tauri::AppHandle, span: Option<String>) -> Result<(), String> {
    panel::empty(&app, span.as_deref()).await
}

#[tauri::command]
async fn empty_kind(app: tauri::AppHandle, kind: String) -> Result<(), String> {
    panel::empty_kind(&app, &kind).await
}

#[tauri::command]
fn trouble(app: tauri::AppHandle) -> Option<&'static str> {
    panel::trouble(&app).map(cp_core::trouble::Trouble::key)
}

#[tauri::command]
fn relabel(app: tauri::AppHandle, locale: Option<String>) {
    let language = tray::language_for(locale.as_deref());
    tray::reword(&app, language);
    tray::reword_tip(&app, language);
}
