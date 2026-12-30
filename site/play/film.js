// Web encodes contain one access-unit delimiter per frame and no B frames.
// The Rust clock requests the latest frame. Keep only a few decoded frames
// in RAM and discard stale fetches when the player turns a page.
let current;
export function closeScene(id) {
  if (current?.id !== id) return;
  current.abort.abort();
  if (current.decoder && current.decoder.state !== 'closed') current.decoder.close();
  current = null;
}
export function scene(id) {
  if (current) closeScene(current.id);
  const shot = current = {id, abort:new AbortController(), queue:[], next:0, goal:0};
  load(shot).catch(error => stop(shot,error));
}
function stop(shot,error) {
  if (current !== shot) return;
  console.warn('Using story illustration', error);
  shot.failed = true;
}
async function load(shot) {
  const config = {codec:'avc1.640028', hardwareAcceleration:'prefer-software', optimizeForLatency:true};
  if (!window.VideoDecoder || !(await VideoDecoder.isConfigSupported(config)).supported)
    throw new Error('H.264 decoder unavailable');
  const file = String(shot.id + 1).padStart(2,'0');
  const response = await fetch('story/'+file+'.h264',{signal:shot.abort.signal});
  if (!response.ok) throw new Error(response.statusText);
  const bytes = new Uint8Array(await response.arrayBuffer());
  if (shot !== current) return;
  const offsets = [];
  for (let i=0;i+4<bytes.length;i++) {
    if (bytes[i]===0 && bytes[i+1]===0 && bytes[i+2]===0 && bytes[i+3]===1 && bytes[i+4]===9)
      offsets.push(i);
  }
  if (offsets.length !== 121) throw new Error('Incomplete story clip');
  offsets.push(bytes.length);
  shot.chunks = offsets.slice(0,-1).map((offset,i) => bytes.subarray(offset,offsets[i+1]));
  shot.decoder = new VideoDecoder({
    output(frame) { copy(shot,frame).catch(error=>stop(shot,error)); },
    error(error) { stop(shot,error); }
  });
  shot.decoder.configure(config);
  pump(shot);
}
async function copy(shot,frame) {
  try {
    if (shot !== current) return;
    const n = Math.round(frame.timestamp*24/1e6);
    if (n<shot.goal-1 && n<120) return;
    // WebCodecs returns Y, U, V consecutively. Our shader expects the two
    // half-width chroma planes side by side below the luma image.
    if (frame.format!=='I420' || frame.displayWidth!==1920 || frame.displayHeight!==1080)
      throw new Error('Unexpected video format');
    const data = new Uint8Array(1920*1620);
    const planes=await frame.copyTo(data);
    const uv=data.subarray(1920*1080);
    const chroma=uv.slice();
    for (let row=0;row<540;row++) {
      for (let i=0;i<2;i++) {
        const plane=planes[i+1];
        const offset=plane.offset-1920*1080+row*plane.stride;
        uv.set(chroma.subarray(offset,offset+960),row*1920+i*960);
      }
    }
    if (current===shot) shot.queue.push({n,data});
  } finally { frame.close(); }
}
function pump(shot) {
  while (shot.next<=shot.goal+4 && shot.next<121 && shot.decoder.decodeQueueSize<5) {
    const i=shot.next++;
    shot.decoder.decode(new EncodedVideoChunk({
      type:i===0?'key':'delta', timestamp:Math.round(i*1e6/24), data:shot.chunks[i]
    }));
    if(i===120) shot.decoder.flush().catch(error=>stop(shot,error));
  }
}
export function frame(goal) {
  if (!current || current.failed) return new Uint8Array();
  if (!current.decoder) return;
  current.goal = Math.min(goal,120);
  pump(current);
  let result;
  while (current.queue.length && current.queue[0].n<=current.goal)
    result=current.queue.shift().data;
  return result;
}
