# Builds the realm's /init: the Rust payload and llama.cpp in one static Linux program.
cmake_minimum_required(VERSION 3.22.1)
project(vm_payload LANGUAGES C CXX)

if(NOT CMAKE_SYSTEM_PROCESSOR STREQUAL "aarch64")
    message(FATAL_ERROR "Build the payload with --toolchain toolchain.cmake")
endif()

# The realm has no shared libraries.
set(BUILD_SHARED_LIBS OFF)
set(GGML_NATIVE OFF)
set(GGML_OPENMP OFF)
set(GGML_LLAMAFILE OFF)
add_subdirectory(third_party/llama.cpp EXCLUDE_FROM_ALL)

# Cargo builds the Rust part as a static library.
find_program(CARGO cargo HINTS "$ENV{HOME}/.cargo/bin" "$ENV{CARGO_HOME}/bin" REQUIRED)
set(RUST_TARGET aarch64-unknown-linux-musl)
set(RUST_TARGET_DIR "${CMAKE_BINARY_DIR}/cargo")
set(RUST_LIBRARY "${RUST_TARGET_DIR}/${RUST_TARGET}/release/libvm_payload.a")
file(GLOB_RECURSE RUST_SOURCES CONFIGURE_DEPENDS
    "${CMAKE_CURRENT_SOURCE_DIR}/src/*.rs"
    "${CMAKE_CURRENT_SOURCE_DIR}/../protocol/rust/src/*.rs")
# Without crt-static, the library leaves the C library out, so that zig's is the only one.
add_custom_command(
    OUTPUT "${RUST_LIBRARY}"
    COMMAND ${CMAKE_COMMAND} -E env
        "CARGO_TARGET_AARCH64_UNKNOWN_LINUX_MUSL_RUSTFLAGS=-Ctarget-feature=-crt-static"
        "CARGO_TARGET_DIR=${RUST_TARGET_DIR}"
        "${CARGO}" build --locked --release --target ${RUST_TARGET}
        --manifest-path "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml"
    DEPENDS "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.toml" "${CMAKE_CURRENT_SOURCE_DIR}/Cargo.lock" ${RUST_SOURCES}
    VERBATIM)
add_custom_target(payload_rust DEPENDS "${RUST_LIBRARY}")

# llama_abi.c is the only C source: it reports llama.h struct sizes to the Rust code.
add_executable(vm-payload llama_abi.c)
add_dependencies(vm-payload payload_rust)
target_compile_options(vm-payload PRIVATE -Wall -Wextra)
target_link_libraries(vm-payload PRIVATE "${RUST_LIBRARY}" llama unwind)
target_link_options(vm-payload PRIVATE -static -s)
set_target_properties(vm-payload PROPERTIES LINKER_LANGUAGE CXX)
