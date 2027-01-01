cmake_minimum_required(VERSION 3.25)
project(cp_mastery LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 23)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

include_directories(${CMAKE_SOURCE_DIR}/common/cpp)

file(GLOB_RECURSE CPP_SOURCES CONFIGURE_DEPENDS
    "phase*/cpp/*.cpp"
    "sandbox/cpp/*.cpp"
)

foreach(SRC_FILE ${CPP_SOURCES})
    get_filename_component(TARGET_NAME ${SRC_FILE} NAME_WE)
    add_executable(${TARGET_NAME}_cpp ${SRC_FILE})
endforeach()
