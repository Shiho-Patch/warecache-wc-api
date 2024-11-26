if (CMAKE_BUILD_TYPE STREQUAL "Debug")
    set(CARGO_CMD cargo build)
    set(TARGET_DIR "debug")
else ()
    set(CARGO_CMD cargo build --release)
    set(TARGET_DIR "release")
endif ()

set(WCAPI_SO "${CMAKE_CURRENT_BINARY_DIR}/${TARGET_DIR}/libwc_api.so")
set(WCAPI_H "${CMAKE_CURRENT_BINARY_DIR}/wc-api.h")
set(WCAPI_CPP_H "${CMAKE_CURRENT_BINARY_DIR}/wc-api-cpp.h")

add_custom_target( wcapi ALL 
    COMMENT "Compiling Rust Warecache API library"
    COMMAND CARGO_TARGET_DIR=${CMAKE_CURRENT_BINARY_DIR} ${CARGO_CMD}
    COMMAND cp ${WCAPI_SO} ${CMAKE_CURRENT_BINARY_DIR}
    # COMMAND cp ${WCACPI_H} ${CMAKE_CURRENT_BINARY_DIR}
    # COMMAND cp ${WCACPI_CPP_H} ${CMAKE_CURRENT_BINARY_DIR}
    WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR})
    set_target_properties(wcapi PROPERTIES LOCATION ${CMAKE_CURRENT_BINARY_DIR}
)

# Tests for wc-api
add_test(NAME wcapi_test 
    COMMAND cargo test
    WORKING_DIRECTORY ${CMAKE_CURRENT_SOURCE_DIR}
)