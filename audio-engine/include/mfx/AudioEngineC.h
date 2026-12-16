#pragma once

#include <stdint.h>

#if defined(_WIN32)
  #if defined(MFX_DJ_AUDIO_EXPORTS)
    #define MFX_DJ_API __declspec(dllexport)
  #else
    #define MFX_DJ_API __declspec(dllimport)
  #endif
#else
  #define MFX_DJ_API __attribute__((visibility("default")))
#endif

#ifdef __cplusplus
extern "C" {
#endif

#define MFX_DJ_AUDIO_ABI_VERSION 1u

typedef struct mfx_dj_engine mfx_dj_engine;

typedef enum mfx_dj_result {
    MFX_DJ_OK = 0,
    MFX_DJ_INVALID_ARGUMENT = 1,
    MFX_DJ_DEVICE_ERROR = 2,
    MFX_DJ_FILE_ERROR = 3,
    MFX_DJ_INTERNAL_ERROR = 4
} mfx_dj_result;

typedef struct mfx_dj_engine_status {
    uint32_t struct_size;
    uint32_t abi_version;
    uint8_t device_ready;
    uint8_t loaded_a;
    uint8_t loaded_b;
    uint8_t playing_a;
    uint8_t playing_b;
    double duration_a_seconds;
    double duration_b_seconds;
    double position_a_seconds;
    double position_b_seconds;
} mfx_dj_engine_status;

MFX_DJ_API uint32_t mfx_dj_audio_abi_version(void);
MFX_DJ_API mfx_dj_engine* mfx_dj_engine_create(void);
MFX_DJ_API void mfx_dj_engine_destroy(mfx_dj_engine* engine);
MFX_DJ_API mfx_dj_result mfx_dj_engine_initialise(mfx_dj_engine* engine, char* error, uint32_t error_capacity);
MFX_DJ_API void mfx_dj_engine_shutdown(mfx_dj_engine* engine);
MFX_DJ_API mfx_dj_result mfx_dj_engine_load_file(mfx_dj_engine* engine, uint32_t deck, const char* utf8_path, char* error, uint32_t error_capacity);
MFX_DJ_API mfx_dj_result mfx_dj_engine_unload(mfx_dj_engine* engine, uint32_t deck);
MFX_DJ_API mfx_dj_result mfx_dj_engine_play(mfx_dj_engine* engine, uint32_t deck);
MFX_DJ_API mfx_dj_result mfx_dj_engine_pause(mfx_dj_engine* engine, uint32_t deck);
MFX_DJ_API mfx_dj_result mfx_dj_engine_stop(mfx_dj_engine* engine, uint32_t deck);
MFX_DJ_API mfx_dj_result mfx_dj_engine_seek(mfx_dj_engine* engine, uint32_t deck, double seconds);
MFX_DJ_API mfx_dj_result mfx_dj_engine_set_deck_gain(mfx_dj_engine* engine, uint32_t deck, float gain);
MFX_DJ_API mfx_dj_result mfx_dj_engine_set_crossfader(mfx_dj_engine* engine, float value);
MFX_DJ_API mfx_dj_result mfx_dj_engine_set_master_gain(mfx_dj_engine* engine, float gain);
MFX_DJ_API mfx_dj_result mfx_dj_engine_get_status(mfx_dj_engine* engine, mfx_dj_engine_status* status);
MFX_DJ_API mfx_dj_result mfx_dj_engine_get_output_device_name(mfx_dj_engine* engine, char* buffer, uint32_t capacity);

#ifdef __cplusplus
}
#endif
