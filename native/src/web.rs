// Browser host functions. Keep presentation, controls and the simulation in Rust.
use wasm_bindgen::prelude::*;
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn fail(message: &str);
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn ready();
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn register(index: usize, stereo: &[f32]);
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn audio(command: u32, music: bool, effects: bool) -> u32;
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn play(index: usize);
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn scene(index: usize);
    #[wasm_bindgen(js_namespace = Featherman,js_name=closeScene)]
    pub fn close_scene(index: usize);
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn frame(goal: u32) -> Option<Vec<u8>>;
    #[wasm_bindgen(js_namespace = Featherman)]
    pub fn webgl() -> bool;
}
