"""Drive only the two IFileOpenDialog instances requested by our child process."""
import ctypes as ct
import os
import platform
import subprocess
import time


def check_dialogs(command, root, env, photo):
    if not (platform.system() == "Windows" and os.environ.get("GITHUB_ACTIONS") == "true"
            and os.environ.get("LUMAVIEW_RUNNER") == "github-hosted"):
        raise RuntimeError("Requires the disposable hosted Windows desktop")
    from ctypes import wintypes as w
    user = ct.WinDLL("user32", use_last_error=True)

    def api(name, result, *args):
        f = getattr(user, name)
        f.argtypes, f.restype = args, result
        return f

    enum_proc = ct.WINFUNCTYPE(w.BOOL, w.HWND, w.LPARAM)
    children = api("EnumChildWindows", w.BOOL, w.HWND, enum_proc, w.LPARAM)
    find = api("FindWindowExW", w.HWND, w.HWND, w.HWND, w.LPCWSTR, w.LPCWSTR)
    owner = api("GetWindowThreadProcessId", w.DWORD, w.HWND, ct.POINTER(w.DWORD))
    visible = api("IsWindowVisible", w.BOOL, w.HWND)
    parent = api("GetParent", w.HWND, w.HWND)
    kind = api("GetClassNameW", ct.c_int, w.HWND, w.LPWSTR, ct.c_int)
    control_id = api("GetDlgCtrlID", ct.c_int, w.HWND)
    send = api("SendMessageTimeoutW", w.LPARAM, w.HWND, w.UINT, w.WPARAM, w.LPARAM,
               w.UINT, w.UINT, ct.POINTER(ct.c_size_t))
    post = api("PostMessageW", w.BOOL, w.HWND, w.UINT, w.WPARAM, w.LPARAM)
    output = root / "native-session.log"

    def log():
        return output.read_text(encoding="utf-8", errors="replace")

    def ours(hwnd):
        pid = w.DWORD()
        return hwnd and owner(hwnd, ct.byref(pid)) and pid.value == child.pid and child.poll() is None

    def class_name(hwnd):
        result = ct.create_unicode_buffer(100)
        if ours(hwnd):
            kind(hwnd, result, len(result))
        return result.value

    def locate():
        dialog = None
        while True:
            dialog = find(None, dialog, "#32770", None)
            if not dialog or (ours(dialog) and visible(dialog)):
                return dialog

    def interact(mode):
        start = time.monotonic()
        seen = []
        while child.poll() is None and time.monotonic() - start < 90:
            time.sleep(.04)
            if f"LumaView picker {mode}" not in log():
                continue
            dialog = locate()
            if not dialog:
                continue
            controls = []

            @enum_proc
            def item(hwnd, _):
                if ours(hwnd) and visible(hwnd):
                    controls.append((hwnd, class_name(hwnd), control_id(hwnd), class_name(parent(hwnd))))
                return True

            children(dialog, item, 0)
            seen = [(c, n, p) for _, c, n, p in controls if c in ("Edit", "Button")]
            # The file-name box lives in the editable combo, separate from search.
            inputs = [h for h, c, _, p in controls if c == "Edit" and p in ("ComboBox", "ComboBoxEx32")]
            wanted = 1 if mode == "select" else 2  # IDOK / IDCANCEL
            buttons = [h for h, c, n, _ in controls if c == "Button" and n == wanted]
            # The folder picker uses a plain Edit (0x480) rather than
            # the file dialog's combo. Cancel only needs IDCANCEL.
            if len(buttons) != 1 or (mode == "select" and len(inputs) != 1):
                continue
            if mode == "select":
                data = ct.create_unicode_buffer(str(photo))
                result = ct.c_size_t()
                if not (ours(inputs[0]) and send(inputs[0], 0x000C, 0, ct.addressof(data),
                                                 3, 2000, ct.byref(result)) and result.value):
                    raise RuntimeError("The test dialog rejected WM_SETTEXT")
            if not (ours(buttons[0]) and post(buttons[0], 0x00F5, 0, 0)):  # BM_CLICK
                raise RuntimeError("Could not confirm the test dialog")
            return
        raise RuntimeError(f"Missing {mode} dialog controls in our process. Controls {seen}.\n{log()}")

    with output.open("wb") as capture:
        child = subprocess.Popen(command, cwd=root, env={**env, "LUMAVIEW_TEST_PICKER": "1"},
                                 stdout=capture, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        try:
            interact("select")
            interact("cancel")
            # The debug viewer also verifies 8K previews and full-size crops
            # after both dialogs have closed. No further input is sent.
            code = child.wait(timeout=180)
        finally:
            if child.poll() is None:
                child.terminate()
                child.wait(timeout=10)
    return subprocess.CompletedProcess(command, code, log(), "")
