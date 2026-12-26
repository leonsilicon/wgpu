//! A panic that Rust catches, one that reaches JavaScript, and a call after both.
use std::cell::Cell;
use std::panic::catch_unwind;

use wasm_bindgen::prelude::*;

thread_local!(static DROPPED: Cell<u32> = const { Cell::new(0) });

struct Counted;

impl Drop for Counted {
    fn drop(&mut self) {
        DROPPED.set(DROPPED.get() + 1);
    }
}

#[wasm_bindgen]
pub fn caught(index: usize) -> bool {
    catch_unwind(|| {
        let _counted = Counted;
        [1, 2, 3][index]
    })
    .is_err()
}

#[wasm_bindgen]
pub fn escapes() {
    let _counted = Counted;
    panic!("on purpose");
}

#[wasm_bindgen]
pub fn dropped() -> u32 {
    DROPPED.get()
}
