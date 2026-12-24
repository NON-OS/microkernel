# NONOS Operating System
# Copyright (C) 2026 NONOS Contributors
# SPDX-License-Identifier: AGPL-3.0-or-later
#
# cc-test, an external project of the cross build of LLVM (cross.sh names
# this directory in LLVM_EXTERNAL_PROJECTS), so it links the clang and lld
# libraries of that same build: the runner, the steps, the ELF check, the
# in-process driver (drive.cpp) and cc1_main of the clang program. The pack
# it carries is CC_TEST_PACK (tools/nonos_llvm/pack.py, written by
# carry.sh before cc-test is built).
set(CC_TEST_PACK "" CACHE FILEPATH "The pack cc-test carries")
if(NOT CC_TEST_PACK)
  message(FATAL_ERROR "cc-test: CC_TEST_PACK names no pack")
endif()

set(CLANG_SRC ${LLVM_MAIN_SRC_DIR}/../clang)
set(LLD_SRC ${LLVM_MAIN_SRC_DIR}/../lld)
# What the clang program links (clang/tools/driver/CMakeLists.txt).
set(LLVM_LINK_COMPONENTS ${LLVM_TARGETS_TO_BUILD} Analysis CodeGen Core IPO
  InstCombine Instrumentation MC MCParser ObjCARCOpts Option ScalarOpts
  Support TargetParser TransformUtils Vectorize)

add_llvm_executable(cc-test
  runner.c tree.c mark.c steps.c steps_run.c child.c elf.c pack.c sqlite.c links.c drive.cpp
  ${CLANG_SRC}/tools/driver/cc1_main.cpp
  DEPENDS clang-tablegen-targets)
target_include_directories(cc-test PRIVATE
  ${CMAKE_CURRENT_SOURCE_DIR}
  ${CMAKE_CURRENT_SOURCE_DIR}/../../nonos_ruby/suite
  ${CLANG_SRC}/include ${LLVM_BINARY_DIR}/tools/clang/include
  ${LLD_SRC}/include ${LLVM_BINARY_DIR}/tools/lld/include)
target_link_libraries(cc-test PRIVATE
  clangBasic clangCodeGen clangDriver clangFrontend clangFrontendTool
  clangSerialization lldCommon lldELF)
# The development probe of the C library (cc-test mark), made by
# userland/nonos_musl/build.sh beside the driver this build compiles with;
# only cc-test links it, and nonos-native-check --dev holds it.
get_filename_component(NONOS_MUSL ${CMAKE_C_COMPILER} DIRECTORY)
set(NONOS_DEV_PROBE ${NONOS_MUSL}/dev/nonos_dev_probe.o)
if(NOT EXISTS ${NONOS_DEV_PROBE})
  message(FATAL_ERROR "cc-test: no ${NONOS_DEV_PROBE}: build userland/nonos_musl first")
endif()
target_sources(cc-test PRIVATE ${NONOS_DEV_PROBE})
target_include_directories(cc-test PRIVATE ${NONOS_MUSL}/dev)
set_source_files_properties(pack.c PROPERTIES
  COMPILE_DEFINITIONS "CC_TEST_PACK=\"${CC_TEST_PACK}\""
  OBJECT_DEPENDS ${CC_TEST_PACK})
