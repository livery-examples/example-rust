cmake_minimum_required(VERSION 3.24)
project(cpp_codec CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)

add_library(cpp_codec src/cpp_codec.cpp)
target_include_directories(cpp_codec PUBLIC src)
set_target_properties(cpp_codec PROPERTIES WINDOWS_EXPORT_ALL_SYMBOLS ON)

install(TARGETS cpp_codec)
install(FILES src/cpp_codec.h DESTINATION include)

enable_testing()
add_executable(test_cpp_codec tests/test_cpp_codec.cpp)
target_link_libraries(test_cpp_codec PRIVATE cpp_codec)
add_test(NAME test_cpp_codec COMMAND test_cpp_codec)
