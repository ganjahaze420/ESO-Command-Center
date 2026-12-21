"""Fail packaging when the application in the finished ZIP has no compass."""
import ctypes
from pathlib import Path
import plistlib
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile


def check_windows(archive):
    # Ask the Windows shell for the count of icon groups in the packaged EXE.
    # ExtractAssociatedIcon can return a generic fallback even for a missing icon.
    with TemporaryDirectory() as folder:
        exe = archive.extract("eso-command-center-native.exe", folder)
        count = ctypes.windll.shell32.ExtractIconExW
        count.argtypes = [ctypes.c_wchar_p, ctypes.c_int, ctypes.c_void_p,
                          ctypes.c_void_p, ctypes.c_uint]
        count.restype = ctypes.c_uint
        if count(exe, -1, None, None, 0) != 1:
            raise SystemExit("Expected one application icon group in the Windows EXE")


def check_macos(archive, source):
    root = "ESO Command Center.app/Contents/"
    info = plistlib.loads(archive.read(root + "Info.plist"))
    if info.get("CFBundleIconFile") != "Compass.icns":
        raise SystemExit("Missing Finder icon declaration")
    icon = archive.read(root + "Resources/Compass.icns")
    if not icon.startswith(b"icns") or icon != source.read_bytes():
        raise SystemExit("Packaged Finder icon differs from the generated compass")


if __name__ == "__main__":
    with ZipFile(sys.argv[1]) as package:
        if len(sys.argv) == 2:
            check_windows(package)
        else:
            check_macos(package, Path(sys.argv[2]))
    print("Verified application icon in", sys.argv[1])
