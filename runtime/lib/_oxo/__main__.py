"""Runs a program: `python _oxo/__main__.py (display | headless) <program>`"""

import sys
import traceback
from pathlib import Path
from types import ModuleType


def main() -> None:
    mode, program = sys.argv[1:]
    sys.path[0] = str(Path(__file__).parent.parent)
    sys.path.insert(1, str(Path(program).parent))

    from _oxo import device

    device.connect(mode == "display")
    sys.argv = [program]
    module = ModuleType("__main__")
    module.__file__ = program
    sys.modules["__main__"] = module
    try:
        code = compile(Path(program).read_bytes(), program, "exec", dont_inherit=True)
        exec(code, module.__dict__)
    except KeyboardInterrupt:
        sys.exit(130)
    except Exception as error:
        # Without the frame of this function.
        trace = error.__traceback__
        traceback.print_exception(type(error), error, trace and trace.tb_next)
        sys.exit(1)


main()
