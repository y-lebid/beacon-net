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


class KeyReader:
    """Cross-platform non-blocking single-key terminal reader."""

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
            }.get(code)
        return self._normalize_char(ch)

    def _poll_posix(self) -> str | None:
        if self._fd is None:
            return None
        ready, _, _ = select.select([sys.stdin], [], [], 0)
        if not ready:
            return None

        ch = os.read(self._fd, 1).decode("utf-8", errors="ignore")
        if ch == "\x1b":
            seq_ready, _, _ = select.select([sys.stdin], [], [], 0.015)
            if not seq_ready:
                return "ESC"
            rest = os.read(self._fd, 4).decode("utf-8", errors="ignore")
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
            return "ESC"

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