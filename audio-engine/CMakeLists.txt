cmake_minimum_required(VERSION 3.22)
project(mfx_dj_audio_engine VERSION 0.1.0 LANGUAGES CXX)

include(FetchContent)

# Pin the framework release so clean builds resolve the same source revision.
FetchContent_Declare(
    JUCE
    GIT_REPOSITORY https://github.com/juce-framework/JUCE.git
    GIT_TAG 8.0.6
    GIT_SHALLOW TRUE
)
FetchContent_MakeAvailable(JUCE)

add_library(mfx_dj_audio_engine STATIC
    src/AudioEngine.cpp
)
add_library(MFXDJ::AudioEngine ALIAS mfx_dj_audio_engine)

target_include_directories(mfx_dj_audio_engine
    PUBLIC
        ${CMAKE_CURRENT_SOURCE_DIR}/include
)
target_compile_features(mfx_dj_audio_engine PUBLIC cxx_std_20)
target_link_libraries(mfx_dj_audio_engine
    PUBLIC
        juce::juce_audio_utils
        juce::juce_recommended_config_flags
        juce::juce_recommended_warning_flags
)
target_compile_definitions(mfx_dj_audio_engine
    PUBLIC
        JUCE_WEB_BROWSER=0
        JUCE_USE_CURL=0
)
