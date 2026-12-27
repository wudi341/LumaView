"""Target LumaView's own Open With class for an isolated installer test."""


def check_installed(exe, photos, prog_id):
    import ctypes as ct
    from ctypes import wintypes as w
    from pathlib import Path
    import time

    class ShellExecuteInfo(ct.Structure):
        _fields_ = [
            ("cbSize", w.DWORD), ("fMask", w.ULONG), ("hwnd", w.HWND),
            ("lpVerb", w.LPCWSTR), ("lpFile", w.LPCWSTR), ("lpParameters", w.LPCWSTR),
            ("lpDirectory", w.LPCWSTR), ("nShow", ct.c_int), ("hInstApp", w.HINSTANCE),
            ("lpIDList", w.LPVOID), ("lpClass", w.LPCWSTR), ("hkeyClass", w.HKEY),
            ("dwHotKey", w.DWORD), ("hIcon", w.HANDLE), ("hProcess", w.HANDLE),
        ]

    user = ct.WinDLL("user32", use_last_error=True)
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    shell = ct.WinDLL("shell32", use_last_error=True)
    ole = ct.WinDLL("ole32")

    def api(dll, name, result, *args):
        f = getattr(dll, name)
        f.argtypes, f.restype = args, result
        return f

    launch = api(shell, "ShellExecuteExW", w.BOOL, ct.POINTER(ShellExecuteInfo))
    find = api(user, "FindWindowW", w.HWND, w.LPCWSTR, w.LPCWSTR)
    owner = api(user, "GetWindowThreadProcessId", w.DWORD, w.HWND, ct.POINTER(w.DWORD))
    post = api(user, "PostMessageW", w.BOOL, w.HWND, w.UINT, w.WPARAM, w.LPARAM)
    process_id = api(kernel, "GetProcessId", w.DWORD, w.HANDLE)
    process_path = api(kernel, "QueryFullProcessImageNameW", w.BOOL, w.HANDLE, w.DWORD,
                       w.LPWSTR, ct.POINTER(w.DWORD))
    wait = api(kernel, "WaitForSingleObject", w.DWORD, w.HANDLE, w.DWORD)
    release = api(kernel, "CloseHandle", w.BOOL, w.HANDLE)

    # CLASSNAME, NOCLOSEPROCESS, NOASYNC and FLAG_NO_UI. Never touch the
    # default association, or dispatch to an unspecified default application.
    info = ShellExecuteInfo(cbSize=ct.sizeof(ShellExecuteInfo),
                            fMask=0x1 | 0x40 | 0x100 | 0x400,
                            lpVerb="open", lpFile=str(photos[0]), lpClass=prog_id, nShow=1)
    if ole.CoInitializeEx(None, 0x2 | 0x4) < 0:
        raise RuntimeError("COM initialization failed")
    try:
        if not launch(ct.byref(info)) or not info.hProcess:
            raise ct.WinError(ct.get_last_error())
        path = ct.create_unicode_buffer(32768)
        length = w.DWORD(len(path))
        if not process_path(info.hProcess, 0, path, ct.byref(length)):
            raise ct.WinError(ct.get_last_error())
        if not Path(path.value).samefile(exe):
            raise RuntimeError("Shell did not start the installed LumaView")
        pid = process_id(info.hProcess)

        def selected(index):
            deadline = time.monotonic() + 25
            title = f"{photos[index].name}  ({index + 1}/{len(photos)})  —  LumaView"
            while time.monotonic() < deadline:
                hwnd = find(None, title)
                actual = w.DWORD()
                if hwnd and owner(hwnd, ct.byref(actual)) and actual.value == pid:
                    return hwnd
                if wait(info.hProcess, 50) == 0:
                    break
            raise RuntimeError(f"Installed LumaView did not show file {index + 1}")

        hwnd = selected(0)
        print("Verified Windows Shell Open With and the Unicode window title.", flush=True)
        # Post only to the installed test process's verified HWND. These
        # are extended arrow keys with one press, followed by a key release.
        for vk, scan, index in [(0x27, 0x4D, 1), (0x27, 0x4D, 2),
                                (0x27, 0x4D, 0), (0x25, 0x4B, 2)]:
            flags = (scan << 16) | 0x01000001
            if not post(hwnd, 0x0100, vk, flags) or not post(hwnd, 0x0101, vk, flags | 0xC0000000):
                raise ct.WinError(ct.get_last_error())
            if selected(index) != hwnd:
                raise RuntimeError("Navigation did not use the original installed window")
        print("Verified installed Win32 arrow-key navigation and wrap in both directions.")
        if not post(hwnd, 0x0010, 0, 0) or wait(info.hProcess, 10000) != 0:
            raise RuntimeError("Could not close the verified LumaView window")
    finally:
        if info.hProcess:
            release(info.hProcess)
        ole.CoUninitialize()
