// The native mixer produces the same cue bank and transport commands.
// Web Audio handles device resampling, playback and metering in the browser.
let ctx, meter, bands, effectsOn = true;
const bank = [], voices = new Set(), tracks = new Map();
export function register(index, data) {
  const pcm = new AudioBuffer({length:data.length/2, sampleRate:44100, numberOfChannels:2});
  for (let c=0;c<2;c++) {
    const channel=pcm.getChannelData(c);
    for (let i=0;i<channel.length;i++) channel[i]=data[2*i+c];
  }
  bank[index]=pcm;
}
function unlock() {
  if (!window.AudioContext) return;
  if (!ctx) {
    ctx = new AudioContext();
    meter = ctx.createAnalyser();
    meter.fftSize = 512;
    bands = new Uint8Array(meter.frequencyBinCount);
    meter.connect(ctx.destination);
  }
  if (ctx.state !== 'running') ctx.resume().catch(()=>{});
}
for (const type of ['keydown','pointerdown','touchend']) addEventListener(type,unlock,{capture:true});
document.addEventListener('visibilitychange',()=>{
  if (!ctx) return;
  if (document.hidden) ctx.suspend().catch(()=>{});
  else unlock();
});
export function play(i) {
  if (!ctx || !effectsOn || !bank[i]) return;
  if (i>=10) for (const v of voices) if (v.warning) v.stop();
  if (voices.size>=16) return;
  const source=ctx.createBufferSource(), gain=ctx.createGain();
  source.buffer=bank[i];
  source.warning=i===10 || i===11;
  gain.gain.value=i===5 ? .14 : .55;
  source.connect(gain).connect(ctx.destination);
  source.onended=()=>voices.delete(source);
  voices.add(source);
  source.start();
}
const names=['northbound','moonrise','homeward','crossing','foley'];
function track(i) {
  if (tracks.has(i)) return tracks.get(i);
  const gain=ctx.createGain();
  gain.gain.value=0;
  gain.connect(i<3 ? meter : ctx.destination);
  const t={gain, cursor:0};
  tracks.set(i,t);
  fetch(names[i]+'.mp3').then(r=>r.arrayBuffer()).then(data=>ctx.decodeAudioData(data))
    .then(buffer=>t.buffer=buffer).catch(console.warn);
  return t;
}
function stop(t) {
  if (!t.source) return;
  t.cursor=(ctx.currentTime-t.started)%t.buffer.duration;
  t.gain.gain.setTargetAtTime(0,ctx.currentTime,.035);
  t.source.stop(ctx.currentTime+.18);
  t.source=null;
  t.level=0;
}
function sync(i, level, pos, slot) {
  if (!level) { if (tracks.has(i)) stop(tracks.get(i)); return; }
  const t=track(i);
  if (!t.buffer) return;
  const now=ctx.currentTime;
  const at=pos ?? t.cursor;
  // The score runs on the audio clock. Only Foley seeks or stops at cuts.
  // While a new clip downloads, Rust still reports the last presented
  // frame. Do not keep seeking back to that same fraction of a second.
  if (i===4 && t.lastFrame!==pos) {
    if (t.source && (slot!==t.slot || Math.abs(now-t.started-at)>.2)) stop(t);
    t.lastFrame=pos;
  }
  if (!t.source) {
    const s=ctx.createBufferSource();
    s.buffer=t.buffer;
    s.loop=i!==4;
    s.connect(t.gain);
    t.source=s;
    t.started=now-at;
    t.slot=slot;
    s.start(now,at);
    if (!s.loop) s.stop(now+(slot+1)*5.6-at);
  }
  if (t.level!==level) {
    t.level=level;
    t.gain.gain.setTargetAtTime(level,now,.06);
  }
}
export function audio(route,music,effects) {
  if (!ctx || ctx.state!=='running') return 0;
  if (effectsOn && !effects) for (const v of voices) v.stop();
  effectsOn=effects;
  const danger=[...voices].some(v=>v.warning);
  for(let i=0;i<3;i++) sync(i,music && route===i ? (danger ? .155 : .24) : 0);
  const pos=(route-4)/1000, slot=Math.floor((route-4)/5600);
  const fade=route<4 || route%5600===3 ? 0 : Math.max(0,Math.min(1,((slot+1)*5.6-pos)/.28));
  sync(3,music && route>=4 ? .32 : 0,pos);
  sync(4,effects ? .65*fade : 0,pos,slot);
  if (!music || route>=3) return 0;
  meter.getByteFrequencyData(bands);
  return ((bands[1]*257) | (Math.max(...bands.subarray(30,80))*257<<16))>>>0;
}
