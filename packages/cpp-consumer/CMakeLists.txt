cmake_minimum_required(VERSION 3.24)
project(cpp_consumer CXX)

if(MSVC AND DEFINED CMAKE_PROJECT_INCLUDE)
  string(REGEX REPLACE "/O[12x]|/Ob[12]" "" CMAKE_CXX_FLAGS_RELEASE "${CMAKE_CXX_FLAGS_RELEASE}")
  add_compile_options(/Zi /Od /Ob0)
  add_link_options(/DEBUG:FULL)
endif()

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

find_package(example-ffi-rs REQUIRED)

add_library(cpp_consumer src/cpp_consumer.cpp)
target_include_directories(cpp_consumer PUBLIC src)
target_link_libraries(cpp_consumer PUBLIC example-ffi-rs::example-ffi-rs)
set_target_properties(cpp_consumer PROPERTIES WINDOWS_EXPORT_ALL_SYMBOLS ON)

install(TARGETS cpp_consumer)
install(FILES src/cpp_consumer.h DESTINATION include)

enable_testing()
add_executable(test_cpp_consumer tests/test_cpp_consumer.cpp)
target_link_libraries(test_cpp_consumer PRIVATE cpp_consumer)
add_test(NAME test_cpp_consumer COMMAND test_cpp_consumer)
