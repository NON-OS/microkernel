# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as published by
# the Free Software Foundation, either version 3 of the License, or
# (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.
"""The LLVM of the Rust bootstrap built lean: the static libraries rustc_llvm
links and nothing else rustc does not use, each part off in the
[llvm.build-config] of bootstrap.toml.

The bootstrap passes that table to every LLVM it builds: the one of the
build machine and the one of the NONOS host (src/bootstrap/src/core/
build_steps/llvm.rs, the loop over llvm_build_config). The build machine
LLVM gives the bootstrap its llvm-config (prebuilt_llvm_config) and gives
the NONOS host LLVM and lld their llvm-tblgen (LLVM_TABLEGEN,
LLVM_TABLEGEN_EXE, beside that llvm-config). So LLVM_INCLUDE_TOOLS and
LLVM_BUILD_TOOLS stay on, as llvm-config is a tool and installed only with
them, and LLVM_BUILD_UTILS stays on, as llvm-tblgen is installed only with
it; every tool but llvm-config is off by its own LLVM_TOOL_*_BUILD, the
whole set read from the tools directory of the source.

NONOS has no shared objects, and nonos-c++ refuses -shared: libLTO
(tools/lto), libRemarks (tools/remarks-shlib), LLVMgold (tools/gold) and
libLLVM (tools/llvm-shlib) are tools, so the set takes them, and the
dylib, plugin and binding switches are off as well. llvm-exegesis, one of
the set, reads <asm/prctl.h>, a header of the Linux kernel the NONOS
sysroot does not carry."""

from pathlib import Path

# The one LLVM tool the bootstrap runs: llvm-config of the build machine.
KEPT = ("llvm-config",)
# Utils (FileCheck, yaml-bench, not, count, split-file), examples, tests,
# benchmarks, docs, the shared libLLVM and libLLVM-C, plugins, bindings.
OFF = ("LLVM_INCLUDE_UTILS", "LLVM_INCLUDE_EXAMPLES", "LLVM_INCLUDE_TESTS",
       "LLVM_INCLUDE_BENCHMARKS", "LLVM_INCLUDE_DOCS", "LLVM_BUILD_LLVM_DYLIB",
       "LLVM_LINK_LLVM_DYLIB", "LLVM_BUILD_LLVM_C_DYLIB", "LLVM_ENABLE_PLUGINS",
       "LLVM_ENABLE_BINDINGS")


def tool_key(name):
    """The cmake switch of the LLVM tool directory `name`, as
    canonicalize_tool_name of llvm/cmake/modules/AddLLVM.cmake spells it."""
    return "LLVM_TOOL_" + name.replace("-", "_").upper() + "_BUILD"


def tools(src):
    """The tool directories of the LLVM of the Rust source `src`: each
    directory of src/llvm-project/llvm/tools holding a CMakeLists.txt, as
    create_llvm_tool_options reads them."""
    root = Path(src) / "src" / "llvm-project" / "llvm" / "tools"
    names = sorted(d.name for d in root.iterdir() if (d / "CMakeLists.txt").is_file())
    if "llvm-config" not in names:
        raise SystemExit(f"{root}: no llvm-config among the LLVM tools")
    return names


def keys(names):
    """Every cmake key the build-config turns off for the tool directories
    `names`: the fixed set, then each tool but the kept ones."""
    return list(OFF) + [tool_key(n) for n in sorted(set(names)) if n not in KEPT]
