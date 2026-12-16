import { useCallback, useEffect, useState } from "react";
import { invoke, isTauri } from "@tauri-apps/api/core";
import { open } from "@tauri-apps/plugin-dialog";

type DeckId = 0 | 1;
type DeckStatus = { loaded: boolean; playing: boolean; duration: number; position: number };
type EngineStatus = { connected: boolean; device_ready: boolean; deck_a: DeckStatus; deck_b: DeckStatus; output_device: string };
const emptyDeck: DeckStatus = { loaded: false, playing: false, duration: 0, position: 0 };

function formatTime(seconds: number) {
  if (!Number.isFinite(seconds) || seconds < 0) return "00:00";
  const minutes = Math.floor(seconds / 60);
  const remainder = Math.floor(seconds % 60);
  return `${String(minutes).padStart(2, "0")}:${String(remainder).padStart(2, "0")}`;
}

function Deck({ name, id, status, onRefresh, onError }: {
  name: "A" | "B"; id: DeckId; status: DeckStatus; desktop: boolean;
  onRefresh: () => Promise<void>; onError: (message: string) => void;
}) {
  const [gain, setGain] = useState(80);
  const [trackName, setTrackName] = useState("No track loaded");
  const [busy, setBusy] = useState(false);

  const run = async (action: () => Promise<void>) => {
    setBusy(true);
    try { await action(); await onRefresh(); }
    catch (error) { onError(String(error)); }
    finally { setBusy(false); }
  };
  const load = async () => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Audio", extensions: ["wav", "aiff", "aif", "flac", "mp3", "ogg"] }]
    });
    if (typeof selected !== "string") return;
    await run(async () => {
      await invoke("audio_load_file", { deck: id, path: selected });
      setTrackName(selected.split(/[\\/]/).pop() ?? selected);
    });
  };
  const transport = (action: "play" | "pause" | "stop") =>
    run(() => invoke("audio_transport", { action, deck: id }));
  const duration = status.duration || 0;
  const position = Math.min(status.position || 0, duration);

  return (
    <section className="deck panel">
      <div className="deck-heading">
        <span className="eyebrow">PLAYER {name}</span>
        <span className={status.playing ? "status live" : "status"}>{status.playing ? "PLAYING" : status.loaded ? "READY" : "EMPTY"}</span>
      </div>
      <div className="track-title">{trackName}</div>
      <div className="waveform" aria-label="Waveform analysis pending">
        {Array.from({ length: 72 }, (_, i) => <i key={i} style={{ height: `${16 + ((i * 17 + (name === "A" ? 9 : 23)) % 75)}%` }} />)}
      </div>
      <div className="time-row"><span>{formatTime(position)}</span><span>{formatTime(duration)}</span></div>
      <input aria-label={`Deck ${name} position`} type="range" min="0" max={Math.max(duration, 0.01)} step="0.05"
        value={position} disabled={!status.loaded || busy}
        onChange={(e) => void run(() => invoke("audio_seek", { deck: id, seconds: Number(e.target.value) }))} />
      <div className="transport">
        <button className="primary" disabled={!status.loaded || busy} onClick={() => void transport(status.playing ? "pause" : "play")}>{status.playing ? "PAUSE" : "PLAY"}</button>
        <button disabled={!status.loaded || busy} onClick={() => void transport("stop")}>CUE / STOP</button>
        <button disabled={!desktop || busy} onClick={() => void run(load)}>LOAD TRACK</button>
      </div>
      <label className="control-label">CHANNEL GAIN <strong>{gain}%</strong></label>
      <input aria-label={`Deck ${name} gain`} type="range" min="0" max="100" value={gain}
        onChange={(e) => {
          const value = Number(e.target.value); setGain(value);
          void invoke("audio_set_deck_gain", { deck: id, gain: value / 100 }).catch((error) => onError(String(error)));
        }} />
    </section>
  );
}

export default function App() {
  const [status, setStatus] = useState<EngineStatus>({
    connected: false, device_ready: false, deck_a: emptyDeck, deck_b: emptyDeck, output_device: ""
  });
  const [crossfade, setCrossfade] = useState(50);
  const [master, setMaster] = useState(85);
  const [error, setError] = useState("");
  const desktop = isTauri();

  const refresh = useCallback(async () => {
    const next = await invoke<EngineStatus>("audio_status");
    setStatus(next);
  }, []);

  useEffect(() => {
    if (!desktop) return;
    let active = true;
    invoke<EngineStatus>("audio_initialise")
      .then((next) => { if (active) { setStatus(next); setError(""); } })
      .catch((reason) => { if (active) setError(String(reason)); });
    const timer = window.setInterval(() => {
      if (active) void refresh().catch((reason) => setError(String(reason)));
    }, 350);
    return () => { active = false; window.clearInterval(timer); };
  }, [desktop, refresh]);

  const setMixer = async (command: string, value: number) => {
    try { await invoke(command, { value: value / 100 }); }
    catch (reason) { setError(String(reason)); }
  };

  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand"><span className="brand-mark">M</span><div><b>MFX<span>-DJ</span></b><small>PERFORMANCE STUDIO · 0.1</small></div></div>
        <div className="top-actions">
          <span className="engine-state"><i /> {status.device_ready ? `AUDIO READY · ${status.output_device || "OUTPUT"}` : desktop ? "ENGINE NOT READY" : "BROWSER PREVIEW"}</span>
          <button disabled>NEW SESSION</button><button disabled>SAVE SESSION</button>
        </div>
      </header>
      <section className="workspace">
        <div className="section-title"><div><span className="eyebrow">LIVE PERFORMANCE</span><h1>Two-deck workspace</h1></div><span className="build-tag">NATIVE BRIDGE · ABI 1</span></div>
        {error && <div role="alert" className="engine-error">{error}</div>}
        {!desktop && <div className="engine-error">Open the installed desktop app to access native audio. Browser preview does not provide audio playback.</div>}
        <div className="decks">
          <Deck name="A" id={0} status={status.deck_a} desktop={desktop} onRefresh={refresh} onError={setError} />
          <Deck name="B" id={1} status={status.deck_b} desktop={desktop} onRefresh={refresh} onError={setError} />
        </div>
        <section className="mixer panel">
          <div className="mixer-title"><div><span className="eyebrow">MASTER SECTION</span><h2>Central mixer</h2></div><span className="muted">{status.device_ready ? "OUTPUT CONNECTED" : "OUTPUT OFFLINE"}</span></div>
          <div className="mixer-controls">
            <div className="meter-block"><label>DECK A</label><div className="meter"><i /></div></div>
            <div className="crossfader"><label>CROSSFADER <strong>{crossfade}%</strong></label>
              <input aria-label="Crossfader" type="range" min="0" max="100" value={crossfade} disabled={!status.device_ready}
                onChange={(e) => { const v = Number(e.target.value); setCrossfade(v); void setMixer("audio_set_crossfader", v); }} />
              <div className="ends"><span>A</span><span>CENTER</span><span>B</span></div>
            </div>
            <div className="meter-block"><label>DECK B</label><div className="meter"><i /></div></div>
            <div className="master-control"><label>MASTER <strong>{master}%</strong></label>
              <input aria-label="Master volume" type="range" min="0" max="100" value={master} disabled={!status.device_ready}
                onChange={(e) => { const v = Number(e.target.value); setMaster(v); void setMixer("audio_set_master_gain", v); }} />
            </div>
          </div>
        </section>
        <footer>Native transport and mixer commands are wired through Tauri. Build and real-device audio verification are still pending.</footer>
      </section>
    </main>
  );
}
