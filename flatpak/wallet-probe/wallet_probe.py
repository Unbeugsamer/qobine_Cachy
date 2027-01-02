#!/usr/bin/env python3
"""Probe the system wallet with an isolated, synthetic key."""

import argparse
import fcntl
import hashlib
import hmac
import os
from enum import Enum
from pathlib import Path
import re
import secrets
import stat
import tempfile
import threading

from gi.repository import Gio, GLib

APP_ID = "io.github.unbeugsamer.QobinePlasma.WalletProbe"
PORTAL = "org.freedesktop.portal.Desktop"
DESKTOP_PATH = "/org/freedesktop/portal/desktop"
REQUEST = "org.freedesktop.portal.Request"
SECRET_PORTAL = "org.freedesktop.portal.Secret"
MISSING_DBUS = {
    "org.freedesktop.DBus.Error.ServiceUnknown",
    "org.freedesktop.DBus.Error.NameHasNoOwner",
    "org.freedesktop.DBus.Error.UnknownMethod",
    "org.freedesktop.DBus.Error.UnknownInterface",
    "org.freedesktop.DBus.Error.UnknownObject",
}
TIMEOUT_MS = 5000
MAX_KEY_BYTES = 4096


class Status(Enum):
    READY = (0, "bereit")
    LOCKED = (10, "Schlüsselspeicher gesperrt. Entsperren und erneut versuchen.")
    MISSING = (11, "Kein kompatibler Schlüsselspeicher für diesen Test verfügbar.")
    CANCELLED = (12, "Entsperrung oder Portal-Anfrage abgebrochen.")
    READ = (13, "Lesen fehlgeschlagen oder Dienst hat die Ursache nicht mitgeteilt.")
    WRITE = (14, "Schreiben oder Bestätigen fehlgeschlagen.")
    KEY_LOST = (15, "Der zuvor geprüfte Testschlüssel fehlt oder hat sich geändert.")
    UNINITIALIZED = (16, "Noch kein lokaler Prüfnachweis. Zuerst initialize ausführen.")
    IDENTITY = (17, "Der Portaltest benötigt die separate WalletProbe-Flatpak-ID.")
    PORTAL_UNLOCK = (19, "Das Portal bietet keinen separaten Entsperraufruf. Im System entsperren und erneut prüfen.")
    CONTINUATION = (18, "Das Portal verlangt einen Fortsetzungstoken. Dieser Prototyp speichert ihn nicht.")


class ProbeError(Exception):
    def __init__(self, status):
        self.status = status
        super().__init__(status.name)


def dbus_failure(error, fallback):
    remote = Gio.DBusError.get_remote_error(error)
    if remote in MISSING_DBUS:
        return ProbeError(Status.MISSING)
    if remote == "org.freedesktop.Secret.Error.IsLocked":
        return ProbeError(Status.LOCKED)
    return ProbeError(fallback)


def portal_response(code, results):
    if code == 1:
        raise ProbeError(Status.CANCELLED)
    if code != 0:
        raise ProbeError(Status.READ)
    if results.get("token"):
        raise ProbeError(Status.CONTINUATION)


def retrieve_portal(connection, timeout_ms=20_000):
    """Receive the portal key in memory via the Unix FD, never via a file."""
    token = "qobine_" + secrets.token_hex(16)
    sender = connection.get_unique_name().lstrip(":").replace(".", "_")
    request_path = f"{DESKTOP_PATH}/request/{sender}/{token}"
    reply = None
    loop = GLib.MainLoop()

    def receive(_bus, _sender, path, _interface, _member, parameters, _data):
        nonlocal reply
        if path == request_path and parameters.is_of_type(GLib.VariantType.new("(ua{sv})")):
            reply = parameters.unpack()
            loop.quit()

    subscription = connection.signal_subscribe(
        PORTAL, REQUEST, "Response", None, None, Gio.DBusSignalFlags.NONE, receive, None
    )
    source = None
    read_fd, write_fd = os.pipe()
    try:
        os.set_blocking(read_fd, False)
        descriptors = Gio.UnixFDList.new()
        index = descriptors.append(write_fd)
        try:
            result, _ = connection.call_with_unix_fd_list_sync(
                PORTAL, DESKTOP_PATH, SECRET_PORTAL, "RetrieveSecret",
                GLib.Variant("(ha{sv})", (index, {"handle_token": GLib.Variant("s", token)})),
                GLib.VariantType.new("(o)"), Gio.DBusCallFlags.NONE, TIMEOUT_MS, descriptors, None,
            )
        except GLib.Error as error:
            raise dbus_failure(error, Status.READ) from None
        request_path, = result.unpack()

        def timeout():
            try:
                connection.call_sync(
                    PORTAL, request_path, REQUEST, "Close", None, None,
                    Gio.DBusCallFlags.NO_AUTO_START, 1000, None,
                )
            except GLib.Error:
                pass
            loop.quit()
            return GLib.SOURCE_REMOVE

        source = GLib.timeout_source_new(timeout_ms)
        source.set_callback(lambda _: timeout())
        source.attach(None)
        if reply is None:
            loop.run()
        if reply is None:
            raise ProbeError(Status.READ)
        portal_response(*reply)
        key = bytearray()
        while len(key) <= MAX_KEY_BYTES:
            try:
                chunk = os.read(read_fd, MAX_KEY_BYTES + 1 - len(key))
            except BlockingIOError:
                break
            if not chunk:
                break
            key.extend(chunk)
        if len(key) < 16 or len(key) > MAX_KEY_BYTES:
            raise ProbeError(Status.READ)
        return key
    finally:
        if source is not None:
            source.destroy()
        connection.signal_unsubscribe(subscription)
        os.close(read_fd)
        os.close(write_fd)


class Portal:
    name = "portal"

    def __init__(self):
        try:
            self.connection = Gio.bus_get_sync(Gio.BusType.SESSION, None)
        except GLib.Error as error:
            raise dbus_failure(error, Status.MISSING) from None

    def key(self, _initialize):
        return retrieve_portal(self.connection)


def native_operation(operation, failure):
    cancellable = Gio.Cancellable()
    timer = threading.Timer(30, cancellable.cancel)
    timer.start()
    try:
        return operation(cancellable)
    except GLib.Error as error:
        if not cancellable.is_cancelled() and error.matches(
            Gio.io_error_quark(), Gio.IOErrorEnum.CANCELLED
        ):
            raise ProbeError(Status.CANCELLED) from None
        raise dbus_failure(error, failure) from None
    finally:
        timer.cancel()


class Native:
    name = "secret-service"

    def __init__(self):
        import gi
        try:
            gi.require_version("Secret", "1")
            from gi.repository import Secret
        except (ImportError, ValueError):
            raise ProbeError(Status.MISSING) from None
        self.secret = Secret
        self.service = native_operation(
            lambda cancel: Secret.Service.get_sync(Secret.ServiceFlags.NONE, cancel), Status.READ
        )
        self.collection = native_operation(
            lambda cancel: Secret.Collection.for_alias_sync(
                self.service, "default", Secret.CollectionFlags.NONE, cancel
            ), Status.READ,
        )
        if self.collection is None:
            raise ProbeError(Status.MISSING)
        self.schema = Secret.Schema.new(
            APP_ID, Secret.SchemaFlags.NONE, {"purpose": Secret.SchemaAttributeType.STRING}
        )
        self.attributes = {"purpose": "synthetic-persistence-v1"}

    def unlock(self):
        if self.collection.get_locked():
            count, _ = native_operation(
                lambda cancel: self.service.unlock_sync([self.collection], cancel), Status.READ
            )
            if count != 1:
                raise ProbeError(Status.CANCELLED)

    def key(self, initialize):
        if self.collection.get_locked():
            raise ProbeError(Status.LOCKED)
        items = self._items()
        if not items and initialize:
            marker = secrets.token_hex(32)
            native_operation(
                lambda cancel: self.secret.Item.create_sync(
                    self.collection, self.schema, self.attributes,
                    "Qobine Plasma WalletProbe (synthetic)", self.secret.Value.new(marker, -1, "text/plain"),
                    self.secret.ItemCreateFlags.NONE, cancel,
                ), Status.WRITE,
            )
            items = self._items()
        if not items:
            return None
        if len(items) != 1 or items[0].get_locked():
            raise ProbeError(Status.LOCKED if len(items) == 1 else Status.READ)
        item = items[0]
        value = item.get_secret()
        text = value.get_text() if value is not None else None
        if text is None or not re.fullmatch(r"[0-9a-f]{64}", text):
            raise ProbeError(Status.READ)
        return bytearray.fromhex(text)

    def _items(self):
        flags = self.secret.SearchFlags.ALL | self.secret.SearchFlags.LOAD_SECRETS
        return native_operation(
            lambda cancel: self.collection.search_sync(self.schema, self.attributes, flags, cancel),
            Status.READ,
        )


def fingerprint(key):
    # The input is a high-entropy synthetic key, never a password or account token.
    digest = hashlib.sha256(b"qobine-wallet-probe-v1\0")
    digest.update(key)
    return digest.hexdigest()


def verify(backend, command, expected, persist):
    if command == "check" and expected is None:
        raise ProbeError(Status.UNINITIALIZED)
    key = backend.key(command == "initialize" and expected is None)
    if key is None:
        raise ProbeError(Status.KEY_LOST if expected is not None else Status.WRITE)
    try:
        actual = fingerprint(key)
    finally:
        key[:] = bytes(len(key))
    if expected is None:
        persist(actual)
    elif not hmac.compare_digest(expected, actual):
        raise ProbeError(Status.KEY_LOST)
    return Status.READY


def checked_file(path, flags, mode):
    descriptor = os.open(path, flags | os.O_NOFOLLOW | os.O_NONBLOCK, 0o600)
    try:
        metadata = os.fstat(descriptor)
        if not stat.S_ISREG(metadata.st_mode) or metadata.st_uid != os.getuid() or stat.S_IMODE(metadata.st_mode) != 0o600:
            raise ProbeError(Status.READ)
        return os.fdopen(descriptor, mode, encoding="ascii")
    except BaseException:
        os.close(descriptor)
        raise


def probe(backend, command):
    data_root = Path(GLib.get_user_data_dir()) / APP_ID
    data_root.mkdir(mode=0o700, parents=True, exist_ok=True)
    directory = data_root.lstat()
    if directory.st_uid != os.getuid() or stat.S_IMODE(directory.st_mode) != 0o700 or not stat.S_ISDIR(directory.st_mode):
        raise ProbeError(Status.READ)
    verifier = data_root / f"{backend.name}-verifier-v1"
    with checked_file(data_root / "probe.lock", os.O_CREAT | os.O_RDWR, "r+") as lock:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
        try:
            with checked_file(verifier, os.O_RDONLY, "r") as saved:
                expected = saved.read(65)
        except FileNotFoundError:
            expected = None
        if expected is not None and not re.fullmatch(r"[0-9a-f]{64}", expected):
            raise ProbeError(Status.READ)

        def persist(digest):
            try:
                with tempfile.NamedTemporaryFile(mode="w", encoding="ascii", dir=data_root, delete=False) as saved:
                    temporary = Path(saved.name)
                    try:
                        saved.write(digest)
                        saved.flush()
                        os.fsync(saved.fileno())
                        os.replace(temporary, verifier)
                        descriptor = os.open(data_root, os.O_RDONLY | os.O_DIRECTORY | os.O_NOFOLLOW)
                        try:
                            os.fsync(descriptor)
                        finally:
                            os.close(descriptor)
                    finally:
                        temporary.unlink(missing_ok=True)
            except OSError:
                raise ProbeError(Status.WRITE) from None

        return verify(backend, command, expected, persist)


def main():
    parser = argparse.ArgumentParser(description="Isolierter Test mit synthetischem Schlüssel")
    parser.add_argument("command", choices=("initialize", "check", "unlock"))
    options = parser.parse_args()
    os.umask(0o077)
    try:
        info = Path("/.flatpak-info")
        if info.exists():
            identity = GLib.KeyFile()
            identity.load_from_file(str(info), GLib.KeyFileFlags.NONE)
            if identity.get_string("Application", "name") != APP_ID:
                raise ProbeError(Status.IDENTITY)
            if options.command == "unlock":
                raise ProbeError(Status.PORTAL_UNLOCK)
            backend = Portal()
        else:
            backend = Native()
        if options.command == "unlock":
            backend.unlock()
            status = Status.READY
        else:
            status = probe(backend, options.command)
    except ProbeError as error:
        status = error.status
    except (GLib.Error, OSError, UnicodeError, ValueError, TypeError, AttributeError):
        status = Status.READ
    code, message = status.value
    # Only stable status labels and messages are emitted.
    print(f"{status.name}: {message}")
    return code


if __name__ == "__main__":
    raise SystemExit(main())
