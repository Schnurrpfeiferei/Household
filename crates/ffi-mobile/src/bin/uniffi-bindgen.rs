//! Generates the Swift and Kotlin bindings. Built from this workspace so that
//! its version always matches the scaffolding.

fn main() {
    uniffi::uniffi_bindgen_main();
}
