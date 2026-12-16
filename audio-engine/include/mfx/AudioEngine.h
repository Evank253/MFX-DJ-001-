#pragma once

#include <juce_audio_utils/juce_audio_utils.h>

#include <array>
#include <memory>

namespace mfx::audio {

enum class DeckId : unsigned char { A = 0, B = 1 };

struct EngineStatus {
    bool deviceReady = false;
    std::array<bool, 2> loaded { false, false };
    std::array<bool, 2> playing { false, false };
    std::array<double, 2> durationSeconds { 0.0, 0.0 };
    std::array<double, 2> positionSeconds { 0.0, 0.0 };
    juce::String deviceError;
};

// First native playback milestone. File decoding and all file access happen
// on the caller/control thread; the audio callback only reads prepared sources
// and atomic mixer parameters.
class AudioEngine final : private juce::AudioSource {
public:
    AudioEngine();
    ~AudioEngine() override;

    AudioEngine(const AudioEngine&) = delete;
    AudioEngine& operator=(const AudioEngine&) = delete;

    bool initialiseDefaultOutput();
    void shutdown();
    bool loadFile(DeckId deck, const juce::File& file, juce::String& error);
    void unload(DeckId deck);
    void play(DeckId deck);
    void pause(DeckId deck);
    void stop(DeckId deck);
    void seek(DeckId deck, double seconds);

    void setDeckGain(DeckId deck, float gain) noexcept;
    void setCrossfader(float value) noexcept; // 0 = A, 0.5 = centre, 1 = B
    void setMasterGain(float gain) noexcept;

    EngineStatus status() const;
    juce::String outputDeviceName() const;

private:
    struct Deck {
        juce::AudioTransportSource transport;
        std::unique_ptr<juce::AudioFormatReaderSource> readerSource;
        std::atomic<float> gain { 0.8f };
    };

    static std::size_t indexOf(DeckId deck) noexcept;
    void prepareToPlay(int expectedBlockSize, double sampleRate) override;
    void releaseResources() override;
    void getNextAudioBlock(const juce::AudioSourceChannelInfo& info) override;

    juce::AudioDeviceManager deviceManager;
    juce::AudioSourcePlayer sourcePlayer;
    juce::AudioFormatManager formatManager;
    std::array<Deck, 2> decks;
    juce::AudioBuffer<float> scratchA;
    juce::AudioBuffer<float> scratchB;
    std::atomic<float> crossfader { 0.5f };
    std::atomic<float> masterGain { 0.85f };
    std::atomic<bool> deviceReady { false };
};

} // namespace mfx::audio
