#!/usr/bin/env python3
"""Use the AT-SPI registry on disposable X11 and Wayland desktops.

Requires Xvfb, Xauth, D-Bus, at-spi2-core, Openbox, Weston, Xlib, PIL and PyGObject.
The test changes IsEnabled only on a new private bus with in-memory settings.
"""
import argparse
from contextlib import ExitStack
import os
from pathlib import Path
import subprocess
import sys
import tempfile
import time

from verify_portal import ROOT, finish

ROOT_PATH = "/org/a11y/atspi/accessible/root"
ACCESSIBLE = "org.a11y.atspi.Accessible"
ACTION = "org.a11y.atspi.Action"
COMPONENT = "org.a11y.atspi.Component"
BUTTONS = {"Open image", "Open folder", "Settings"}


def wait_for(process, sample, description):
    deadline = time.monotonic() + 25
    while time.monotonic() < deadline:
        if process.poll() is not None:
            raise RuntimeError(f"{description} failed, child exited with {process.returncode}")
        if result := sample():
            return result
        time.sleep(.08)
    raise TimeoutError(description)


def exercise(backend, binary, home):
    from bench_x11 import Screen
    from gi.repository import Gio, GLib
    from verify_wayland import weston_window
    from verify_x11 import settings_window

    if os.environ.get("XDG_RUNTIME_DIR") != home or os.environ.get("GSETTINGS_BACKEND") != "memory":
        raise RuntimeError("A disposable desktop is required")
    env = os.environ.copy()
    with ExitStack() as stack:
        screen = Screen()
        stack.callback(screen.d.close)
        if screen.root.query_tree().children:
            raise RuntimeError("Use an empty Xvfb server")

        def start(*command):
            proc = subprocess.Popen(command, cwd=home, env=env)
            stack.callback(finish, proc)
            return proc

        # Create a session bus here, never use the caller's session address.
        daemon = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address=1"],
                                  cwd=home, env={**env, "XDG_DATA_DIRS": "/usr/local/share:/usr/share"},
                                  stdout=subprocess.PIPE, text=True)
        stack.callback(finish, daemon)
        env["DBUS_SESSION_BUS_ADDRESS"] = daemon.stdout.readline().strip()

        def connect(address):
            if not address.startswith("unix:") or ";" in address:
                raise ValueError("Expected a local test bus")
            flags = (Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT |
                     Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION)
            connection = Gio.DBusConnection.new_for_address_sync(address, flags, None, None)
            stack.callback(connection.close_sync, None)
            return connection

        def call(conn, name, path, interface, method, args=None):
            return conn.call_sync(name, path, interface, method, args, None,
                                  Gio.DBusCallFlags.NONE, 4000, None).unpack()

        session = connect(env["DBUS_SESSION_BUS_ADDRESS"])
        service = session, "org.a11y.Bus", "/org/a11y/bus"
        address, = call(*service, "org.a11y.Bus", "GetAddress")
        bus = connect(address)

        def enabled(value):
            call(*service, "org.freedesktop.DBus.Properties", "Set", GLib.Variant(
                "(ssv)", ("org.a11y.Status", "IsEnabled", GLib.Variant("b", value))))

        enabled(True)
        if backend == "wayland":
            weston = start("weston", "--no-config", "--socket=lv-at", "--backend=x11-backend.so",
                           "--shell=kiosk-shell.so", "--use-pixman", "--width=1100",
                           "--height=800", "--idle-time=0", f"--log={home}/weston.log")
            wait_for(weston, lambda: (Path(home) / "lv-at").is_socket(), "Weston socket")
            env.pop("DISPLAY")
            env["WAYLAND_DISPLAY"] = "lv-at"
        else:
            start("openbox", "--sm-disable")
        env["XDG_SESSION_TYPE"] = backend
        viewer = start(binary)

        def applications():
            apps, = call(bus, "org.a11y.atspi.Registry", ROOT_PATH, ACCESSIBLE, "GetChildren")
            return apps

        def registered():
            for name, path in applications():
                pid, = call(bus, "org.freedesktop.DBus", "/org/freedesktop/DBus",
                            "org.freedesktop.DBus", "GetConnectionUnixProcessID",
                            GLib.Variant("(s)", (name,)))
                if pid == viewer.pid and path == ROOT_PATH:
                    return name
            return None

        def controls(app, required):
            # GetItems contains address, root, parent, index, child count,
            # interfaces, name, role, description and the two state words.
            items, = call(bus, app, "/org/a11y/atspi/cache", "org.a11y.atspi.Cache", "GetItems")
            result = {entry[6]: entry for entry in items if entry[0][0] == app}
            if required <= result.keys():
                return result
            return None

        def welcome():
            app = wait_for(viewer, registered, "AT-SPI application registration")
            items = wait_for(viewer, lambda: controls(app, BUTTONS), "Welcome buttons")
            for name in BUTTONS:
                entry = items[name]
                target = bus, app, entry[0][1]
                role, = call(*target, ACCESSIBLE, "GetRole")
                state, = call(*target, ACCESSIBLE, "GetState")
                owner, = call(*target, ACCESSIBLE, "GetApplication")
                interfaces, = call(*target, ACCESSIBLE, "GetInterfaces")
                if not {ACTION, COMPONENT} <= set(interfaces) or role != entry[7] or role != 43:
                    raise ValueError(f"Invalid AT-SPI button {name}")
                if len(state) != 2 or owner != (app, ROOT_PATH):
                    raise ValueError(f"Invalid AT-SPI button state or application for {name}")
                bounds, = call(*target, COMPONENT, "GetExtents", GLib.Variant("(u)", (1,)))
                actions, = call(*target, ACTION, "GetActions")
                if min(bounds[2:]) <= 0 or not actions or actions[0][0] != "click":
                    raise ValueError(f"Unusable AT-SPI button {name}")
            return app, items

        def click(entry):
            done, = call(bus, *entry[0], ACTION, "DoAction", GLib.Variant("(i)", (0,)))
            if not done:
                raise RuntimeError("AT-SPI refused a click")

        first, _ = welcome()
        enabled(False)
        # The registry removes an entry just after its connection exits.
        # Querying that name's PID during teardown races the disconnection.
        wait_for(viewer, lambda: (first, ROOT_PATH) not in applications(), "AT-SPI deactivation")
        enabled(True)
        app, controls_en = welcome()
        if app == first:
            raise ValueError("The previous AT-SPI connection was still present")
        signals = set()

        def collect(_conn, _sender, _path, interface, member, args, _data):
            signals.add((interface, member, args.get_type_string()))

        subscription = bus.signal_subscribe(app, None, None, None, None, Gio.DBusSignalFlags.NONE,
                                            collect, None)
        stack.callback(bus.signal_unsubscribe, subscription)
        click(controls_en["Settings"])
        language = "Language · 简体中文"
        settings = wait_for(viewer, lambda: controls(app, {language, "Theme · System", "Shortcuts"}),
                            "Settings window after AT-SPI click")
        click(settings["Shortcuts"])
        keyboard = wait_for(viewer, lambda: controls(app, {"General", "Reset all"}),
                            "Shortcut editor after tab change")
        click(keyboard["General"])
        settings = wait_for(viewer, lambda: controls(app, {language}), "Restored general tab")
        click(settings[language])
        wait_for(viewer, lambda: controls(app, {"主题 · 跟随系统", "通用", "快捷键"}),
                 "Chinese labels in the Settings window")
        # The kiosk shell suspends frame callbacks to the covered window.
        # Return it to the foreground before checking its new language.
        if backend == "wayland":
            window = wait_for(weston, lambda: weston_window(screen), "Weston window")
        else:
            window = wait_for(viewer, lambda: settings_window(screen, "设置"), "Chinese title")
        screen.key(window, "Escape")

        def translated_welcome():
            items = controls(app, {"打开图片", "打开文件夹", "设置"})
            return items and "通用" not in items and "Open image" not in items

        wait_for(viewer, translated_welcome, "Translated viewer after closing Settings")

        def received():
            context = GLib.MainContext.default()
            while context.pending():
                context.iteration(False)
            return all(any(key[:2] == ("org.a11y.atspi.Cache", event) for key in signals)
                       for event in ("AddAccessible", "RemoveAccessible"))

        wait_for(viewer, received, "AT-SPI cache change signals")
        # Gio wraps a signal's arguments in a tuple. Cache signals carry
        # one struct each, while object events carry five separate fields.
        expected = {("org.a11y.atspi.Cache", "AddAccessible", "(((so)(so)(so)iiassusau))"),
                    ("org.a11y.atspi.Cache", "RemoveAccessible", "((so))"),
                    ("org.a11y.atspi.Event.Object", "ChildrenChanged", "(siiva{sv})")}
        if missing := expected - signals:
            raise ValueError(f"Missing AT-SPI signal signatures {missing}. Observed {signals}")
        print(f"Verified {backend} AT-SPI controls, reactivation, tab switch, Chinese and cache events.")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/lumaview")
    args = parser.parse_args()
    binary = args.binary.resolve(strict=True)
    for backend in ("x11", "wayland"):
        with tempfile.TemporaryDirectory(prefix="lv-at-") as home:
            env = {**os.environ, "HOME": home, "XDG_RUNTIME_DIR": home,
                   "XDG_DATA_HOME": f"{home}/data", "XDG_STATE_HOME": f"{home}/state",
                   "XDG_CONFIG_HOME": f"{home}/config", "XDG_CACHE_HOME": f"{home}/cache",
                   "GSETTINGS_BACKEND": "memory", "LC_ALL": "C.UTF-8", "NO_AT_BRIDGE": "1"}
            for key in ("DBUS_SESSION_BUS_ADDRESS", "AT_SPI_BUS_ADDRESS", "WAYLAND_DISPLAY",
                        "DISPLAY", "LANGUAGE", "XDG_SESSION_TYPE", "XDG_CURRENT_DESKTOP"):
                env.pop(key, None)
            drivers = list(Path("/usr/share/vulkan/icd.d").glob("lvp_icd*.json"))
            if drivers:
                env["VK_DRIVER_FILES"] = str(drivers[0])
            subprocess.run(["xvfb-run", "-a", "-s", "-screen 0 1440x960x24 -nolisten tcp",
                            sys.executable, "-c", "import sys, verify_accessibility as test\n"
                            "test.exercise(*sys.argv[1:])", backend, binary, home],
                           cwd=ROOT / "scripts", env=env, check=True, timeout=110)


if __name__ == "__main__":
    from tool_env import run_local
    run_local(main)
