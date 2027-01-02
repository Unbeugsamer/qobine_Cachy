use controls_module::{Status, StatusReceiver};
use glib::variant::ObjectPath;
use gtk4::{
    ApplicationInhibitFlags,
    gio::{DBusCallFlags, DBusConnection},
};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const TIMEOUT_MS: i32 = 5_000;

pub async fn watch(connection: DBusConnection, mut status: StatusReceiver) {
    let mut handle = None;

    loop {
        let current = *status.borrow_and_update();
        if current == Status::Paused {
            if let Some(handle) = handle.take() {
                close(&connection, handle).await;
            }
        } else if handle.is_none() {
            handle = inhibit(&connection).await;
        }

        if status.changed().await.is_err() {
            break;
        }
    }

    if let Some(handle) = handle {
        close(&connection, handle).await;
    }
}

async fn inhibit(connection: &DBusConnection) -> Option<ObjectPath> {
    let sender = connection.unique_name()?;
    let token = format!("qobine_{}", glib::uuid_string_random().replace('-', "_"));
    let sender = sender.trim_start_matches(':').replace('.', "_");
    let expected_handle = ObjectPath::try_from(format!(
        "/org/freedesktop/portal/desktop/request/{sender}/{token}"
    ))
    .ok()?;

    let options = glib::VariantDict::new(None);
    options.insert("reason", "Audio playback");
    options.insert("handle_token", token);
    let flags = ApplicationInhibitFlags::SUSPEND | ApplicationInhibitFlags::IDLE;
    let args = glib::Variant::tuple_from_iter([
        glib::Variant::from(""),
        glib::Variant::from(flags.bits()),
        options.end(),
    ]);
    let response = connection
        .call_future(
            Some(PORTAL),
            "/org/freedesktop/portal/desktop",
            "org.freedesktop.portal.Inhibit",
            "Inhibit",
            Some(&args),
            Some(glib::VariantTy::new("(o)").ok()?),
            DBusCallFlags::NONE,
            TIMEOUT_MS,
        )
        .await;
    if let Some((handle,)) = response
        .ok()
        .and_then(|response| response.get::<(ObjectPath,)>())
    {
        Some(handle)
    } else {
        // A timed-out call may still have created the portal request.
        close(connection, expected_handle).await;
        None
    }
}

async fn close(connection: &DBusConnection, handle: ObjectPath) {
    let _ = connection
        .call_future(
            Some(PORTAL),
            handle.as_str(),
            "org.freedesktop.portal.Request",
            "Close",
            None,
            Some(glib::VariantTy::UNIT),
            DBusCallFlags::NO_AUTO_START,
            TIMEOUT_MS,
        )
        .await;
}
