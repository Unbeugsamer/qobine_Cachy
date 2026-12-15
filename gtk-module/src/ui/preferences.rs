use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use cli_module::ParsedDisconnect;
use cli_module::SharedPlaybackConfig;
use gtk::gio;
use gtk::prelude::*;
use gtk4 as gtk;

use adw::prelude::*;
use controls_module::controls::Controls;
use libadwaita as adw;
use player_module::AudioQuality;
use player_module::database::Configuration;
use player_module::database::Database;
use tokio::sync::mpsc;

use crate::{UiEventSender, ui::appearance::Appearance};

pub fn build_preferences_menu(
    app: &adw::Application,
    appearance: &Rc<Appearance>,
    controls: &Controls,
    database: Arc<Database>,
    audio_cache_ttl_sender: &mpsc::UnboundedSender<u32>,
    ui_event_sender: &UiEventSender,
) -> gtk::MenuButton {
    let menu = gio::Menu::new();
    menu.append(Some("Qobuz Account"), Some("app.account"));
    menu.append(Some("Preferences"), Some("app.preferences"));
    let application = gio::Menu::new();
    application.append(Some("Keyboard Shortcuts"), Some("app.shortcuts"));
    application.append(Some("About Qobine Plasma"), Some("app.about"));
    application.append(Some("Quit"), Some("app.exit"));
    menu.append_section(None, &application);

    let menu_model = gtk::PopoverMenu::from_model(Some(&menu));
    menu_model.add_css_class("plasma-app-menu");

    let button = gtk::MenuButton::new();
    button.set_icon_name("open-menu-symbolic");
    button.set_popover(Some(&menu_model));

    let quit_action = gio::SimpleAction::new("exit", None);

    quit_action.connect_activate({
        let ui_event_sender = ui_event_sender.clone();

        move |_, _| {
            if let Err(error) = ui_event_sender.send(crate::UiEvent::Exit) {
                tracing::error!("Error sending UI event: {error}");
            }
        }
    });

    let preferences_action = gio::SimpleAction::new("preferences", None);

    preferences_action.connect_activate({
        let app = app.clone();
        let appearance = appearance.clone();
        let controls = controls.clone();
        let audio_cache_ttl_sender = audio_cache_ttl_sender.clone();
        let ui_event_sender = ui_event_sender.clone();

        move |_, _| {
            show_preferences_dialog(
                &app,
                &appearance,
                controls.clone(),
                database.clone(),
                audio_cache_ttl_sender.clone(),
                &ui_event_sender,
            );
        }
    });

    let shortcuts_action = gio::SimpleAction::new("shortcuts", None);
    shortcuts_action.connect_activate({
        let app = app.clone();

        move |_, _| {
            let Some(window) = app.active_window() else {
                return;
            };

            let dialog = adw::ShortcutsDialog::new();
            for (heading, actions) in [
                (
                    "General",
                    &[
                        ("Qobuz Account", "app.account"),
                        ("Preferences", "app.preferences"),
                        ("Keyboard Shortcuts", "app.shortcuts"),
                        ("Quit", "app.exit"),
                    ][..],
                ),
                (
                    "Search and library",
                    &[
                        ("Search the Qobuz catalog", "win.catalog-search"),
                        ("Search My Music", "win.library-search"),
                        ("Filter current view", "win.library-filter"),
                    ][..],
                ),
                (
                    "Playback",
                    &[
                        ("Toggle Now Playing", "win.player-fullscreen"),
                        ("Leave Now Playing", "win.leave-player-fullscreen"),
                    ][..],
                ),
            ] {
                let section = adw::ShortcutsSection::new(Some(heading));
                for (title, action) in actions {
                    section.add(adw::ShortcutsItem::from_action(title, action));
                }
                dialog.add(section);
            }
            dialog.present(Some(&window));
        }
    });

    let about_action = gio::SimpleAction::new("about", None);
    about_action.connect_activate({
        let app = app.clone();

        move |_, _| {
            let Some(window) = app.active_window() else {
                return;
            };

            let dialog = adw::AboutDialog::builder()
                .application_name(crate::APP_NAME)
                .application_icon(crate::APP_ID)
                .developers([
                    "Sofus Addington (Qobine upstream)",
                    "Qobine Plasma contributors",
                ])
                .website("https://github.com/Unbeugsamer/qobine_Cachy")
                .issue_url("https://github.com/Unbeugsamer/qobine_Cachy/issues")
                .build();

            dialog.present(Some(&window));
        }
    });

    app.add_action(&shortcuts_action);
    app.add_action(&about_action);

    app.set_accels_for_action("app.shortcuts", &["<Control>question"]);
    app.set_accels_for_action("app.preferences", &["<Control>comma"]);
    app.set_accels_for_action("app.exit", &["<Control>q"]);

    app.add_action(&preferences_action);
    app.add_action(&quit_action);

    button
}

fn preferences_dialog(appearance: &Rc<Appearance>) -> adw::PreferencesDialog {
    let dialog = adw::PreferencesDialog::new();
    dialog.add_css_class("plasma-preferences");
    dialog.add(&general_preferences(appearance));
    for page in appearance.preferences() {
        dialog.add(&page);
    }
    dialog
}

pub(super) fn general_preferences(appearance: &Rc<Appearance>) -> adw::PreferencesPage {
    let page = adw::PreferencesPage::builder()
        .title("General")
        .name("general")
        .icon_name("emblem-system-symbolic")
        .build();
    let window = adw::PreferencesGroup::builder().title("Window").build();
    let close = adw::ComboRow::builder()
        .title("When closing the window")
        .model(&gtk::StringList::new(&[
            "Quit application",
            "Keep playing in background",
        ]))
        .selected(u32::from(!appearance.quits_on_close()))
        .build();
    let failure = adw::ActionRow::builder()
        .title("Could not save the window preference")
        .visible(false)
        .build();
    close.connect_selected_notify(glib::clone!(
        #[weak]
        appearance,
        #[weak]
        failure,
        move |row| {
            let quit = row.selected() == 0;
            if quit != appearance.quits_on_close() {
                let saved = appearance.set_quit_on_close(quit);
                if !saved {
                    row.set_selected(u32::from(!appearance.quits_on_close()));
                }
                failure.set_visible(!saved);
            }
        }
    ));
    window.add(&close);
    window.add(&failure);
    page.add(&window);

    let application = adw::PreferencesGroup::builder()
        .title("Application")
        .build();
    for (title, action, icon) in [
        ("Qobuz Account", "app.account", "avatar-default-symbolic"),
        (
            "Keyboard Shortcuts",
            "app.shortcuts",
            "preferences-desktop-keyboard-shortcuts-symbolic",
        ),
        ("About Qobine Plasma", "app.about", "help-about-symbolic"),
        ("Quit", "app.exit", "application-exit-symbolic"),
    ] {
        let row = adw::ActionRow::builder()
            .title(title)
            .activatable(true)
            .action_name(action)
            .build();
        row.add_prefix(&gtk::Image::from_icon_name(icon));
        application.add(&row);
    }
    page.add(&application);
    page
}

fn show_preferences_dialog(
    app: &adw::Application,
    appearance: &Rc<Appearance>,
    controls: Controls,
    database: Arc<Database>,
    audio_cache_ttl_sender: mpsc::UnboundedSender<u32>,
    ui_event_sender: &UiEventSender,
) {
    let app = app.clone();
    let appearance = appearance.clone();
    let ui_event_sender = ui_event_sender.clone();
    glib::MainContext::default().spawn_local(async move {
        let dialog = preferences_dialog(&appearance);
        if let Ok(mut configuration) = database.get_configuration().await {
            let storage_error = match database.protected_disconnect().await {
                Ok(Some((server_url, password))) => {
                    configuration.disconnect_server_url = Some(server_url);
                    configuration.disconnect_password = Some(password);
                    None
                }
                Ok(None) => None,
                Err(error) => Some(error.to_string()),
            };
            let playback = adw::PreferencesPage::builder()
                .name("playback")
                .title("Playback")
                .icon_name("media-playback-start-symbolic")
                .build();
            let storage = adw::PreferencesPage::builder()
                .name("storage")
                .title("Storage")
                .icon_name("drive-harddisk-symbolic")
                .build();
            storage.add(&cache_group(
                &app,
                &controls,
                audio_cache_ttl_sender,
                &configuration,
            ));
            playback.add(&audio_group(controls.clone(), &configuration));
            playback.add(&queue_group(controls, &configuration));
            playback.add(&shared_playback_group(
                &configuration,
                &ui_event_sender,
                database,
                storage_error.as_deref(),
            ));
            dialog.add(&playback);
            dialog.add(&storage);
        }

        #[cfg(target_os = "linux")]
        dialog.add(&appearance.graphics_preferences());

        if let Some(window) = app.active_window() {
            dialog.present(Some(&window));
        }
    });
}

fn cache_group(
    app: &adw::Application,
    controls: &Controls,
    audio_cache_ttl_sender: mpsc::UnboundedSender<u32>,
    configuration: &Configuration,
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Cache");

    let initial_cache_dir = configuration.cache_directory.clone();

    let row = adw::ActionRow::new();
    row.set_title("Cache directory");
    row.set_subtitle_lines(1);

    let initial_subtitle = initial_cache_dir.display().to_string();

    row.set_subtitle(&initial_subtitle);
    row.set_activatable(true);

    row.connect_activated({
        glib::clone!(
            #[weak]
            app,
            #[weak]
            row,
            #[strong]
            initial_cache_dir,
            #[strong]
            controls,
            move |_| {
                let file_dialog = gtk::FileDialog::builder()
                    .title("Select cache directory")
                    .modal(true)
                    .build();

                let gfile = gio::File::for_path(initial_cache_dir.clone());
                file_dialog.set_initial_folder(Some(&gfile));

                file_dialog.select_folder(
                    app.active_window().as_ref(),
                    gio::Cancellable::NONE,
                    glib::clone!(
                        #[weak]
                        row,
                        #[strong]
                        controls,
                        move |result| {
                            if let Ok(folder) = result
                                && let Some(path) = folder.path()
                            {
                                row.set_subtitle(&path.display().to_string());
                                controls.set_audio_cache_directory(path);
                            }
                        }
                    ),
                );
            }
        )
    });

    group.add(&row);
    group.add(&cache_ttl_row(audio_cache_ttl_sender, configuration));

    group
}

fn cache_ttl_row(
    audio_cache_ttl_sender: mpsc::UnboundedSender<u32>,
    configuration: &Configuration,
) -> adw::ComboRow {
    let row = adw::ComboRow::new();
    row.set_title("Cache time to live");

    let mut options = vec!["Disabled", "1 hour", "1 month", "3 months"];

    let ttl = configuration.cache_ttl_hours;

    // 1 month = 720 hours
    // 3 moths = 2160 hours

    if ![0, 1, 720, 2160].contains(&ttl) {
        options.push("Other");
    }

    let selected = match ttl {
        0 => 0,
        1 => 1,
        720 => 2,
        2160 => 3,
        _ => 4,
    };

    let model = gtk::StringList::new(&options);

    row.set_model(Some(&model));
    row.set_selected(selected);

    row.connect_selected_notify(move |r| {
        let hours = match r.selected() {
            1 => 1,
            2 => 720,
            3 => 2160,
            _ => 0,
        };
        _ = audio_cache_ttl_sender.send(hours);
    });

    row
}

fn audio_group(controls: Controls, configuration: &Configuration) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Audio");

    let initial_selected = match configuration.max_audio_quality {
        AudioQuality::Mp3 => 0,
        AudioQuality::CD => 1,
        AudioQuality::HIFI96 => 2,
        AudioQuality::HIFI192 => 3,
    };

    let quality = adw::ComboRow::new();
    quality.set_title("Audio quality");

    let model = gtk::StringList::new(&[
        AudioQuality::Mp3.to_label_str(),
        AudioQuality::CD.to_label_str(),
        AudioQuality::HIFI96.to_label_str(),
        AudioQuality::HIFI192.to_label_str(),
    ]);

    quality.set_model(Some(&model));
    quality.set_selected(initial_selected);

    quality.connect_selected_notify({
        let controls = controls.clone();
        move |r| {
            let value = match r.selected() {
                0 => AudioQuality::Mp3,
                1 => AudioQuality::CD,
                2 => AudioQuality::HIFI96,
                _ => AudioQuality::HIFI192,
            };
            controls.set_audio_max_quality(value);
        }
    });

    group.add(&quality);

    let file_based_streaming = adw::SwitchRow::new();
    file_based_streaming.set_title("Use file based streaming");
    file_based_streaming.set_active(configuration.use_file_based_streaming);

    file_based_streaming.connect_active_notify({
        let controls = controls;
        move |row| {
            controls.set_use_file_based_streaming(row.is_active());
        }
    });

    group.add(&file_based_streaming);
    group
}

fn queue_group(controls: Controls, configuration: &Configuration) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Queue");

    let auto_play = adw::SwitchRow::new();
    auto_play.set_title("Add similar tracks to empty queue");
    auto_play.set_active(configuration.auto_play);

    auto_play.connect_active_notify(move |row| {
        controls.set_auto_play(row.is_active());
    });

    group.add(&auto_play);
    group
}

fn shared_playback_group(
    configuration: &Configuration,
    ui_event_sender: &UiEventSender,
    database: Arc<Database>,
    storage_error: Option<&str>,
) -> adw::PreferencesGroup {
    let group = adw::PreferencesGroup::new();
    group.set_title("Shared playback");

    let info = gtk::Button::builder()
        .icon_name("info-outline-symbolic")
        .tooltip_text("Open Disconnect information page")
        .css_classes(["flat"])
        .build();

    info.connect_clicked(move |_| {
        if let Err(error) = gio::AppInfo::launch_default_for_uri(
            "https://github.com/Unbeugsamer/qobine_Cachy/blob/codex/cachy-gtk-modernization/docs/PHASE-3E.md",
            None::<&gio::AppLaunchContext>,
        ) {
            tracing::error!("Failed to open information page: {error}");
        }
    });

    group.set_header_suffix(Some(&info));

    /*
     * Shared playback type.
     */

    let playback_type_row = adw::ActionRow::new();
    playback_type_row.set_title("Shared playback type");

    let playback_type = adw::ToggleGroup::new();
    playback_type.set_homogeneous(true);
    playback_type.set_can_shrink(true);
    playback_type.set_valign(gtk::Align::Center);

    let disabled_toggle = adw::Toggle::builder()
        .name("disabled")
        .label("Disabled")
        .build();

    let connect_toggle = adw::Toggle::builder()
        .name("connect")
        .label("Connect")
        .build();

    let disconnect_toggle = adw::Toggle::builder()
        .name("disconnect")
        .label("Disconnect")
        .build();

    playback_type.add(disabled_toggle);
    playback_type.add(connect_toggle);
    disconnect_toggle.set_enabled(storage_error.is_none());
    playback_type.add(disconnect_toggle);

    let initial_type = if configuration.enable_connect {
        "connect"
    } else if configuration.enable_disconnect {
        "disconnect"
    } else {
        "disabled"
    };

    playback_type.set_active_name(Some(initial_type));
    playback_type_row.add_suffix(&playback_type);

    /*
     * Connect configuration.
     */

    let connect_device_row = adw::EntryRow::new();
    connect_device_row.set_title("Device name");
    connect_device_row.set_text(configuration.device_name.as_deref().unwrap_or_default());

    /*
     * Disconnect configuration.
     */

    let server_row = adw::EntryRow::new();
    server_row.set_title("HTTPS server URL");
    server_row.set_text(
        configuration
            .disconnect_server_url
            .as_deref()
            .unwrap_or_default(),
    );

    let password_row = adw::PasswordEntryRow::new();
    password_row.set_title("Disconnect v2 access key");
    password_row.set_text(
        configuration
            .disconnect_password
            .as_deref()
            .unwrap_or_default(),
    );

    let disconnect_device_row = adw::EntryRow::new();
    disconnect_device_row.set_title("Device name");
    disconnect_device_row.set_text(configuration.device_name.as_deref().unwrap_or_default());

    /*
     * Save button.
     */

    let save = adw::ButtonRow::new();
    save.set_title("Save shared playback configuration");
    save.add_css_class("suggested-action");
    save.set_sensitive(false);

    /*
     * Capture the initially persisted state.
     *
     * All stored values are included, including values belonging to the
     * inactive implementation.
     */

    let initial_connect_device_name = configuration.device_name.clone().unwrap_or_default();

    let initial_server_url = configuration
        .disconnect_server_url
        .clone()
        .unwrap_or_default();

    let initial_password = configuration
        .disconnect_password
        .clone()
        .unwrap_or_default();

    let initial_disconnect_device_name = configuration.device_name.clone().unwrap_or_default();

    let initial_config = match initial_type {
        "connect" => SharedPlaybackConfig::Connect(initial_connect_device_name.clone()),

        "disconnect" => SharedPlaybackConfig::Disconnect(ParsedDisconnect {
            server_url: initial_server_url.clone(),
            password: initial_password.clone(),
            device_name: initial_disconnect_device_name.clone(),
        }),

        _ => SharedPlaybackConfig::None,
    };

    let saved_state = Rc::new(RefCell::new((
        initial_config,
        initial_connect_device_name,
        initial_server_url,
        initial_password,
        initial_disconnect_device_name,
    )));

    /*
     * Read the complete current form state.
     */

    let current_state = {
        let playback_type = playback_type.clone();
        let connect_device_row = connect_device_row.clone();
        let server_row = server_row.clone();
        let password_row = password_row.clone();
        let disconnect_device_row = disconnect_device_row.clone();

        Rc::new(move || {
            let connect_device_name = connect_device_row.text().trim().to_owned();

            let server_url = server_row.text().trim().to_owned();

            let password = password_row.text().to_string();

            let disconnect_device_name = disconnect_device_row.text().trim().to_owned();

            let config = match playback_type.active_name().as_deref() {
                Some("connect") => SharedPlaybackConfig::Connect(connect_device_name.clone()),

                Some("disconnect") => SharedPlaybackConfig::Disconnect(ParsedDisconnect {
                    server_url: server_url.clone(),
                    password: password.clone(),
                    device_name: disconnect_device_name.clone(),
                }),

                _ => SharedPlaybackConfig::None,
            };

            (
                config,
                connect_device_name,
                server_url,
                password,
                disconnect_device_name,
            )
        })
    };

    /*
     * Update row visibility, validate visible fields, and update the Save
     * button.
     */

    let validate = {
        let playback_type = playback_type.clone();
        let connect_device_row = connect_device_row.clone();
        let server_row = server_row.clone();
        let password_row = password_row.clone();
        let disconnect_device_row = disconnect_device_row.clone();
        let save = save.clone();
        let saved_state = saved_state.clone();
        let current_state = current_state.clone();

        Rc::new(move || {
            let active_name = playback_type.active_name();

            let connect_active = active_name.as_deref() == Some("connect");

            let disconnect_active = active_name.as_deref() == Some("disconnect");

            /*
             * Only show inputs belonging to the selected implementation.
             */

            connect_device_row.set_visible(connect_active);

            server_row.set_visible(disconnect_active);
            password_row.set_visible(disconnect_active);
            disconnect_device_row.set_visible(disconnect_active);

            /*
             * Only validate inputs belonging to the selected implementation.
             */

            let connect_name_valid =
                !connect_active || !connect_device_row.text().trim().is_empty();

            let server_valid = !disconnect_active
                || shared_playback_module::valid_server_url(server_row.text().trim());

            let password_valid = !disconnect_active
                || shared_playback_module::valid_access_key(password_row.text().as_str());

            let disconnect_name_valid =
                !disconnect_active || !disconnect_device_row.text().trim().is_empty();

            connect_device_row.set_css_classes(if connect_name_valid { &[] } else { &["error"] });

            server_row.set_css_classes(if server_valid { &[] } else { &["error"] });

            password_row.set_css_classes(if password_valid { &[] } else { &["error"] });

            disconnect_device_row.set_css_classes(if disconnect_name_valid {
                &[]
            } else {
                &["error"]
            });

            let valid =
                connect_name_valid && server_valid && password_valid && disconnect_name_valid;

            let changed = *saved_state.borrow() != current_state();

            save.set_sensitive(valid && changed);
        })
    };

    playback_type.connect_active_name_notify({
        let validate = validate.clone();

        move |_| {
            validate();
        }
    });

    connect_device_row.connect_changed({
        let validate = validate.clone();

        move |_| {
            validate();
        }
    });

    server_row.connect_changed({
        let validate = validate.clone();

        move |_| {
            validate();
        }
    });

    password_row.connect_changed({
        let validate = validate.clone();

        move |_| {
            validate();
        }
    });

    disconnect_device_row.connect_changed({
        let validate = validate.clone();

        move |_| {
            validate();
        }
    });

    /*
     * Apply and persist the configuration.
     */

    let feedback = adw::ActionRow::new();
    feedback.set_title("Disconnect storage");
    feedback.set_subtitle(storage_error.unwrap_or(""));
    feedback.set_visible(storage_error.is_some());
    save.connect_activated({
        let playback_type = playback_type.clone();
        let saved_state = saved_state.clone();
        let current_state = current_state.clone();
        let validate = validate.clone();
        let ui_event_sender = ui_event_sender.clone();
        let feedback = feedback.downgrade();

        move |button| {
            let (config, connect_device_name, server_url, password, disconnect_device_name) =
                current_state();
            let active_name = playback_type.active_name();
            let enable_connect = active_name.as_deref() == Some("connect");
            let enable_disconnect = active_name.as_deref() == Some("disconnect");
            let edit = {
                let saved = saved_state.borrow();
                server_url != saved.2 || password != saved.3
            };

            button.set_sensitive(false);
            let database = database.clone();
            let ui_event_sender = ui_event_sender.clone();
            let saved_state = saved_state.clone();
            let validate = validate.clone();
            let feedback = feedback.clone();
            glib::MainContext::default().spawn_local(async move {
                let name = if enable_disconnect {
                    &disconnect_device_name
                } else {
                    &connect_device_name
                };
                let result: player_module::AppResult<()> = async {
                    if edit {
                        database
                            .set_disconnect_config(&server_url, &password, name)
                            .await?;
                    }
                    database
                        .set_shared_playback_mode(name, enable_connect, enable_disconnect)
                        .await
                }
                .await;
                if let Some(feedback) = feedback.upgrade() {
                    feedback.set_visible(result.is_err());
                    if let Err(error) = &result {
                        feedback.set_subtitle(&error.to_string());
                    }
                }
                if result.is_ok() {
                    saved_state.replace((
                        config.clone(),
                        connect_device_name,
                        server_url,
                        password,
                        disconnect_device_name,
                    ));
                    let _ = ui_event_sender.send(crate::UiEvent::SharedPlaybackConfig(config));
                }
                validate();
            });
        }
    });

    group.add(&playback_type_row);
    group.add(&connect_device_row);
    group.add(&server_row);
    group.add(&password_row);
    group.add(&disconnect_device_row);
    group.add(&feedback);
    group.add(&save);

    validate();

    group
}
