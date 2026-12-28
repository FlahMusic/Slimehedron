# Slimehedron.vst3: the Rust plugin (slimehedron-plugin, a CLAP inside) linked into one VST3 by clap-wrapper.
# ADR 0015: VST3 is the only format Flah installs. The CLAP is plumbing; nothing here ships a .clap.
#
# Easiest: double-click vst\build-vst3.cmd. By hand (from vst\; needs Rust, CMake and Visual Studio's C++ tools):
#   cmake -S vst3 -B target\vst3 -A x64
#   cmake --build target\vst3 --config Release
# Result: the folder target\vst3\Release\Slimehedron.vst3. Cargo runs as part of the build.
cmake_minimum_required(VERSION 3.21)
set(CMAKE_POLICY_VERSION_MINIMUM 3.5)   # the SDKs' own CMake files ask for old minimums; CMake 4 refuses those otherwise
project(slimehedron-vst3 LANGUAGES C CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")   # /MT, as clap-wrapper does: no VC++ runtime to install

include(FetchContent)
# Steinberg's VST3 SDK, MIT since 3.8 (Oct 2025). Only the three parts the wrapper compiles.
FetchContent_Declare(vst3sdk
    GIT_REPOSITORY https://github.com/steinbergmedia/vst3sdk.git
    GIT_TAG v3.8.0_build_66
    GIT_SHALLOW TRUE
    GIT_SUBMODULES base pluginterfaces public.sdk
    SOURCE_SUBDIR do-not-configure)
FetchContent_MakeAvailable(vst3sdk)
set(VST3_SDK_ROOT "${vst3sdk_SOURCE_DIR}")

# clap-wrapper (MIT). It downloads the CLAP headers itself (CPM).
set(CLAP_WRAPPER_DOWNLOAD_DEPENDENCIES TRUE)
set(CLAP_WRAPPER_DONT_ADD_TARGETS TRUE)
FetchContent_Declare(clap-wrapper
    GIT_REPOSITORY https://github.com/free-audio/clap-wrapper.git
    GIT_TAG v0.9.1
    GIT_SHALLOW TRUE
    PATCH_COMMAND ${CMAKE_COMMAND} -P "${CMAKE_CURRENT_SOURCE_DIR}/patch-wrapper.cmake")   # its MIDI out and extra outputs
FetchContent_MakeAvailable(clap-wrapper)

# The Rust side: cargo builds slimehedron_plugin.lib every time (it is quick when nothing changed), with the static
# C runtime to match (crt-static), in its own target dir so it never invalidates the plain `cargo test` build.
get_filename_component(VST_DIR "${CMAKE_CURRENT_SOURCE_DIR}/.." ABSOLUTE)
set(RUST_DIR "${CMAKE_BINARY_DIR}/rust")
set(RUST_LIB "${RUST_DIR}/release/slimehedron_plugin.lib")
add_custom_target(slimehedron-rust
    COMMAND ${CMAKE_COMMAND} -E env "RUSTFLAGS=-C target-feature=+crt-static"
            cargo build --release -p slimehedron-plugin --target-dir "${RUST_DIR}"
    WORKING_DIRECTORY "${VST_DIR}"
    BYPRODUCTS "${RUST_LIB}"
    USES_TERMINAL)

add_library(Slimehedron MODULE vst3-shim.cpp)
add_dependencies(Slimehedron slimehedron-rust)
# Rust's std wants these (cargo rustc -- --print native-static-libs).
target_link_libraries(Slimehedron PRIVATE "${RUST_LIB}" kernel32 ntdll userenv ws2_32 dbghelp)
# The wrapper finds the plugin by looking up clap_entry in its own file: export it, and keep it from being dropped.
target_link_options(Slimehedron PRIVATE /EXPORT:clap_entry,DATA /INCLUDE:clap_entry)
# The folder form (Slimehedron.vst3\Contents_64-win\Slimehedron.vst3): Steinberg's validator fails the old single file.
target_add_vst3_wrapper(TARGET Slimehedron OUTPUT_NAME Slimehedron WINDOWS_FOLDER_VST3 TRUE)

# slimehedron-vst3-test: a tiny host (Steinberg's hosting code) that loads the built Slimehedron.vst3, plays notes and
# checks the sound. Run: target\vst3\Release\slimehedron-vst3-test.exe target\vst3\Release\Slimehedron.vst3
set(SDK "${VST3_SDK_ROOT}")
file(GLOB TEST_HOST_PI "${SDK}/pluginterfaces/base/*.cpp")
add_executable(slimehedron-vst3-test test-host.cpp ${TEST_HOST_PI}
    "${SDK}/public.sdk/source/vst/hosting/module.cpp"
    "${SDK}/public.sdk/source/vst/hosting/module_win32.cpp"
    "${SDK}/public.sdk/source/vst/hosting/hostclasses.cpp"
    "${SDK}/public.sdk/source/vst/hosting/eventlist.cpp"
    "${SDK}/public.sdk/source/vst/hosting/processdata.cpp"
    "${SDK}/public.sdk/source/vst/hosting/parameterchanges.cpp"
    "${SDK}/public.sdk/source/vst/hosting/pluginterfacesupport.cpp"
    "${SDK}/public.sdk/source/vst/utility/stringconvert.cpp"
    "${SDK}/public.sdk/source/common/commonstringconvert.cpp"
    "${SDK}/public.sdk/source/vst/vstinitiids.cpp")
target_include_directories(slimehedron-vst3-test PRIVATE "${SDK}")
target_compile_definitions(slimehedron-vst3-test PRIVATE $<$<CONFIG:Debug>:DEVELOPMENT=1> $<$<CONFIG:Release>:RELEASE=1>)
add_dependencies(slimehedron-vst3-test Slimehedron)
