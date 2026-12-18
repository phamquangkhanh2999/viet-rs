cmake_minimum_required(VERSION 3.16)
project(fcitx5-vietrs VERSION 0.1.0 LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

find_package(Fcitx5Core REQUIRED)

set(VIET_RS_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/..")
set(VIET_RS_INCLUDE "${VIET_RS_ROOT}/core/include")
set(VIET_RS_STATIC_LIB "${VIET_RS_ROOT}/target/release/libviet_rs_core.a")

if(NOT EXISTS "${VIET_RS_STATIC_LIB}")
    message(FATAL_ERROR "Missing ${VIET_RS_STATIC_LIB}. Run 'cargo build --release -p viet-rs-core' first.")
endif()

add_library(vietrs MODULE src/vietrs.cpp)
set_target_properties(vietrs PROPERTIES PREFIX "lib")
target_include_directories(vietrs PRIVATE "${VIET_RS_INCLUDE}")
target_link_libraries(vietrs PRIVATE
    Fcitx5::Core
    "${VIET_RS_STATIC_LIB}"
    pthread
    dl
    m
)

include(GNUInstallDirs)
install(TARGETS vietrs DESTINATION "${CMAKE_INSTALL_LIBDIR}/fcitx5")
install(FILES data/vietrs.conf DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/addon")
install(FILES data/vietrs-im.conf DESTINATION "${CMAKE_INSTALL_DATADIR}/fcitx5/inputmethod" RENAME vietrs.conf)
