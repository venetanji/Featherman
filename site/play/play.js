import {scene, frame, closeScene} from './film.js';
import { audio, play, register } from './sound.js';

const game = document.querySelector('#game');
const loading = document.querySelector('#loading');
const hatch = document.querySelector('#hatch');
const status = document.querySelector('#status');
const progress = document.querySelector('progress');
const tools = document.querySelector('#tools');
const expand = document.querySelector('#expand');
let timeout, failed = false;

// The intro begins with the page, while the browser prepares the renderer.
// Start the pack after it so even cached downloads begin with the egg.
async function showStudio() {
  const studio = document.querySelector('#studio');
  const intro = studio.getAnimations()[0];
  if (intro) {
    const skip = () => intro.finish();
    const key = e => {
      if (['Enter', 'Space', 'Escape'].includes(e.code)) skip();
    };
    studio.addEventListener('pointerdown', skip);
    addEventListener('keydown', key);
    await intro.finished;
    removeEventListener('keydown', key);
  }
  studio.remove();
}
const studioDone = showStudio();

function showProgress(fraction) {
  progress.value = fraction;
  // The 5 × 9 sheet holds poses 0–40. Only a complete download gets pose 40.
  const pose = Math.floor(fraction * 40);
  hatch.style.backgroundPosition = (pose % 5) * 25 + '% ' + Math.floor(pose / 5) * 12.5 + '%';
  const label = fraction === 1 ? 'Preparing the flock' : 'Loading Featherman';
  const text = label + ' · ' + Math.floor(fraction * 100) + '%';
  if (status.textContent !== text) status.textContent = text;
}

function controls() {
  tools.classList.remove('idle');
  clearTimeout(timeout);
  timeout = setTimeout(() => tools.classList.add('idle'), 2600);
}
if (!document.fullscreenEnabled) expand.style.display = 'none';
expand.onclick = async () => {
  game.focus();
  if (document.fullscreenElement) await document.exitFullscreen();
  else await document.documentElement.requestFullscreen();
};
game.addEventListener('pointerdown', () => game.focus());
game.addEventListener('pointermove', e => { if (e.clientY < 48) controls(); });
game.oncontextmenu = e => e.preventDefault();
function fail(error) {
  console.error(error);
  if (failed) return;
  failed = true;
  loading.hidden = false;
  progress.hidden = true;
  loading.querySelector('a').hidden = false;
  document.querySelector('#retry').hidden = useGL;
  status.textContent = 'The game couldn’t start. Reload the page or try a browser with WebGPU or WebGL 2 enabled.';
}
function ready() {
  if (failed) return;
  loading.hidden = true;
  game.focus();
  controls();
}
let useGL = new URLSearchParams(location.search).get('renderer')==='webgl';
globalThis.Featherman = {ready, fail, scene, frame, closeScene, audio, play, register, webgl:()=>useGL};
game.addEventListener('webglcontextlost',()=>fail('WebGL context lost'));
addEventListener('error', e => fail(e.error ?? e.message));
addEventListener('unhandledrejection', e => fail(e.reason));
try {
  const adapter = await navigator.gpu?.requestAdapter().catch(()=>null);
  useGL ||= !adapter || adapter.info?.isFallbackAdapter;
  const {default: init} = await import('./featherman.js');
  await studioDone;
  const response = await fetch('featherman.pack');
  if (!response.ok) throw new Error(response.statusText);
  const total = Number(loading.dataset.packBytes) || Number(response.headers.get('content-length'));
  let bytes = 0;
  showProgress(0);
  const input = response.body.pipeThrough(new TransformStream({
    transform(chunk, controller) {
      bytes += chunk.length;
      if (total) showProgress(Math.min(bytes / total, 1));
      else status.textContent = 'Loading Featherman · ' + (bytes / 1e6).toFixed(1) + ' MB';
      controller.enqueue(chunk);
    },
    flush() { showProgress(1); }
  }));
  await init({module_or_path: new Response(input.pipeThrough(new DecompressionStream('gzip')), {headers:{'Content-Type':'application/wasm'}})});
} catch (error) { fail(error); }
