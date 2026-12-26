# Compiles for the realm, a static arm64 Linux system, with zig.
set(CMAKE_SYSTEM_NAME Linux)
set(CMAKE_SYSTEM_PROCESSOR aarch64)

find_program(ZIG NAMES zig python-zig REQUIRED)
set(CMAKE_C_COMPILER "${ZIG}" cc)
set(CMAKE_CXX_COMPILER "${ZIG}" c++)
set(CMAKE_C_COMPILER_TARGET aarch64-linux-musl)
set(CMAKE_CXX_COMPILER_TARGET aarch64-linux-musl)

# The Mac's own ar cannot index Linux object files.
set(CMAKE_AR "${ZIG}")
set(CMAKE_RANLIB "${ZIG}")
foreach(LANGUAGE C CXX)
    set(CMAKE_${LANGUAGE}_ARCHIVE_CREATE "<CMAKE_AR> ar qc <TARGET> <OBJECTS>")
    set(CMAKE_${LANGUAGE}_ARCHIVE_APPEND "<CMAKE_AR> ar q <TARGET> <OBJECTS>")
    set(CMAKE_${LANGUAGE}_ARCHIVE_FINISH "<CMAKE_RANLIB> ranlib <TARGET>")
endforeach()
