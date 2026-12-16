#include "mfx/AudioEngine.h"

#include <algorithm>
#include <cmath>

namespace mfx::audio {
namespace {
float clampGain(float value) noexcept {
    return std::clamp(value, 0.0f, 1.0f);
}
}

AudioEngine::AudioEngine() {
    formatManager.registerBasicFormats();
    sourcePlayer.setSource(this);
}

AudioEngine::~AudioEngine() {
    shutdown();
    sourcePlayer.setSource(nullptr);
}

std::size_t AudioEngine::indexOf(DeckId deck) noexcept {
    return static_cast<std::size_t>(deck);
}

bool AudioEngine::initialiseDefaultOutput() {
    const auto error = deviceManager.initialise(0, 2, nullptr, true);
    if (error.isNotEmpty()) {
        deviceReady.store(false, std::memory_order_release);
        return false;
    }
    sourcePlayer.setSource(this);
    deviceManager.addAudioCallback(&sourcePlayer);
    deviceReady.store(true, std::memory_order_release);
    return true;
}

void AudioEngine::shutdown() {
    if (deviceReady.exchange(false, std::memory_order_acq_rel))
        deviceManager.removeAudioCallback(&sourcePlayer);

    for (auto& deck : decks) {
        deck.transport.stop();
        deck.transport.setSource(nullptr);
        deck.readerSource.reset();
    }
    deviceManager.closeAudioDevice();
}

bool AudioEngine::loadFile(DeckId deckId, const juce::File& file, juce::String& error) {
    if (!file.existsAsFile()) {
        error = "The selected audio file does not exist.";
        return false;
    }

    std::unique_ptr<juce::AudioFormatReader> reader(formatManager.createReaderFor(file));
    if (reader == nullptr) {
        error = "The file format could not be decoded by the registered JUCE formats.";
        return false;
    }

    auto& deck = decks[indexOf(deckId)];
    auto replacement = std::make_unique<juce::AudioFormatReaderSource>(reader.release(), true);
    deck.transport.stop();
    deck.transport.setSource(nullptr);
    deck.readerSource.reset();
    const auto sourceRate = replacement->getAudioFormatReader()->sampleRate;
    deck.transport.setSource(replacement.get(), 0, nullptr, sourceRate);
    deck.readerSource = std::move(replacement);
    error.clear();
    return true;
}

void AudioEngine::unload(DeckId deckId) {
    auto& deck = decks[indexOf(deckId)];
    deck.transport.stop();
    deck.transport.setSource(nullptr);
    deck.readerSource.reset();
}

void AudioEngine::play(DeckId deck) { decks[indexOf(deck)].transport.start(); }
void AudioEngine::pause(DeckId deck) { decks[indexOf(deck)].transport.stop(); }
void AudioEngine::stop(DeckId deck) {
    auto& transport = decks[indexOf(deck)].transport;
    transport.stop();
    transport.setPosition(0.0);
}
void AudioEngine::seek(DeckId deck, double seconds) {
    decks[indexOf(deck)].transport.setPosition(std::max(0.0, seconds));
}

void AudioEngine::setDeckGain(DeckId deck, float gain) noexcept {
    decks[indexOf(deck)].gain.store(clampGain(gain), std::memory_order_relaxed);
}
void AudioEngine::setCrossfader(float value) noexcept {
    crossfader.store(clampGain(value), std::memory_order_relaxed);
}
void AudioEngine::setMasterGain(float gain) noexcept {
    masterGain.store(clampGain(gain), std::memory_order_relaxed);
}

EngineStatus AudioEngine::status() const {
    EngineStatus result;
    result.deviceReady = deviceReady.load(std::memory_order_acquire);
    for (std::size_t i = 0; i < decks.size(); ++i) {
        const auto& deck = decks[i];
        result.loaded[i] = deck.readerSource != nullptr;
        result.playing[i] = deck.transport.isPlaying();
        result.durationSeconds[i] = deck.transport.getLengthInSeconds();
        result.positionSeconds[i] = deck.transport.getCurrentPosition();
    }
    if (const auto* device = deviceManager.getCurrentAudioDevice())
        result.deviceError = device->getLastError();
    return result;
}

juce::String AudioEngine::outputDeviceName() const {
    if (const auto* device = deviceManager.getCurrentAudioDevice())
        return device->getName();
    return {};
}

void AudioEngine::prepareToPlay(int expectedBlockSize, double sampleRate) {
    scratchA.setSize(2, expectedBlockSize, false, true, true);
    scratchB.setSize(2, expectedBlockSize, false, true, true);
    for (auto& deck : decks)
        deck.transport.prepareToPlay(expectedBlockSize, sampleRate);
}

void AudioEngine::releaseResources() {
    for (auto& deck : decks)
        deck.transport.releaseResources();
    scratchA.setSize(0, 0);
    scratchB.setSize(0, 0);
}

void AudioEngine::getNextAudioBlock(const juce::AudioSourceChannelInfo& info) {
    info.clearActiveBufferRegion();
    const int samples = info.numSamples;
    if (samples <= 0)
        return;

    // JUCE may request a larger block after a device change. Do not resize in
    // the callback; render silence until prepareToPlay supplies a new buffer.
    if (samples > scratchA.getNumSamples() || samples > scratchB.getNumSamples())
        return;

    scratchA.clear(0, 0, samples);
    scratchB.clear(0, 0, samples);
    juce::AudioSourceChannelInfo aInfo(&scratchA, 0, samples);
    juce::AudioSourceChannelInfo bInfo(&scratchB, 0, samples);
    decks[0].transport.getNextAudioBlock(aInfo);
    decks[1].transport.getNextAudioBlock(bInfo);

    const float x = crossfader.load(std::memory_order_relaxed);
    const float angle = x * juce::MathConstants<float>::halfPi;
    const float gainA = std::cos(angle) * decks[0].gain.load(std::memory_order_relaxed);
    const float gainB = std::sin(angle) * decks[1].gain.load(std::memory_order_relaxed);
    const float master = masterGain.load(std::memory_order_relaxed);

    const int outputChannels = info.buffer->getNumChannels();
    for (int channel = 0; channel < outputChannels; ++channel) {
        const int sourceChannel = channel % 2;
        auto* output = info.buffer->getWritePointer(channel, info.startSample);
        const auto* inputA = scratchA.getReadPointer(sourceChannel);
        const auto* inputB = scratchB.getReadPointer(sourceChannel);
        for (int sample = 0; sample < samples; ++sample)
            output[sample] = (inputA[sample] * gainA + inputB[sample] * gainB) * master;
    }
}

} // namespace mfx::audio
