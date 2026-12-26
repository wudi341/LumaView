"""Read PE resources on the Windows build host with the system resource loader."""
import ctypes as ct
from ctypes import wintypes as win
from pathlib import Path
import struct
import sys
from xml.etree import ElementTree


def check(exe):
    kernel = ct.WinDLL("kernel32", use_last_error=True)

    def api(name, result, *parameters):
        func = getattr(kernel, name)
        func.restype = result
        func.argtypes = parameters
        return func

    load = api("LoadLibraryExW", win.HMODULE, win.LPCWSTR, win.HANDLE, win.DWORD)
    free = api("FreeLibrary", win.BOOL, win.HMODULE)
    find = api("FindResourceW", win.HRSRC, win.HMODULE, ct.c_void_p, ct.c_void_p)
    size = api("SizeofResource", win.DWORD, win.HMODULE, win.HRSRC)
    access = api("LoadResource", win.HGLOBAL, win.HMODULE, win.HRSRC)
    pin = api("LockResource", ct.c_void_p, win.HGLOBAL)
    # LOAD_LIBRARY_AS_DATAFILE | LOAD_LIBRARY_AS_IMAGE_RESOURCE, no entry point.
    module = load(str(exe.resolve(strict=True)), None, 0x02 | 0x20)
    if not module:
        raise ct.WinError(ct.get_last_error())

    def resource(kind):
        entry = find(module, 1, kind)
        if not entry:
            raise ct.WinError(ct.get_last_error())
        length = size(module, entry)
        buffer = pin(access(module, entry))
        if not length or not buffer:
            raise ct.WinError(ct.get_last_error())
        return ct.string_at(buffer, length)

    try:
        # The native backend uses LoadImageW(..., MAKEINTRESOURCE(1), IMAGE_ICON, ...).
        reserved, kind, count = struct.unpack_from("<HHH", resource(14))
        if (reserved, kind) != (0, 1) or count < 8:
            raise SystemExit("Missing multiscale window icon at group 1")
        manifest = ElementTree.fromstring(resource(24).rstrip(bytes(1)))
        if not any(node.tag.endswith("}dpiAwareness") and node.text == "PerMonitorV2"
                   for node in manifest.iter()):
            raise SystemExit("Per-monitor DPI manifest missing")
        print(f"Verified icon group 1 with {count} sizes and PerMonitorV2 manifest.")
    finally:
        free(module)


if __name__ == "__main__":
    check(Path(sys.argv[1]))
