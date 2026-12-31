file(GLOB_RECURSE CORE_SOURCES "*.cpp")
file(GLOB RULE_PREPROCESSING_SOURCES "rule_preprocessing/*.cpp")
list(REMOVE_ITEM CORE_SOURCES
    "${CMAKE_CURRENT_SOURCE_DIR}/cpp2rust.cpp"
    ${RULE_PREPROCESSING_SOURCES}
)

# The types and traits that the generated code names, which a user-defined type
# must not hide.
file(GLOB_RECURSE RUNTIME_SOURCES CONFIGURE_DEPENDS
    "${PROJECT_SOURCE_DIR}/libcc2rs/src/*.rs"
    "${PROJECT_SOURCE_DIR}/rules/*/shim.rs"
)
set(RUNTIME_TYPES)
foreach(source ${RUNTIME_SOURCES})
  file(STRINGS "${source}" declarations
       REGEX "^ *pub (unsafe )?(struct|trait|type|enum|union) [A-Za-z0-9_]+")
  foreach(declaration ${declarations})
    string(REGEX MATCH "(struct|trait|type|enum|union) ([A-Za-z0-9_]+)" _
           "${declaration}")
    list(APPEND RUNTIME_TYPES "${CMAKE_MATCH_2}")
  endforeach()
endforeach()
list(SORT RUNTIME_TYPES)
list(REMOVE_DUPLICATES RUNTIME_TYPES)
list(TRANSFORM RUNTIME_TYPES REPLACE "(.+)" "\"\\1\",")
list(JOIN RUNTIME_TYPES "\n" RUNTIME_TYPES)
file(GENERATE OUTPUT "${CMAKE_CURRENT_BINARY_DIR}/generated/runtime_types.inc"
     CONTENT "${RUNTIME_TYPES}\n")
set_property(DIRECTORY APPEND PROPERTY CMAKE_CONFIGURE_DEPENDS
             ${RUNTIME_SOURCES})

add_library(cpp2rust_core STATIC ${CORE_SOURCES})
llvm_update_compile_flags(cpp2rust_core)

target_link_libraries(cpp2rust_core PUBLIC
    clang-cpp
)
target_include_directories(cpp2rust_core PUBLIC ${CMAKE_CURRENT_SOURCE_DIR})
target_include_directories(cpp2rust_core PRIVATE
                           ${CMAKE_CURRENT_BINARY_DIR}/generated)
target_include_directories(cpp2rust_core SYSTEM PUBLIC ${CLANG_INCLUDE_DIRS} ${LLVM_INCLUDE_DIRS})
target_compile_definitions(cpp2rust_core PUBLIC ${LLVM_DEFINITIONS})
target_compile_definitions(cpp2rust_core PUBLIC "-DCLANG_C_COMPILER=\"${CMAKE_C_COMPILER}\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DCLANG_CXX_COMPILER=\"${CMAKE_CXX_COMPILER}\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DCLANG_RESOURCE_DIR=\"${LLVM_LIBRARY_DIR}/clang/${LLVM_VERSION_MAJOR}\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DCOMPAT_INCLUDE_DIR=\"${CMAKE_CURRENT_SOURCE_DIR}/compat\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DLIBRARY_INCLUDE_DIR=\"${CMAKE_CURRENT_SOURCE_DIR}/library\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DSTREAMS_INCLUDE_DIR=\"${CMAKE_CURRENT_SOURCE_DIR}/streams\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRULES_SRC_DIR=\"${PROJECT_SOURCE_DIR}/rules\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRULES_INDEX_DIR=\"${CMAKE_BINARY_DIR}/rules_index\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRULES_IR_DIR=\"${CMAKE_BINARY_DIR}/rules\"")
target_compile_definitions(cpp2rust_core PUBLIC "-DRUST_STABLE_VERSION=\"${RUST_STABLE_VERSION}\"")

if (APPLE)
  execute_process(
    COMMAND xcrun --show-sdk-path
    OUTPUT_VARIABLE MACOS_SDK_PATH
    OUTPUT_STRIP_TRAILING_WHITESPACE
  )
  target_compile_definitions(cpp2rust_core PUBLIC "-DMACOS_SDK_PATH=\"${MACOS_SDK_PATH}\"")
endif()

llvm_map_components_to_libnames(llvm_libs support)
target_link_libraries(cpp2rust_core PUBLIC ${llvm_libs})

add_clang_executable(cpp2rust PARTIAL_SOURCES_INTENDED cpp2rust.cpp)
target_link_libraries(cpp2rust PRIVATE cpp2rust_core)

add_clang_executable(cpp-rule-indexer PARTIAL_SOURCES_INTENDED
    rule_preprocessing/cpp_rule_indexer.cpp)
target_link_libraries(cpp-rule-indexer PRIVATE cpp2rust_core)
