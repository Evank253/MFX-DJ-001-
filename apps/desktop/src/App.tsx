import { useState } from "react";

type DeckName = "A" | "B";

function Deck({ name }: { name: DeckName }) {
  const [track, setTrack] = useState("No track loaded");
  const [playing, setPlaying] = useState(false);
  const [gain, setGain] = useState(80);
  const [position, setPosition] = useState(0);

  return (
    <section className="deck panel">
      <div className="deck-heading">
        <span className="eyebrow">PLAYER {name}</span>
        <span className={playing ? "status live" : "status"}>{playing ? "PLAYING" : "STOPPED"}</span>
      </div>
      <div className="track-title">{track}</div>
      <div className="waveform" aria-label="Waveform placeholder">
        {Array.from({ length: 72 }, (_, i) => (
          <i key={i} style={{ height: `${16 + ((i * 17 + (name === "A" ? 9 : 23)) % 75)}%` }} />
        ))}
      </div>
      <div className="time-row"><span>00:00.0</span><span>--:--.-</span></div>
      <input aria-label={`Deck ${name} position`} type="range" min="0" max="100" value={position} onChange={(e) => setPosition(Number(e.target.value))} />
      <div className="transport">
        <button className="primary" onClick={() => setPlaying(!playing)}>{playing ? "PAUSE" : "PLAY"}</button>
        <button onClick={() => { setPlaying(false); setPosition(0); }}>CUE / STOP</button>
        <button onClick={() => setTrack("Audio import — engine connection pending")}>LOAD TRACK</button>
      </div>
      <label className="control-label">CHANNEL GAIN <strong>{gain}%</strong></label>
      <input aria-label={`Deck ${name} gain`} type="range" min="0" max="100" value={gain} onChange={(e) => setGain(Number(e.target.value))} />
    </section>
  );
}

export default function App() {
  const [crossfade, setCrossfade] = useState(50);
  const [master, setMaster] = useState(85);

  return (
    <main className="app-shell">
      <header className="topbar">
        <div className="brand"><span className="brand-mark">M</span><div><b>MFX<span>-DJ</span></b><small>PERFORMANCE STUDIO · 0.1</small></div></div>
        <div className="top-actions"><span className="engine-state"><i /> ENGINE NOT CONNECTED</span><button>NEW SESSION</button><button>SAVE SESSION</button></div>
      </header>
      <section className="workspace">
        <div className="section-title"><div><span className="eyebrow">LIVE PERFORMANCE</span><h1>Two-deck workspace</h1></div><span className="build-tag">FOUNDATION BUILD</span></div>
        <div className="decks"><Deck name="A" /><Deck name="B" /></div>
        <section className="mixer panel">
          <div className="mixer-title"><div><span className="eyebrow">MASTER SECTION</span><h2>Central mixer</h2></div><span className="muted">AUDIO ROUTING PENDING</span></div>
          <div className="mixer-controls">
            <div className="meter-block"><label>DECK A</label><div className="meter"><i /></div></div>
            <div className="crossfader"><label>CROSSFADER <strong>{crossfade}%</strong></label><input aria-label="Crossfader" type="range" min="0" max="100" value={crossfade} onChange={(e) => setCrossfade(Number(e.target.value))} /><div className="ends"><span>A</span><span>CENTER</span><span>B</span></div></div>
            <div className="meter-block"><label>DECK B</label><div className="meter"><i /></div></div>
            <div className="master-control"><label>MASTER <strong>{master}%</strong></label><input aria-label="Master volume" type="range" min="0" max="100" value={master} onChange={(e) => setMaster(Number(e.target.value))} /></div>
          </div>
        </section>
        <footer>Audio controls are currently UI-only. Native playback and the Tauri bridge are the next implementation stage.</footer>
      </section>
    </main>
  );
}
