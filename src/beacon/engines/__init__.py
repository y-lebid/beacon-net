from beacon.engines.base import RawSocket, ScanEngine
from beacon.engines.python_engine import PythonEngine

VALID_ENGINES = ("auto", "rust", "cpp", "python")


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
        except ImportError:
            if choice == "rust":
                raise RuntimeError(
                    "Rust engine requested, but native module is not built."
                )

    if choice in ("auto", "cpp"):
        try:
            from beacon.engines.cpp_engine import CppEngine

            return CppEngine()
        except ImportError:
            if choice == "cpp":
                raise RuntimeError(
                    "C++ engine requested, but native module is not built."
                )

    return PythonEngine()


__all__ = ["VALID_ENGINES", "PythonEngine", "RawSocket", "ScanEngine", "get_engine"]
