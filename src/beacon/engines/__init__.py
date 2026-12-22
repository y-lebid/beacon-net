from beacon.engines.base import RawSocket, ScanEngine
from beacon.engines.python_engine import PythonEngine

VALID_ENGINES = ("auto", "rust", "python")


def get_engine(name: str = "auto") -> ScanEngine:
    choice = name.strip().lower()
    if choice not in VALID_ENGINES:
        raise ValueError(
            f"Unknown engine '{name}'. Expected one of: {', '.join(VALID_ENGINES)}"
        )

    if choice in ("auto", "rust"):
        try:
            from beacon.engines.rust_engine import RustEngine

            return RustEngine()
        except (ImportError, OSError) as exc:
            if choice == "rust":
                raise RuntimeError(
                    "Rust engine requested, but native module is not built."
                ) from exc

    return PythonEngine()


__all__ = ["VALID_ENGINES", "PythonEngine", "RawSocket", "ScanEngine", "get_engine"]
