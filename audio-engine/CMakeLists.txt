cmake_minimum_required(VERSION 3.22)
project(mfx_dj_audio_engine VERSION 0.1.0 LANGUAGES CXX)

# JUCE is intentionally not fetched until the native engine implementation is
# introduced and its dependency/version policy is pinned.
add_library(mfx_dj_audio_engine INTERFACE)
target_compile_features(mfx_dj_audio_engine INTERFACE cxx_std_20)
