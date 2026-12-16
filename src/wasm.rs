// SPDX-License-Identifier: Apache-2.0

//! The JavaScript entry point. `parse` returns the same data as the Rust
//! [`crate::parse`], as a plain object with the same snake_case keys, and throws on a
//! parse error with `line`, `column` and `reason` set on the error. `npm/index.js`
//! wraps it and is the package's entry point.

use serde::Serialize;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = parse, skip_typescript)]
pub fn parse(source: &str) -> Result<JsValue, JsValue> {
    let serializer = serde_wasm_bindgen::Serializer::json_compatible();
    match crate::parse(source) {
        Ok(document) => document.serialize(&serializer).map_err(JsValue::from),
        Err(err) => {
            let error = js_sys_error(&err.to_string());
            set(&error, "line", err.line.into());
            set(&error, "column", err.column.into());
            set(&error, "reason", err.message.as_str().into());
            Err(error)
        }
    }
}

/// [`crate::MAX_SOURCE_BYTES`], for the wrapper to check the length of a string
/// before it is copied into the module.
#[wasm_bindgen(js_name = max_source_bytes)]
pub fn max_source_bytes() -> u32 {
    u32::try_from(crate::MAX_SOURCE_BYTES).unwrap_or(u32::MAX)
}

fn js_sys_error(message: &str) -> JsValue {
    JsError::new(message).into()
}

fn set(target: &JsValue, key: &str, value: JsValue) {
    // Setting a property on a fresh Error cannot fail.
    let _ = js_sys_reflect_set(target, &JsValue::from_str(key), &value);
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = Reflect, js_name = set, catch)]
    fn js_sys_reflect_set(
        target: &JsValue,
        key: &JsValue,
        value: &JsValue,
    ) -> Result<bool, JsValue>;
}
