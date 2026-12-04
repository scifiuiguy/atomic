cmake_minimum_required(VERSION 3.20)
project(atomic LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

file(READ "${CMAKE_SOURCE_DIR}/VERSION" ATOMIC_VERSION_RAW)
string(STRIP "${ATOMIC_VERSION_RAW}" ATOMIC_VERSION_STRING)

add_library(atomic_version STATIC src/version.cpp)
target_include_directories(atomic_version PUBLIC "${CMAKE_SOURCE_DIR}/include")
target_compile_definitions(
  atomic_version
  PRIVATE ATOMIC_VERSION_STRING="${ATOMIC_VERSION_STRING}"
)

enable_testing()
add_executable(atomic_version_test tests/cxx/test_version.cpp)
target_link_libraries(atomic_version_test PRIVATE atomic_version)
add_test(NAME atomic_version_test COMMAND atomic_version_test)