use wasm_bindgen::prelude::*;

#[wasm_bindgen]
pub fn videos_json(category: &str, query: &str) -> String {
    seckoohtv_core::videos_json(category, query)
}

#[wasm_bindgen]
pub fn watchlist_summary_json(ids_csv: &str) -> String {
    seckoohtv_core::watchlist_summary_json(ids_csv)
}

#[wasm_bindgen]
pub fn alt_challenge(seed: u32) -> String {
    seckoohtv_core::alt_challenge(seed).to_string()
}

#[wasm_bindgen]
pub fn channel_meta_json() -> String {
    seckoohtv_core::channel_meta_json()
}

#[wasm_bindgen]
pub fn channel_url() -> String {
    seckoohtv_core::CHANNEL_URL.to_string()
}
