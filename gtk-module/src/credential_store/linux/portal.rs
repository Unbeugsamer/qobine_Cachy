use std::{cell::RefCell, io::Read, os::unix::net::UnixStream, rc::Rc};

use glib::variant::{Handle, ObjectPath};
use gtk4::{gio, prelude::*};
use tokio::sync::oneshot;

use super::{Bytes, Result, StorageError, bounded, dbus_error};

const PORTAL: &str = "org.freedesktop.portal.Desktop";
const PATH: &str = "/org/freedesktop/portal/desktop";
const REQUEST: &str = "org.freedesktop.portal.Request";

pub(super) async fn retrieve() -> Result<Bytes> {
    let connection = bounded(
        async {
            gio::bus_get_future(gio::BusType::Session)
                .await
                .map_err(|_| StorageError::Unavailable)
        },
        StorageError::Unavailable,
    )
    .await?;
    let token = format!("qobine_{}", glib::uuid_string_random().replace('-', "_"));
    let sender = connection.unique_name().ok_or(StorageError::Unavailable)?;
    let sender = sender.trim_start_matches(':').replace('.', "_");
    let path = Rc::new(RefCell::new(format!("{PATH}/request/{sender}/{token}")));
    let (send, receive) = oneshot::channel();
    let send = RefCell::new(Some(send));
    let _subscription = connection.subscribe_to_signal(
        Some(PORTAL),
        Some(REQUEST),
        Some("Response"),
        None,
        None,
        gio::DBusSignalFlags::NONE,
        {
            let path = path.clone();
            move |signal| {
                if signal.object_path == *path.borrow()
                    && let Some(send) = send.borrow_mut().take()
                {
                    let _ = send.send(signal.parameters.clone());
                }
            }
        },
    );

    let (reader, writer) = UnixStream::pair().map_err(|_| StorageError::Unreadable)?;
    reader
        .set_nonblocking(true)
        .map_err(|_| StorageError::Unreadable)?;
    let fds = gio::UnixFDList::new();
    let index = fds.append(writer).map_err(|_| StorageError::Unreadable)?;
    let options = glib::VariantDict::new(None);
    options.insert("handle_token", token);
    let parameters = glib::Variant::tuple_from_iter([Handle(index).to_variant(), options.end()]);
    let response = connection
        .call_with_unix_fd_list_future(
            Some(PORTAL),
            PATH,
            "org.freedesktop.portal.Secret",
            "RetrieveSecret",
            Some(&parameters),
            None,
            gio::DBusCallFlags::NONE,
            5_000,
            Some(&fds),
        )
        .await;
    drop(fds);
    let result = async {
        let (reply, _) = response.map_err(|error| dbus_error(&error, StorageError::Unreadable))?;
        let (handle,) = reply
            .get::<(ObjectPath,)>()
            .ok_or(StorageError::Unreadable)?;
        path.replace(handle.to_string());
        let response = bounded(
            async { receive.await.map_err(|_| StorageError::Unreadable) },
            StorageError::Unreadable,
        )
        .await?;
        let code = response
            .try_child_get::<u32>(0)
            .ok()
            .flatten()
            .ok_or(StorageError::Unreadable)?;
        let options = response
            .try_child_value(1)
            .ok_or(StorageError::Unreadable)?;
        if !options.is_type(glib::VariantTy::VARDICT) {
            return Err(StorageError::Unreadable);
        }
        match code {
            0 if !glib::VariantDict::new(Some(&options)).contains("token") => {}
            1 => return Err(StorageError::Cancelled),
            _ => return Err(StorageError::Unreadable),
        }
        let mut key = Bytes::new(Vec::with_capacity(4097));
        // The portal has completed writing before sending a successful reply.
        let read = reader.take(4097).read_to_end(&mut key);
        if let Err(error) = read
            && error.kind() != std::io::ErrorKind::WouldBlock
        {
            return Err(StorageError::Unreadable);
        }
        if !(16..=4096).contains(&key.len()) {
            return Err(StorageError::Unreadable);
        }
        Ok(key)
    }
    .await;
    if result.is_err() {
        let request = path.borrow().clone();
        let _ = connection
            .call_future(
                Some(PORTAL),
                &request,
                REQUEST,
                "Close",
                None,
                None,
                gio::DBusCallFlags::NO_AUTO_START,
                1_000,
            )
            .await;
    }
    result
}
