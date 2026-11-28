import os
import subprocess
import sys
import tempfile
import threading
import unittest
from pathlib import Path
from unittest import mock

from gi.repository import Gio, GLib

import wallet_probe as probe


class Stub:
    def __init__(self, key=None, failure=None):
        self.synthetic_key = key
        self.failure = failure
        self.calls = []

    def key(self, initialize):
        self.calls.append(initialize)
        if self.failure is not None:
            raise probe.ProbeError(self.failure)
        return None if self.synthetic_key is None else bytearray(self.synthetic_key)


class ProbeTest(unittest.TestCase):
    def assert_status(self, status, function, *args):
        with self.assertRaises(probe.ProbeError) as error:
            function(*args)
        self.assertIs(error.exception.status, status)

    def test_initialize_then_check_after_new_backend_instance(self):
        marker = b"synthetic-fixture" * 2
        initial = Stub(marker)
        saved = []
        self.assertIs(probe.verify(initial, "initialize", None, saved.append), probe.Status.READY)
        self.assertEqual(initial.calls, [True])
        self.assertEqual(saved, [probe.fingerprint(marker)])
        self.assertNotIn(marker, saved[0].encode())
        reopened = Stub(marker)
        self.assertIs(probe.verify(reopened, "check", saved[0], saved.append), probe.Status.READY)
        self.assertEqual(reopened.calls, [False])
        self.assertEqual(len(saved), 1)

    def test_no_automatic_create_on_check_or_replacement_after_loss(self):
        backend = Stub()
        persisted = mock.Mock()
        self.assert_status(probe.Status.UNINITIALIZED, probe.verify, backend, "check", None, persisted)
        self.assertEqual(backend.calls, [])
        self.assert_status(probe.Status.KEY_LOST, probe.verify, backend, "initialize", "x", persisted)
        self.assertEqual(backend.calls, [False])
        self.assert_status(probe.Status.KEY_LOST, probe.verify, Stub(b"changed"), "check", "x", persisted)
        persisted.assert_not_called()

    def test_backend_errors_are_distinct(self):
        for status in (probe.Status.LOCKED, probe.Status.MISSING, probe.Status.CANCELLED,
                       probe.Status.READ, probe.Status.WRITE, probe.Status.KEY_LOST):
            with self.subTest(status=status):
                persisted = mock.Mock()
                self.assert_status(status, probe.verify, Stub(failure=status), "initialize", None, persisted)
                persisted.assert_not_called()

    def test_portal_response_is_never_guessed_as_a_locked_wallet(self):
        probe.portal_response(0, {})
        self.assert_status(probe.Status.CANCELLED, probe.portal_response, 1, {})
        self.assert_status(probe.Status.READ, probe.portal_response, 2, {})
        self.assert_status(probe.Status.CONTINUATION, probe.portal_response, 0, {"token": "fixture"})

    def test_local_verifier_permissions_and_symlink_rejection(self):
        with tempfile.TemporaryDirectory() as directory:
            backend = Stub(b"fixture")
            backend.name = "fixture"
            with mock.patch.object(probe.GLib, "get_user_data_dir", return_value=directory):
                probe.probe(backend, "initialize")
                output = Path(directory, probe.APP_ID, "fixture-verifier-v1")
                self.assertEqual(output.stat().st_mode & 0o777, 0o600)
                self.assertIs(probe.probe(backend, "check"), probe.Status.READY)
                output.unlink()
                output.symlink_to(Path(directory, "unrelated"))
                with self.assertRaises(OSError):
                    probe.probe(backend, "check")


# Run explicitly in a fresh dbus-run-session. This fixture never registers a
# portal name in the caller's desktop session.
FIXTURE_KEY = b"synthetic-portal-fixture-32-bytes"
PORTAL_XML = """
<node><interface name="org.freedesktop.portal.Secret">
<method name="RetrieveSecret">
<arg type="h" direction="in"/><arg type="a{sv}" direction="in"/>
<arg type="o" direction="out"/>
</method></interface></node>
"""


def fixture_portal():
    connection = Gio.bus_get_sync(Gio.BusType.SESSION)
    connection.call_sync(
        "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus",
        "RequestName", GLib.Variant("(su)", (probe.PORTAL, 4)),
        GLib.VariantType.new("(u)"), Gio.DBusCallFlags.NONE, 1000,
    )
    interface = Gio.DBusNodeInfo.new_for_xml(PORTAL_XML).interfaces[0]

    def retrieve(bus, sender, _path, _interface, _method, parameters, invocation):
        descriptor, options = parameters.unpack()
        owner = sender.lstrip(":").replace(".", "_")
        path = f"{probe.DESKTOP_PATH}/request/{owner}/{options['handle_token']}"
        fd = invocation.get_message().get_unix_fd_list().get(descriptor)
        try:
            os.write(fd, FIXTURE_KEY)
        finally:
            os.close(fd)
        invocation.return_value(GLib.Variant("(o)", (path,)))
        bus.emit_signal(sender, path, probe.REQUEST, "Response", GLib.Variant("(ua{sv})", (0, {})))

    connection.register_object(probe.DESKTOP_PATH, interface, retrieve)
    print("ready", flush=True)
    GLib.MainLoop().run()


@unittest.skipUnless(os.environ.get("QOBINE_PROBE_PRIVATE_BUS") == "1", "requires a private test bus")
class PortalWireTest(unittest.TestCase):
    def test_gio_fd_and_immediate_response(self):
        child_env = {**os.environ, "QOBINE_PROBE_PRIVATE_BUS": "0"}
        with subprocess.Popen(
            [sys.executable, __file__, "--fixture-portal"],
            env=child_env, stdout=subprocess.PIPE, text=True,
        ) as child:
            timer = threading.Timer(5, child.terminate)
            timer.start()
            try:
                self.assertEqual(child.stdout.readline().strip(), "ready")
                connection = Gio.bus_get_sync(Gio.BusType.SESSION)
                self.assertEqual(probe.retrieve_portal(connection, timeout_ms=2000), FIXTURE_KEY)
                recorded = []
                self.assertIs(probe.verify(probe.Portal(), "initialize", None, recorded.append), probe.Status.READY)
                self.assertEqual(recorded, [probe.fingerprint(FIXTURE_KEY)])
            finally:
                timer.cancel()
                child.terminate()
                child.wait(timeout=5)


if __name__ == "__main__":
    if sys.argv[1:] == ["--fixture-portal"]:
        fixture_portal()
    else:
        unittest.main()
