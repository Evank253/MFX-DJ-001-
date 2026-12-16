cmake_minimum_required(VERSION 3.22)
project(mfx_dj_audio_engine VERSION 0.1.0 LANGUAGES CXX)

include(FetchContent)

FetchContent_Declare(
    JUCE
    GIT_REPOSITORY https://github.com/juce-framework/JUCE.git
    GIT_TAG 8.0.6
    GIT_SHALLOW TRUE
)
FetchContent_MakeAvailable(JUCE)

add_library(mfx_dj_audio_engine SHARED
    src/AudioEngine.cpp
    src/AudioEngineC.cpp
)
add_library(MFXDJ::AudioEngine ALIAS mfx_dj_audio_engine)

target_include_directories(mfx_dj_audio_engine PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/include)
target_compile_features(mfx_dj_audio_engine PUBLIC cxx_std_20)
target_compile_definitions(mfx_dj_audio_engine
    PRIVATE MFX_DJ_AUDIO_EXPORTS
    PUBLIC JUCE_WEB_BROWSER=0 JUCE_USE_CURL=0
)
target_link_libraries(mfx_dj_audio_engine PUBLIC
    juce::juce_audio_utils
    juce::juce_recommended_config_flags
    juce::juce_recommended_warning_flags
)
set_target_properties(mfx_dj_audio_engine PROPERTIES
    OUTPUT_NAME "mfx_dj_audio_engine"
    WINDOWS_EXPORT_ALL_SYMBOLS OFF
    CXX_VISIBILITY_PRESET hidden
    VISIBILITY_INLINES_HIDDEN YES
)

# Keep the DLL at a deterministic path for the Tauri resource bundler on
# multi-configuration generators such as Visual Studio.
set_target_properties(mfx_dj_audio_engine PROPERTIES
    RUNTIME_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}"
    RUNTIME_OUTPUT_DIRECTORY_DEBUG "${CMAKE_BINARY_DIR}"
    RUNTIME_OUTPUT_DIRECTORY_RELEASE "${CMAKE_BINARY_DIR}"
    RUNTIME_OUTPUT_DIRECTORY_RELWITHDEBINFO "${CMAKE_BINARY_DIR}"
    RUNTIME_OUTPUT_DIRECTORY_MINSIZEREL "${CMAKE_BINARY_DIR}"
    LIBRARY_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}"
    ARCHIVE_OUTPUT_DIRECTORY "${CMAKE_BINARY_DIR}"
)
