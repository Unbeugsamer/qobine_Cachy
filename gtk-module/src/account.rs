use std::{cell::Cell, rc::Rc, sync::Arc, time::Duration};

use gtk4::{gio, glib, prelude::*};
use libadwaita::{self as adw, prelude::*};
use player_module::{
    client::{StreamClient, exchange_oauth_code},
    database::{Credentials, Database},
    error::PlayerError,
    protected_store::StorageError,
};
use tokio::sync::mpsc;
use webkit6::{
    NavigationPolicyDecision, NetworkSession, PolicyDecisionType, ResponsePolicyDecision, WebView,
    prelude::*,
};

use crate::{UiEvent, UiEventSender};

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    SignedOut,
    Preparing,
    Browser,
    Exchange,
    SignedIn,
    SigningOut,
}

impl State {
    fn begin_login(&mut self) -> bool {
        if *self != Self::SignedOut {
            return false;
        }
        *self = Self::Preparing;
        true
    }

    fn finish_browser(&mut self, has_code: bool) -> bool {
        if *self != Self::Browser {
            return false;
        }
        *self = if has_code {
            Self::Exchange
        } else {
            Self::SignedOut
        };
        true
    }

    fn finish_exchange(&mut self, success: bool) {
        *self = if success {
            Self::SignedIn
        } else {
            Self::SignedOut
        };
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StorageState {
    Checking,
    Ready,
    Failed(StorageError),
}

pub(super) struct Account {
    state: Cell<State>,
    storage: Cell<StorageState>,
    remembered: Cell<bool>,
    storage_label: gtk4::Label,
    remember: gtk4::CheckButton,
    retry_storage: gtk4::Button,
    parent: glib::WeakRef<adw::ApplicationWindow>,
    browser: glib::WeakRef<gtk4::Window>,
    dialog: adw::Dialog,
    status: gtk4::Label,
    message: gtk4::Label,
    login: gtk4::Button,
    logout: gtk4::Button,
    client: Arc<StreamClient>,
    database: Arc<Database>,
    events: mpsc::UnboundedSender<UiEvent>,
}

impl Account {
    pub(super) fn install(
        app: &adw::Application,
        parent: &adw::ApplicationWindow,
        client: Arc<StreamClient>,
        database: Arc<Database>,
        events: &UiEventSender,
    ) -> Rc<Self> {
        let status = gtk4::Label::new(None);
        let message = gtk4::Label::builder().wrap(true).build();
        let storage_label = gtk4::Label::builder().wrap(true).build();
        let remember = gtk4::CheckButton::with_label("Stay signed in");
        remember.set_active(true);
        let retry_storage = gtk4::Button::with_label("Check protected storage again");
        let login = gtk4::Button::with_label("Sign in to Qobuz");
        let logout = gtk4::Button::with_label("Sign out and quit");
        logout.add_css_class("destructive-action");
        let content = gtk4::Box::builder()
            .orientation(gtk4::Orientation::Vertical)
            .spacing(12)
            .margin_start(18)
            .margin_end(18)
            .margin_top(18)
            .margin_bottom(18)
            .build();
        for widget in [
            status.upcast_ref::<gtk4::Widget>(),
            storage_label.upcast_ref(),
            remember.upcast_ref(),
            retry_storage.upcast_ref(),
            message.upcast_ref(),
            login.upcast_ref(),
            logout.upcast_ref(),
        ] {
            content.append(widget);
        }
        let toolbar = adw::ToolbarView::new();
        toolbar.add_top_bar(&adw::HeaderBar::new());
        toolbar.set_content(Some(&content));
        let dialog = adw::Dialog::builder()
            .title("Qobuz Account")
            .content_width(380)
            .child(&toolbar)
            .build();
        let account = Rc::new(Self {
            state: Cell::new(State::SignedOut),
            storage: Cell::new(StorageState::Checking),
            remembered: Cell::new(false),
            storage_label,
            remember,
            retry_storage,
            parent: parent.downgrade(),
            browser: glib::WeakRef::new(),
            dialog,
            status,
            message,
            login,
            logout,
            client,
            database,
            events: events.clone(),
        });
        account.render("");
        account.login.connect_clicked({
            let account = Rc::downgrade(&account);
            move |_| {
                if let Some(account) = account.upgrade() {
                    account.sign_in();
                }
            }
        });
        account.logout.connect_clicked({
            let account = Rc::downgrade(&account);
            move |_| {
                if let Some(account) = account.upgrade() {
                    account.sign_out();
                }
            }
        });
        account.retry_storage.connect_clicked({
            let account = Rc::downgrade(&account);
            move |_| {
                if let Some(account) = account.upgrade() {
                    account.restore();
                }
            }
        });
        let action = gio::SimpleAction::new("account", None);
        action.connect_activate({
            let account = account.clone();
            move |_, _| account.present()
        });
        app.add_action(&action);
        app.set_accels_for_action("app.account", &["<Ctrl><Shift>a"]);
        account
    }

    fn present(&self) {
        if let Some(window) = self.browser.upgrade() {
            window.present();
        } else if let Some(parent) = self.parent.upgrade() {
            self.dialog.present(Some(&parent));
        }
    }

    fn render(&self, message: &str) {
        let state = self.state.get();
        self.status.set_label(match state {
            State::SignedOut => "Signed out",
            State::Preparing => "Preparing sign-in…",
            State::Browser => "Sign-in window open",
            State::Exchange => "Completing sign-in…",
            State::SignedIn => "Signed in to Qobuz",
            State::SigningOut => "Signing out…",
        });
        let storage = self.storage.get();
        self.storage_label.set_label(&match storage {
            StorageState::Checking => "Checking protected storage…".into(),
            StorageState::Ready if state == State::SignedIn && !self.remembered.get() => {
                "This sign-in is kept in memory until you quit.".into()
            }
            StorageState::Ready => "Protected storage is available.".into(),
            StorageState::Failed(error) => error.to_string(),
        });
        self.remember.set_visible(state == State::SignedOut);
        self.remember.set_sensitive(storage == StorageState::Ready);
        self.login
            .set_visible(state == State::SignedOut && storage == StorageState::Ready);
        self.retry_storage.set_visible(
            matches!(storage, StorageState::Failed(_))
                && matches!(state, State::SignedOut | State::SignedIn),
        );
        self.logout.set_visible(state == State::SignedIn);
        self.message.set_label(message);
        self.message.set_visible(!message.is_empty());
    }

    pub(super) fn restore(self: &Rc<Self>) {
        self.storage.set(StorageState::Checking);
        self.render("");
        let account = self.clone();
        glib::MainContext::default().spawn_local(async move {
            let stored = account.database.get_credentials().await;
            let status = match stored {
                Ok(Some(credentials)) if account.state.get() == State::SignedOut => {
                    let saved_queue = account.database.get_tracklist().await;
                    if account.client.set_credentials(credentials).await.is_ok() {
                        account.remembered.set(true);
                        account.state.set(State::SignedIn);
                        let _ = account.events.send(UiEvent::SignedIn(saved_queue));
                        StorageState::Ready
                    } else {
                        StorageState::Failed(StorageError::Unreadable)
                    }
                }
                Ok(None) if account.remembered.get() => {
                    StorageState::Failed(StorageError::Integrity)
                }
                Ok(_) => StorageState::Ready,
                Err(error) => StorageState::Failed(storage_error(&error)),
            };
            account.storage.set(status);
            account.render("");
            if status == StorageState::Ready && account.state.get() == State::SignedIn {
                account.restore_shared_playback().await;
            }
        });
    }

    async fn restore_shared_playback(&self) {
        use cli_module::{ParsedDisconnect, SharedPlaybackConfig};

        let Ok(configuration) = self.database.get_configuration().await else {
            return;
        };
        let Some(device_name) = configuration.device_name else {
            return;
        };
        let config = if configuration.enable_connect {
            SharedPlaybackConfig::Connect(device_name)
        } else if configuration.enable_disconnect {
            let Ok(Some((server_url, password))) = self.database.protected_disconnect().await
            else {
                let _ = self.events.send(UiEvent::Toast(
                    "Disconnect could not load its protected settings. Check Shared playback preferences.".into(),
                ));
                return;
            };
            SharedPlaybackConfig::Disconnect(ParsedDisconnect {
                server_url,
                password,
                device_name,
            })
        } else {
            return;
        };
        if self.state.get() == State::SignedIn {
            let _ = self.events.send(UiEvent::SharedPlaybackConfig(config));
        }
    }

    fn sign_in(self: &Rc<Self>) {
        if self.storage.get() != StorageState::Ready {
            self.present();
            return;
        }
        let mut state = self.state.get();
        if !state.begin_login() {
            self.present();
            return;
        }
        self.state.set(state);
        self.render("");
        let account = self.clone();
        glib::MainContext::default().spawn_local(async move {
            if let Ok(Ok(app_id)) = tokio::time::timeout(Duration::from_secs(20), account.client.app_id()).await {
                let uri = format!(
                    "https://www.qobuz.com/signin/oauth?ext_app_id={app_id}&redirect_url=http://localhost"
                );
                account.open_browser(&uri, app_id);
            } else {
                account.state.set(State::SignedOut);
                account.render("The Qobuz sign-in service is unavailable. Check your connection and try again.");
                account.present();
            }
        });
    }

    fn open_browser(self: &Rc<Self>, uri: &str, app_id: String) {
        let Some(parent) = self.parent.upgrade() else {
            return;
        };
        let Some(app) = parent.application() else {
            return;
        };
        self.state.set(State::Browser);
        self.render("");
        let window = gtk4::Window::builder()
            .application(&app)
            .transient_for(&parent)
            .modal(true)
            .title("Sign in to Qobuz")
            .default_width(480)
            .default_height(720)
            .build();
        let session = NetworkSession::new_ephemeral();
        let webview = WebView::builder().network_session(&session).build();

        webview.connect_decide_policy({
            let account = Rc::downgrade(self);
            let window = window.downgrade();
            move |_, decision, kind| {
                if kind == PolicyDecisionType::Response
                    && decision
                        .downcast_ref::<ResponsePolicyDecision>()
                        .is_some_and(|response| {
                            response.is_main_frame_main_resource()
                                && response
                                    .response()
                                    .is_some_and(|reply| reply.status_code() >= 400)
                        })
                {
                    decision.ignore();
                    if let (Some(account), Some(window)) = (account.upgrade(), window.upgrade()) {
                        account.finish_browser(
                            &window,
                            None,
                            "Qobuz returned an error while opening sign-in. Try again.",
                        );
                    }
                    return true;
                }
                if kind != PolicyDecisionType::NavigationAction {
                    return false;
                }
                let Some(uri) = decision
                    .downcast_ref::<NavigationPolicyDecision>()
                    .and_then(NavigationPolicyDecision::navigation_action)
                    .and_then(|action| action.request())
                    .and_then(|request| request.uri())
                else {
                    return false;
                };
                let callback = match oauth_callback(&uri) {
                    Some(callback) => callback,
                    None if permits_sign_in_navigation(&uri) => return false,
                    None => {
                        decision.ignore();
                        if let (Some(account), Some(window)) = (account.upgrade(), window.upgrade()) {
                            account.finish_browser(&window, None, "The Qobuz sign-in page requested an insecure navigation. Try again.");
                        }
                        return true;
                    }
                };
                decision.ignore();
                if let (Some(account), Some(window)) = (account.upgrade(), window.upgrade()) {
                    account.finish_browser(
                        &window,
                        callback.ok().map(|code| (code, app_id.clone())),
                        "Qobuz did not complete sign-in. Try again.",
                    );
                }
                true
            }
        });
        webview.connect_load_failed({
            let account = Rc::downgrade(self);
            let window = window.downgrade();
            move |_, _, _, error| {
                if !error.matches(webkit6::NetworkError::Cancelled)
                    && let (Some(account), Some(window)) = (account.upgrade(), window.upgrade()) {
                    account.finish_browser(&window, None, "The Qobuz sign-in page could not load. Check your connection and try again.");
                }
                true
            }
        });
        window.connect_close_request({
            let account = Rc::downgrade(self);
            move |window| {
                if let Some(account) = account.upgrade()
                    && account.browser.upgrade().as_ref() == Some(window)
                {
                    account.browser.set(None);
                    let mut state = account.state.get();
                    if state.finish_browser(false) {
                        account.state.set(state);
                        account.render("Sign-in cancelled. You can try again.");
                        account.present();
                    }
                }
                glib::Propagation::Proceed
            }
        });

        self.browser.set(Some(&window));
        window.set_child(Some(&webview));
        window.present();
        webview.load_uri(uri);
    }

    fn exchange(self: &Rc<Self>, code: String, app_id: String) {
        glib::MainContext::default().spawn_local({
            let account = self.clone();
            async move {
                let exchanged = tokio::time::timeout(Duration::from_secs(30), exchange_oauth_code(&code, &app_id)).await;
                let (valid, message) = match exchanged {
                    Ok(Ok(oauth)) => {
                        let credentials: Credentials = oauth.into();
                        let remember = account.remember.is_active();
                        let save = if remember {
                            account.database.set_credentials(Some(credentials.clone())).await
                        } else {
                            Ok(())
                        };
                        if let Err(error) = save {
                            account.storage.set(StorageState::Failed(storage_error(&error)));
                            (false, "Sign-in was not saved. Check protected storage and try again.")
                        } else if account.client.set_credentials(credentials).await.is_err() {
                            account.storage.set(StorageState::Failed(StorageError::Unreadable));
                            (false, "The session could not be opened. Restart Qobine Plasma and try again.")
                        } else {
                            account.remembered.set(remember);
                            (true, "")
                        }
                    }
                    _ => (false, "Sign-in could not be completed. Check your connection and try again."),
                };
                let mut state = account.state.get();
                state.finish_exchange(valid);
                account.state.set(state);
                account.render(message);
                if valid {
                    let _ = account.events.send(UiEvent::SignedIn(None));
                    account.restore_shared_playback().await;
                } else {
                    account.present();
                }
            }
        });
    }

    fn finish_browser(
        self: &Rc<Self>,
        window: &gtk4::Window,
        code: Option<(String, String)>,
        message: &str,
    ) {
        if self.browser.upgrade().as_ref() != Some(window) {
            return;
        }
        let mut state = self.state.get();
        if !state.finish_browser(code.is_some()) {
            return;
        }
        self.state.set(state);
        self.browser.set(None);
        window.close();
        self.render(if state == State::Exchange {
            ""
        } else {
            message
        });
        self.present();
        if let Some((code, app_id)) = code {
            self.exchange(code, app_id);
        }
    }

    fn sign_out(self: &Rc<Self>) {
        if self.state.get() != State::SignedIn {
            return;
        }
        self.state.set(State::SigningOut);
        self.render("");
        let account = self.clone();
        glib::MainContext::default().spawn_local(async move {
            account.finish_sign_out().await;
        });
    }

    async fn finish_sign_out(&self) {
        let removed = if self.remembered.get() {
            self.database.set_credentials(None).await
        } else {
            Ok(())
        };
        if let Err(error) = removed {
            self.storage
                .set(StorageState::Failed(storage_error(&error)));
            self.state.set(State::SignedIn);
            self.render(
                "Sign-out failed. The saved session was not cleared. Try signing out again.",
            );
        } else {
            let _ = self.events.send(UiEvent::SignedOut);
        }
    }
}

fn storage_error(error: &PlayerError) -> StorageError {
    match error {
        PlayerError::ProtectedStorage { source } => *source,
        _ => StorageError::Unreadable,
    }
}

fn permits_sign_in_navigation(uri: &str) -> bool {
    // WebKit may initialize its empty view before loading the HTTPS page.
    uri == "about:blank"
        || url::Url::parse(uri).is_ok_and(|url| {
            url.scheme() == "https"
                && url.has_host()
                && url.username().is_empty()
                && url.password().is_none()
        })
}

// Recognize the configured loopback endpoint before WebKit can request it.
fn oauth_callback(uri: &str) -> Option<Result<String, ()>> {
    let url = url::Url::parse(uri).ok()?;
    if url.scheme() != "http"
        || url.host_str() != Some("localhost")
        || url.port().is_some()
        || url.path() != "/"
        || !url.username().is_empty()
        || url.password().is_some()
    {
        return None;
    }
    if url.fragment().is_some() {
        return Some(Err(()));
    }
    let mut codes = url
        .query_pairs()
        .filter(|(key, _)| key == "code_autorisation");
    let code = codes.next().filter(|(_, code)| !code.is_empty());
    Some(match (code, codes.next()) {
        (Some((_, code)), None) => Ok(code.into_owned()),
        _ => Err(()),
    })
}

#[cfg(test)]
#[allow(clippy::panic_in_result_fn)]
pub(super) fn check_account_widgets() -> Result<(), Box<dyn std::error::Error>> {
    let app = adw::Application::builder()
        .application_id("io.github.unbeugsamer.QobinePlasma.AccountTest")
        .flags(gio::ApplicationFlags::NON_UNIQUE)
        .build();
    app.register(None::<&gio::Cancellable>)?;
    let parent = adw::ApplicationWindow::builder().application(&app).build();
    parent.present();
    let temporary = tempfile::tempdir()?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let database =
        Arc::new(runtime.block_on(crate::credential_store::fixture_database(temporary.path()))?);
    let client = Arc::new(StreamClient::new(
        None,
        player_module::AudioQuality::Mp3,
        false,
        database.clone(),
    ));
    let (events, mut receiver) = mpsc::unbounded_channel();
    let account = Account::install(&app, &parent, client, database, &events);
    assert!(!account.login.is_visible());
    for error in [
        StorageError::Locked,
        StorageError::Unavailable,
        StorageError::Cancelled,
    ] {
        account.storage.set(StorageState::Failed(error));
        account.render("");
        assert!(account.retry_storage.is_visible());
        assert!(!account.login.is_visible());
        assert!(!account.remember.is_sensitive());
    }
    account.storage.set(StorageState::Ready);
    account.render("");
    assert!(account.login.is_visible() && !account.logout.is_visible());
    account.open_browser("about:blank", "fixture".into());
    let first = account.browser.upgrade().ok_or("missing login window")?;
    account.sign_in();
    assert_eq!(account.browser.upgrade().as_ref(), Some(&first));
    assert!(!account.login.is_visible() && !account.logout.is_visible());
    first.close();
    assert!(account.browser.upgrade().is_none() && account.login.is_visible());
    account.open_browser("about:blank", "fixture".into());
    let second = account.browser.upgrade().ok_or("missing retry window")?;
    assert_ne!(first, second);
    account.finish_browser(&first, None, "stale");
    assert_eq!(account.browser.upgrade().as_ref(), Some(&second));
    account.finish_browser(&second, None, "fixture error");
    assert_eq!(account.message.label(), "fixture error");
    assert!(account.login.is_visible());
    account.state.set(State::SignedIn);
    account.render("");
    assert!(!account.login.is_visible() && account.logout.is_visible());
    // This fixture has an unavailable wallet. A failed deletion must leave the
    // current session visible and must not send the player a logout command.
    account.remembered.set(true);
    account.state.set(State::SigningOut);
    runtime.block_on(account.finish_sign_out());
    assert!(account.state.get() == State::SignedIn);
    assert!(receiver.try_recv().is_err());

    // A sign-in kept only in memory can sign out without touching the wallet.
    account.remembered.set(false);
    account.state.set(State::SigningOut);
    runtime.block_on(account.finish_sign_out());
    let event = receiver.try_recv().ok();
    assert!(matches!(event, Some(UiEvent::SignedOut)));
    account.dialog.close();
    parent.close();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cancel_and_exchange_failure_allow_retry() {
        let mut state = State::SignedOut;
        assert!(state.begin_login());
        assert!(!state.begin_login());
        state = State::Browser;
        assert!(state.finish_browser(false));
        assert!(!state.finish_browser(true));
        assert!(state.begin_login());
        state = State::Browser;
        assert!(state.finish_browser(true));
        assert!(!state.finish_browser(true));
        assert!(!state.begin_login());
        state.finish_exchange(false);
        assert!(state.begin_login());
        state = State::Browser;
        assert!(state.finish_browser(true));
        state.finish_exchange(true);
        assert!(!state.begin_login());
    }

    #[test]
    fn sign_in_navigation_requires_https_except_the_intercepted_callback() {
        assert!(permits_sign_in_navigation(
            "https://www.qobuz.com/signin/oauth"
        ));
        assert!(!permits_sign_in_navigation(
            "http://www.qobuz.com/signin/oauth"
        ));
        assert!(!permits_sign_in_navigation(
            "https://name:password@www.qobuz.com/"
        ));
        assert!(!permits_sign_in_navigation("file:///tmp/placeholder"));
        assert_eq!(
            oauth_callback("http://localhost/?code_autorisation=fixture#fragment"),
            Some(Err(()))
        );
    }

    #[test]
    fn callback_requires_exact_origin_and_single_nonempty_code() {
        assert_eq!(
            oauth_callback("http://localhost/?code_autorisation=fixture%2Bcode"),
            Some(Ok("fixture+code".into()))
        );
        assert_eq!(
            oauth_callback("http://localhost/?error=access_denied"),
            Some(Err(()))
        );
        assert_eq!(
            oauth_callback("http://localhost/?code_autorisation=a&code_autorisation=b"),
            Some(Err(()))
        );
        assert_eq!(
            oauth_callback("http://localhost/?code_autorisation="),
            Some(Err(()))
        );
        for uri in [
            "https://localhost/?code_autorisation=a",
            "http://localhost.example/?code_autorisation=a",
            "http://localhost:4567/?code_autorisation=a",
            "http://user@localhost/?code_autorisation=a",
        ] {
            assert_eq!(oauth_callback(uri), None);
        }
    }
}
