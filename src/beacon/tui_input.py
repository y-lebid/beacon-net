from __future__ import annotations

import os
import sys
from types import TracebackType

if os.name == "nt":
    import msvcrt
else:
    import select
    import termios
    import tty


def _utf8_seq_len(first_byte: int) -> int:
    if first_byte < 0x80:
        return 1
    if (first_byte & 0xE0) == 0xC0:
        return 2
    if (first_byte & 0xF0) == 0xE0:
        return 3
    if (first_byte & 0xF8) == 0xF0:
        return 4
    return 1


class KeyReader:
    """Cross-platform non-blocking single-key terminal reader with UTF-8 support."""

    def __init__(self) -> None:
        self._fd: int | None = None
        self._old_settings: list | None = None

    def __enter__(self) -> KeyReader:
        if os.name != "nt" and sys.stdin.isatty():
            self._fd = sys.stdin.fileno()
            self._old_settings = termios.tcgetattr(self._fd)
            tty.setcbreak(self._fd)
        return self

    def __exit__(
        self,
        exc_type: type[BaseException] | None,
        exc_val: BaseException | None,
        exc_tb: TracebackType | None,
    ) -> None:
        if self._fd is not None and self._old_settings is not None:
            termios.tcsetattr(self._fd, termios.TCSADRAIN, self._old_settings)

    def poll(self) -> str | None:
        """Return a normalized key token if pressed, otherwise None."""
        if os.name == "nt":
            return self._poll_windows()
        return self._poll_posix()

    def _poll_windows(self) -> str | None:
        if not msvcrt.kbhit():
            return None
        ch = msvcrt.getwch()
        if ch in ("\x00", "\xe0"):
            code = msvcrt.getwch()
            return {
                "H": "UP",
                "P": "DOWN",
                "K": "LEFT",
                "M": "RIGHT",
                "I": "PGUP",
                "Q": "PGDN",
                "G": "HOME",
                "O": "END",
                "S": "DELETE",
            }.get(code)
        return self._normalize_char(ch)

    def _poll_posix(self) -> str | None:
        if self._fd is None:
            return None
        ready, _, _ = select.select([sys.stdin], [], [], 0)
        if not ready:
            return None

        first = os.read(self._fd, 1)
        if not first:
            return None

        if first == b"\x1b":
            seq_ready, _, _ = select.select([sys.stdin], [], [], 0.015)
            if not seq_ready:
                return "ESC"
            rest = os.read(self._fd, 6).decode("utf-8", errors="ignore")
            if rest.startswith("[A"):
                return "UP"
            if rest.startswith("[B"):
                return "DOWN"
            if rest.startswith("[C"):
                return "RIGHT"
            if rest.startswith("[D"):
                return "LEFT"
            if rest.startswith("[5~"):
                return "PGUP"
            if rest.startswith("[6~"):
                return "PGDN"
            if rest.startswith(("[H", "[1~", "OH")):
                return "HOME"
            if rest.startswith(("[F", "[4~", "OF")):
                return "END"
            if rest.startswith("[3~"):
                return "DELETE"
            return "ESC"

        seq_len = _utf8_seq_len(first[0])
        raw = first
        if seq_len > 1:
            remaining = seq_len - 1
            for _ in range(remaining):
                more, _, _ = select.select([sys.stdin], [], [], 0.01)
                if not more:
                    break
                chunk = os.read(self._fd, 1)
                if not chunk:
                    break
                raw += chunk

        ch = raw.decode("utf-8", errors="ignore")
        return self._normalize_char(ch)

    @staticmethod
    def _normalize_char(ch: str) -> str | None:
        if not ch:
            return None
        if ch == "\x03":
            raise KeyboardInterrupt
        if ch in ("\r", "\n"):
            return "ENTER"
        if ch == "\t":
            return "TAB"
        if ch in ("\x7f", "\x08"):
            return "BACKSPACE"
        if ch == " ":
            return "SPACE"
        return ch
