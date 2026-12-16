#include "mfx/AudioEngineC.h"
#include "mfx/AudioEngine.h"

#include <algorithm>
#include <cmath>
#include <cstring>
#include <memory>
#include <new>

struct mfx_dj_engine {
    mfx::audio::AudioEngine implementation;
};

namespace {
bool validDeck(uint32_t deck) noexcept { return deck <= 1; }
mfx::audio::DeckId deckId(uint32_t deck) noexcept {
    return deck == 0 ? mfx::audio::DeckId::A : mfx::audio::DeckId::B;
}
void writeText(char* output, uint32_t capacity, const char* text) noexcept {
    if (output == nullptr || capacity == 0) return;
    const auto length = std::min<std::size_t>(std::strlen(text), capacity - 1);
    std::memcpy(output, text, length);
    output[length] = '\0';
}
mfx_dj_result validate(mfx_dj_engine* engine, uint32_t deck) noexcept {
    if (engine == nullptr) return MFX_DJ_INVALID_ARGUMENT;
    return validDeck(deck) ? MFX_DJ_OK : MFX_DJ_INVALID_ARGUMENT;
}
}

extern "C" {
uint32_t mfx_dj_audio_abi_version(void) { return MFX_DJ_AUDIO_ABI_VERSION; }

mfx_dj_engine* mfx_dj_engine_create(void) {
    try { return new mfx_dj_engine{}; }
    catch (...) { return nullptr; }
}

void mfx_dj_engine_destroy(mfx_dj_engine* engine) { delete engine; }

mfx_dj_result mfx_dj_engine_initialise(mfx_dj_engine* engine, char* error, uint32_t capacity) {
    if (!engine) return MFX_DJ_INVALID_ARGUMENT;
    try {
        if (engine->implementation.initialiseDefaultOutput()) {
            writeText(error, capacity, "");
            return MFX_DJ_OK;
        }
        writeText(error, capacity, "Unable to initialise the default audio output device.");
        return MFX_DJ_DEVICE_ERROR;
    } catch (...) {
        writeText(error, capacity, "Unexpected native error during audio initialisation.");
        return MFX_DJ_INTERNAL_ERROR;
    }
}

void mfx_dj_engine_shutdown(mfx_dj_engine* engine) {
    if (engine) engine->implementation.shutdown();
}

mfx_dj_result mfx_dj_engine_load_file(mfx_dj_engine* engine, uint32_t deck, const char* path, char* error, uint32_t capacity) {
    if (validate(engine, deck) != MFX_DJ_OK || path == nullptr || path[0] == '\0')
        return MFX_DJ_INVALID_ARGUMENT;
    try {
        juce::String message;
        const juce::File file(juce::String::fromUTF8(path));
        if (engine->implementation.loadFile(deckId(deck), file, message)) {
            writeText(error, capacity, "");
            return MFX_DJ_OK;
        }
        const auto utf8 = message.toStdString();
        writeText(error, capacity, utf8.c_str());
        return MFX_DJ_FILE_ERROR;
    } catch (...) {
        writeText(error, capacity, "Unexpected native error while loading audio.");
        return MFX_DJ_INTERNAL_ERROR;
    }
}

mfx_dj_result mfx_dj_engine_unload(mfx_dj_engine* e, uint32_t d) {
    if (validate(e,d) != MFX_DJ_OK) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.unload(deckId(d)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_play(mfx_dj_engine* e, uint32_t d) {
    if (validate(e,d) != MFX_DJ_OK) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.play(deckId(d)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_pause(mfx_dj_engine* e, uint32_t d) {
    if (validate(e,d) != MFX_DJ_OK) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.pause(deckId(d)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_stop(mfx_dj_engine* e, uint32_t d) {
    if (validate(e,d) != MFX_DJ_OK) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.stop(deckId(d)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_seek(mfx_dj_engine* e, uint32_t d, double seconds) {
    if (validate(e,d) != MFX_DJ_OK || !std::isfinite(seconds)) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.seek(deckId(d), std::max(0.0, seconds)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_set_deck_gain(mfx_dj_engine* e, uint32_t d, float gain) {
    if (validate(e,d) != MFX_DJ_OK || !std::isfinite(gain)) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.setDeckGain(deckId(d), std::clamp(gain, 0.0f, 1.0f)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_set_crossfader(mfx_dj_engine* e, float value) {
    if (!e || !std::isfinite(value)) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.setCrossfader(std::clamp(value, 0.0f, 1.0f)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_set_master_gain(mfx_dj_engine* e, float gain) {
    if (!e || !std::isfinite(gain)) return MFX_DJ_INVALID_ARGUMENT;
    e->implementation.setMasterGain(std::clamp(gain, 0.0f, 1.0f)); return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_get_status(mfx_dj_engine* e, mfx_dj_engine_status* out) {
    if (!e || !out || out->struct_size < sizeof(mfx_dj_engine_status)) return MFX_DJ_INVALID_ARGUMENT;
    const auto s = e->implementation.status();
    out->abi_version = MFX_DJ_AUDIO_ABI_VERSION;
    out->device_ready = s.deviceReady ? 1 : 0;
    out->loaded_a = s.loaded[0] ? 1 : 0; out->loaded_b = s.loaded[1] ? 1 : 0;
    out->playing_a = s.playing[0] ? 1 : 0; out->playing_b = s.playing[1] ? 1 : 0;
    out->duration_a_seconds = s.durationSeconds[0]; out->duration_b_seconds = s.durationSeconds[1];
    out->position_a_seconds = s.positionSeconds[0]; out->position_b_seconds = s.positionSeconds[1];
    return MFX_DJ_OK;
}
mfx_dj_result mfx_dj_engine_get_output_device_name(mfx_dj_engine* e, char* buffer, uint32_t capacity) {
    if (!e || !buffer || capacity == 0) return MFX_DJ_INVALID_ARGUMENT;
    const auto name = e->implementation.outputDeviceName().toStdString();
    writeText(buffer, capacity, name.c_str()); return MFX_DJ_OK;
}
}
