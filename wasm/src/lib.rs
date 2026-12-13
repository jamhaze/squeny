use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn compress_bytes(input: &[u8]) -> Result<Vec<u8>, JsValue> {
    squeny::compress(input)
        .map_err(|error| JsValue::from_str(&error.to_string()))
}

#[wasm_bindgen]
pub fn decompress_bytes(input: &[u8]) -> Result<Vec<u8>, JsValue> {
    squeny::decompress(input)
        .map_err(|error| JsValue::from_str(&error.to_string()))
}