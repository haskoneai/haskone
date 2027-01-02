//! Carries out a host command: each `AppCommand` goes to the function that
//! does it, and what that returns becomes its `AppReply`. The commands and
//! replies themselves are in `app_command`, which names nothing here.

use haskone_core::part::Part;

use crate::app_command::{
    AppCommand, AppReply, BatchItemResult, BatchItemValue, BatchOperation, BatchReply,
    HostActionError,
};
use crate::commands;
use crate::native_runtime::Host;
use crate::settings::Unsaved;
use crate::shell::hotkey::HotkeyChange;

/// A command carried out on the interface thread
/// (`AppCommand::is_main_thread`), with the save it leaves to do off it.
pub enum OnMain {
    /// Carried out.
    Done(Result<AppReply, HostActionError>),
    /// Answered, with the change in effect; [`commands::save_change`]
    /// saves it.
    Saving {
        reply: Result<AppReply, HostActionError>,
        unsaved: Unsaved,
        command: &'static str,
    },
    /// The hotkey, registered and changed in memory: answered once
    /// `unsaved` is saved and [`commands::finish_hotkey`] has completed it.
    Hotkey(HotkeyChange),
}

/// Carries out a command on the interface thread, leaving what writes the
/// settings to do off it.
pub fn execute_on_main(host: &Host, command: AppCommand) -> OnMain {
    match command {
        AppCommand::SetLanguage { language } => {
            let (view, unsaved) = commands::set_language(host, language);
            OnMain::Saving {
                reply: Ok(AppReply::Settings(view)),
                unsaved,
                command: "set_language",
            }
        }
        AppCommand::SetTheme { theme } => {
            let (view, unsaved) = commands::set_theme(host, theme);
            OnMain::Saving {
                reply: Ok(AppReply::Settings(view)),
                unsaved,
                command: "set_theme",
            }
        }
        AppCommand::SetHotkey { hotkey } => match commands::set_hotkey(host, hotkey) {
            Ok(change) => OnMain::Hotkey(change),
            Err(error) => OnMain::Done(Err(error.into())),
        },
        AppCommand::SetHotkeyEnabled { enabled } => {
            match commands::set_hotkey_enabled(host, enabled) {
                Ok(change) => OnMain::Hotkey(change),
                Err(error) => OnMain::Done(Err(error.into())),
            }
        }
        command => OnMain::Done(execute(host, command)),
    }
}

impl OnMain {
    /// Completes the command on this thread, saves included, for callers
    /// that are not the interface thread.
    fn complete(self, host: &Host) -> Result<AppReply, HostActionError> {
        match self {
            OnMain::Done(reply) => reply,
            OnMain::Saving { reply, unsaved, .. } => {
                host.settings().save(&unsaved).map_err(|error| {
                    HostActionError::Message(argus_core::os_message::io_error(&error))
                })?;
                reply
            }
            OnMain::Hotkey(change) => {
                let saved = host.settings().save(&change.unsaved);
                let (result, undo) = commands::finish_hotkey(host, change.finish, saved);
                if let Some(undo) = undo {
                    // A failure is logged where the file is written.
                    let _ = host.settings().save(&undo);
                }
                Ok(AppReply::Settings(result?))
            }
        }
    }
}

pub fn execute(host: &Host, command: AppCommand) -> Result<AppReply, HostActionError> {
    let app = host.app();
    let dir = host.history_dir();
    match command {
        command @ (AppCommand::SetLanguage { .. }
        | AppCommand::SetTheme { .. }
        | AppCommand::SetHotkey { .. }
        | AppCommand::SetHotkeyEnabled { .. }) => execute_on_main(host, command).complete(host),
        AppCommand::DesktopShell => Ok(AppReply::DesktopShell(commands::desktop_shell())),
        AppCommand::RestartExplorer { pid, create_time } => {
            commands::restart_explorer(pid, create_time)?;
            Ok(AppReply::Unit)
        }
        AppCommand::RunTask(options) => {
            commands::run_task(host, options)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenUserAccounts => {
            commands::open_user_accounts(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::SignOutUser {
            user,
            domain,
            sessions,
        } => {
            commands::sign_out_user(app, user, domain, sessions)?;
            Ok(AppReply::Unit)
        }
        AppCommand::TaskManagerStatus => {
            Ok(AppReply::TaskManagerStatus(commands::task_manager_status()?))
        }
        AppCommand::OpenNativeTaskManager => {
            commands::open_native_task_manager()?;
            Ok(AppReply::Unit)
        }
        AppCommand::ManageTaskManager { action } => Ok(AppReply::TaskManagerStatus(
            commands::manage_task_manager(action)?,
        )),
        AppCommand::SetInterval { ms } => {
            commands::set_interval(app, ms);
            Ok(AppReply::Unit)
        }
        AppCommand::SetPaused { paused } => {
            commands::set_paused(app, paused);
            Ok(AppReply::Unit)
        }
        AppCommand::ProcessDetails {
            pid,
            create_time,
            path,
        } => Ok(AppReply::ProcessDetails(commands::process_details(
            pid,
            create_time,
            path,
        ))),
        AppCommand::CheckSignature { path } => {
            Ok(AppReply::Signature(commands::check_signature(app, &path)))
        }
        AppCommand::InspectProcess(request) => Ok(AppReply::Inspection(
            argus_service::inspector::query(request),
        )),
        AppCommand::DiskDetails { index } => Ok(AppReply::DiskDetails(Box::new(
            commands::disk_details(index),
        ))),
        AppCommand::KillProcess {
            pid,
            create_time,
            force,
        } => {
            commands::kill_process(app, pid, create_time, force)?;
            Ok(AppReply::Unit)
        }
        AppCommand::CreateDump { pid, create_time } => Ok(AppReply::Text(commands::create_dump(
            app,
            pid,
            create_time,
        )?)),
        AppCommand::RegisteredDebugger => {
            Ok(AppReply::OptionalText(commands::registered_debugger()))
        }
        AppCommand::DebugProcess { pid, create_time } => {
            commands::debug_process(app, pid, create_time)?;
            Ok(AppReply::Unit)
        }
        AppCommand::ControlProcessWindow {
            pid,
            create_time,
            window,
            action,
        } => {
            commands::control_process_window(app, pid, create_time, window, action)?;
            Ok(AppReply::Unit)
        }
        AppCommand::RevealInExplorer { path } => {
            commands::reveal_in_explorer(path)?;
            Ok(AppReply::Unit)
        }
        AppCommand::GetSettings => Ok(AppReply::Settings(commands::get_settings(host))),
        AppCommand::PrivilegedServiceStatus => Ok(AppReply::PrivilegedServiceStatus(
            commands::privileged_service_status()?,
        )),
        AppCommand::ManagePrivilegedService { action } => Ok(AppReply::PrivilegedServiceStatus(
            commands::manage_privileged_service(app, action)?,
        )),
        AppCommand::AdministratorStatus => Ok(AppReply::AdministratorStatus(
            commands::administrator_status(host),
        )),
        AppCommand::SetAdministratorMode {
            enabled,
            defer,
            repair,
        } => Ok(AppReply::AdministratorStatus(
            commands::set_administrator_mode(host, enabled, defer, repair)?,
        )),
        AppCommand::ApplyAdministratorMode => {
            commands::apply_administrator_mode(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::CompleteOnboarding { version } => Ok(AppReply::Settings(
            commands::complete_onboarding(host, version)?,
        )),
        AppCommand::SetWhatsNew { enabled } => {
            Ok(AppReply::Settings(commands::set_whats_new(host, enabled)?))
        }
        AppCommand::SetUpdateNotify { enabled } => Ok(AppReply::Settings(
            commands::set_update_notify(host, enabled)?,
        )),
        AppCommand::SetHardwareAcceleration { enabled } => Ok(AppReply::Settings(
            commands::set_hardware_acceleration(host, enabled)?,
        )),
        AppCommand::SetGraphicsAdapter { adapter } => Ok(AppReply::Settings(
            commands::set_graphics_adapter(host, adapter)?,
        )),
        AppCommand::NoteVersionSeen => Ok(AppReply::Settings(commands::note_version_seen(host)?)),
        AppCommand::SetCloseToTray { enabled } => Ok(AppReply::Settings(
            commands::set_close_to_tray(host, enabled)?,
        )),
        AppCommand::SetAiAccess { enabled } => {
            Ok(AppReply::Settings(commands::set_ai_access(host, enabled)?))
        }
        AppCommand::AiAccessStatus => {
            Ok(AppReply::AiAccessStatus(commands::ai_access_status(host)))
        }
        AppCommand::SetTray(patch) => Ok(AppReply::Settings(commands::set_tray(host, patch)?)),
        AppCommand::SetDesktopMonitor(patch) => Ok(AppReply::Settings(
            commands::set_desktop_monitor(host, patch)?,
        )),
        AppCommand::SetTaskbarMonitor(patch) => Ok(AppReply::Settings(
            commands::set_taskbar_monitor(host, patch)?,
        )),
        AppCommand::SetThresholds(patch) => {
            Ok(AppReply::Settings(commands::set_thresholds(host, patch)?))
        }
        AppCommand::SetBackgroundIntervals { minimized, tray } => Ok(AppReply::Settings(
            commands::set_background_intervals(host, minimized, tray)?,
        )),
        AppCommand::SuspendHotkey => {
            commands::suspend_hotkey(host);
            Ok(AppReply::Unit)
        }
        AppCommand::ResumeHotkey => Ok(AppReply::Settings(commands::resume_hotkey(host))),
        AppCommand::SetAutostart { enabled } => {
            Ok(AppReply::Settings(commands::set_autostart(host, enabled)?))
        }
        AppCommand::SetRules { rules } => Ok(AppReply::Settings(commands::set_rules(host, rules)?)),
        AppCommand::RuleStats => Ok(AppReply::RuleStats(commands::rule_stats(app))),
        AppCommand::HistoryRange => Ok(AppReply::HistoryRange(commands::history_range(dir))),
        AppCommand::HistoryPoints {
            from,
            to,
            bucket,
            origin,
            keys,
        } => Ok(AppReply::Series(commands::history_points(
            dir, from, to, bucket, origin, keys,
        ))),
        AppCommand::HistoryEvents { from, to } => Ok(AppReply::HistoryEvents(
            commands::history_events(dir, from, to)?,
        )),
        AppCommand::HistoryChannels { from, to } => Ok(AppReply::HistoryChannels(
            commands::history_channels(dir, from, to),
        )),
        AppCommand::HistoryFrame { ts } => {
            Ok(AppReply::HistoryFrame(commands::history_frame(dir, ts)))
        }
        AppCommand::HistoryTable {
            from,
            to,
            trend,
            points,
        } => Ok(AppReply::HistoryTable(commands::history_table(
            dir, from, to, trend, points,
        )?)),
        AppCommand::HistoryUsage => Ok(AppReply::HistoryUsage(commands::history_usage(host))),
        AppCommand::WatchProcess { action } => Ok(AppReply::WatchProcess(commands::watch_process(
            host, action,
        )?)),
        AppCommand::WatchPoints {
            pid,
            create_time,
            from,
            to,
            bucket,
            origin,
            keys,
        } => Ok(AppReply::Series(commands::watch_points(
            dir,
            pid,
            create_time,
            from,
            to,
            bucket,
            origin,
            keys,
        )?)),
        AppCommand::SetHistoryEnabled { enabled } => Ok(AppReply::Settings(
            commands::set_history_enabled(host, enabled)?,
        )),
        AppCommand::SetHistoryOptions { options } => Ok(AppReply::Settings(
            commands::set_history_options(host, options)?,
        )),
        AppCommand::HistoryMove { dir, move_records } => Ok(AppReply::Settings(
            commands::history_move(host, dir, move_records)?,
        )),
        AppCommand::HistoryResetDir { move_records } => Ok(AppReply::Settings(
            commands::history_reset_dir(host, move_records)?,
        )),
        AppCommand::HistoryOpenDir => {
            commands::history_open_dir(host).map_err(super::history::history_error_message)?;
            Ok(AppReply::Unit)
        }
        AppCommand::SetKernelSensors { enabled, replace } => {
            match commands::set_kernel_sensors(host, enabled, replace) {
                Ok(view) => Ok(AppReply::Settings(view)),
                // The card asks whether to replace it, not only shows it.
                Err(error) if error.replaceable => Ok(AppReply::SensorDriverForeign(error.message)),
                Err(error) => Err(HostActionError::guided(
                    error.message,
                    error.help.and_then(crate::help::Help::from_name),
                )),
            }
        }
        AppCommand::ClearHistory => {
            commands::clear_history(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::Quit => {
            commands::quit(host);
            Ok(AppReply::Unit)
        }
        AppCommand::UpdateStatus => Ok(AppReply::UpdateStatus(commands::update_status(host))),
        AppCommand::CheckUpdate => Ok(AppReply::UpdateStatus(commands::check_update(host))),
        AppCommand::InstallUpdate => {
            commands::install_update(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::SetUpdateSettings {
            check,
            channel,
            route,
            proxy,
        } => Ok(AppReply::Settings(commands::set_update_settings(
            host, check, channel, route, proxy,
        )?)),
        AppCommand::OpenReleasePage { version } => {
            commands::open_release_page(version)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenSensorDriverPage => {
            commands::open_sensor_driver_page()?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenHomepage => {
            commands::open_homepage()?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenRepository => {
            commands::open_repository()?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenDownloadPage => {
            commands::open_download_page()?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenProjectPage { page } => {
            commands::open_project_page(page)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenHelp { help } => {
            commands::open_help(help)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenLatestRelease => {
            commands::open_latest_release()?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenCommunityLink { id } => {
            commands::open_community_link(&id)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenLogDir => {
            commands::open_log_dir(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenThemesDir => {
            commands::open_themes_dir(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::PortableCleanup { delete_data } => Ok(AppReply::PortableCleanup(
            crate::portable_cleanup::run(host, delete_data)?,
        )),
        AppCommand::RevealPortableAndQuit => {
            crate::portable_cleanup::reveal_and_quit(host)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenWindowsAppsSettings => {
            crate::portable_cleanup::open_windows_apps_settings()?;
            Ok(AppReply::Unit)
        }
        AppCommand::ListServices => Ok(AppReply::Services(commands::list_services(app)?)),
        AppCommand::ControlService { name, action } => {
            commands::control_service(app, name, action)?;
            Ok(AppReply::Unit)
        }
        AppCommand::SetServiceStartType { name, start_type } => {
            commands::set_service_start_type(app, name, start_type)?;
            Ok(AppReply::Unit)
        }
        AppCommand::DeleteService { name } => Ok(AppReply::ServiceDeletion(
            commands::delete_service(app, name)?,
        )),
        AppCommand::SetServiceStartTypeRegistry { name, start_type } => {
            commands::set_service_start_type_registry(app, name, start_type)?;
            Ok(AppReply::Unit)
        }
        AppCommand::OpenServicesConsole => {
            commands::open_services_console()?;
            Ok(AppReply::Unit)
        }
        AppCommand::ListStartup => Ok(AppReply::Startup(commands::list_startup(app))),
        AppCommand::DevStack { diagnose } => commands::dev_stack(host, diagnose)
            .map(AppReply::DevStack)
            .map_err(HostActionError::Message),
        AppCommand::DevStackStart => commands::dev_stack_start(host, Part::Web)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevStackStop => commands::dev_stack_stop(host, Part::Web)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevAiStart => commands::dev_stack_start(host, Part::Ai)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevAiStop => commands::dev_stack_stop(host, Part::Ai)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevStackFix { number, text } => commands::dev_stack_fix(host, number, &text)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevAiConnect { tool, on } => commands::dev_ai_connect(host, &tool, on)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevAiModel { name, change } => commands::dev_ai_model(host, &name, change)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevAiModelSearch { query } => commands::dev_ai_model_search(&query)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevAiActivity => commands::dev_ai_activity(host)
            .map(AppReply::DevAiActivity)
            .map_err(HostActionError::Message),
        AppCommand::NetDevices { discover } => {
            Ok(AppReply::NetDevices(crate::net_devices::look(discover)))
        }
        AppCommand::Weather { place, fahrenheit } => Ok(AppReply::Weather(
            crate::weather::forecast(&place, fahrenheit),
        )),
        AppCommand::DevStackLogs { program, wrong } => Ok(AppReply::DevStackLogs(
            crate::stack_logs::log_look(host, &program, wrong),
        )),
        AppCommand::DevAiRouter { range } => commands::dev_ai_router(host, &range)
            .map(AppReply::DevAiRouter)
            .map_err(HostActionError::Message),
        AppCommand::DevAiRouterChange { change } => commands::dev_ai_router_change(host, change)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevAiRouterKey => commands::dev_ai_router_key(host)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevShare => Ok(AppReply::DevShare(commands::dev_share(host))),
        AppCommand::DevShareChange { change } => commands::dev_share_change(host, change)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevAiChat { step } => commands::dev_ai_chat(host, step)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevAiChatFile { file } => commands::dev_ai_chat_file(host, file)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevAiPause { on } => commands::dev_ai_pause(host, on)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackHosts => commands::dev_stack_hosts(host)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackTrust => commands::dev_stack_trust(host)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackOpen { target } => commands::dev_stack_open(host, target)
            .map(|()| AppReply::Unit)
            .map_err(HostActionError::Message),
        AppCommand::DevStackVersion {
            action,
            service,
            version,
        } => commands::dev_stack_version(host, action, &service, &version)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackSet { setting, value } => {
            commands::dev_stack_set(host, &setting, &value)
                .map(AppReply::Text)
                .map_err(HostActionError::Message)
        }
        AppCommand::DevStackPickWww => commands::dev_stack_pick_www(host)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackNewProject { name } => commands::dev_stack_new_project(host, &name)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackSetup { from } => commands::dev_stack_setup(host, from.as_ref())
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevStackPickRoot => commands::dev_stack_pick_root(host)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::DevSitePhp { site, version } => {
            commands::dev_site_php(host, &site, version.as_deref())
                .map(AppReply::Text)
                .map_err(HostActionError::Message)
        }
        AppCommand::DevSiteApp { site, on } => commands::dev_site_app(host, &site, on)
            .map(AppReply::Text)
            .map_err(HostActionError::Message),
        AppCommand::SetStartupEnabled { id, enabled } => {
            commands::set_startup_enabled(id, enabled)?;
            Ok(AppReply::Unit)
        }
        AppCommand::DeleteStartupItem { id } => {
            commands::delete_startup_item(id)?;
            Ok(AppReply::Unit)
        }
        AppCommand::ListConnections => Ok(AppReply::Connections(commands::list_connections())),
        AppCommand::CloseConnection {
            local_address,
            local_port,
            remote_address,
            remote_port,
        } => {
            commands::close_connection(
                app,
                local_address,
                local_port,
                remote_address,
                remote_port,
            )?;
            Ok(AppReply::Unit)
        }
        AppCommand::FindLockers { paths } => {
            Ok(AppReply::LockReport(commands::find_lockers(paths)?))
        }
        AppCommand::PickPath { folder, task } => Ok(AppReply::OptionalText(commands::pick_path(
            host, folder, task,
        ))),
        AppCommand::ExportConfig { path, preferences } => {
            commands::export_config(host, path, preferences)?;
            Ok(AppReply::Unit)
        }
        AppCommand::ReadConfigImport { path } => Ok(AppReply::ImportedConfig(Box::new(
            commands::read_config_import(path)?,
        ))),
        AppCommand::ApplyImportedSettings { settings } => Ok(AppReply::SettingsBackup(Box::new(
            commands::apply_imported_settings(host, *settings)?,
        ))),
        AppCommand::FinishConfigImport {
            previous_settings,
            prefs_write,
        } => {
            commands::finish_config_import(host, *previous_settings, prefs_write)?;
            Ok(AppReply::Unit)
        }
        AppCommand::ProcessBatch(batch) => {
            let command_name = batch.operation.command_name().to_owned();
            let results = batch
                .targets
                .into_iter()
                .map(|target| {
                    let result = match &batch.operation {
                        BatchOperation::KillProcess { force } => {
                            commands::kill_process(app, target.pid, target.create_time, *force)
                                .map(|()| BatchItemValue::Done)
                        }
                        BatchOperation::KillProcessTree => {
                            commands::kill_process_tree(app, target.pid, target.create_time)
                                .map(BatchItemValue::TreeKill)
                        }
                        BatchOperation::SetPriority(priority) => {
                            commands::set_priority(app, target.pid, target.create_time, *priority)
                                .map(BatchItemValue::Priority)
                        }
                        BatchOperation::SetEfficiencyMode(on) => {
                            commands::set_efficiency_mode(app, target.pid, target.create_time, *on)
                                .map(|()| BatchItemValue::Done)
                        }
                        BatchOperation::SetIoPriority(priority) => commands::set_io_priority(
                            app,
                            target.pid,
                            target.create_time,
                            *priority,
                        )
                        .map(|()| BatchItemValue::Done),
                        BatchOperation::SetMemoryPriority(priority) => {
                            commands::set_memory_priority(
                                app,
                                target.pid,
                                target.create_time,
                                *priority,
                            )
                            .map(|()| BatchItemValue::Done)
                        }
                        BatchOperation::SetCpuSets(sets) => {
                            commands::set_cpu_sets(app, target.pid, target.create_time, *sets)
                                .map(|()| BatchItemValue::Done)
                        }
                        BatchOperation::SetSuspended(suspend) => {
                            commands::set_suspended(app, target.pid, target.create_time, *suspend)
                                .map(|()| BatchItemValue::Done)
                        }
                    };
                    BatchItemResult {
                        pid: target.pid,
                        result,
                    }
                })
                .collect();
            Ok(AppReply::Batch(BatchReply {
                kind: batch.kind,
                command: command_name,
                name: batch.name,
                priority: batch.priority,
                on: batch.on,
                picked: batch.picked,
                results,
            }))
        }
    }
}
