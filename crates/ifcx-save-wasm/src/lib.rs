//! [`ifcx_save`] for a tool in TypeScript. Text goes in and text comes out, so the opened file never goes through
//! `JSON.parse`, which loses digits. `ifcx-save.mjs` is the other side.

/// The first text is the name of the function, the others are what it takes.
pub fn call(texts: &[&str]) -> Result<String, String> {
    let json =
        |name: &str, text: &str| serde_json::from_str(text).map_err(|e| format!("{name}: {e}"));
    match texts {
        ["save", opened, base, ours] => {
            ifcx_save::save(opened, &json("base", base)?, &json("ours", ours)?)
        }
        ["save_copy", opened, base, ours] => {
            ifcx_save::save_copy(opened, &json("base", base)?, &json("ours", ours)?)
        }
        ["save_onto", current, opened, base, ours, separate] => {
            let separate: Vec<&str> =
                serde_json::from_str(separate).map_err(|e| format!("separate: {e}"))?;
            let (base, ours) = (json("base", base)?, json("ours", ours)?);
            ifcx_save::save_onto(current, opened, &base, &ours, &separate)
        }
        _ => return Err("There are save, save_copy and save_onto.".into()),
    }
    .map_err(|e| e.to_string())
}

/// Memory for `len` bytes; give it back with [`ifcx_save_free`].
#[no_mangle]
pub extern "C" fn ifcx_save_alloc(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `pointer` and `len` are those of a block from [`ifcx_save_alloc`] or [`ifcx_save_call`], not freed before.
#[no_mangle]
pub unsafe extern "C" fn ifcx_save_free(pointer: *mut u8, len: usize) {
    drop(Box::from_raw(std::ptr::slice_from_raw_parts_mut(
        pointer, len,
    )));
}

/// Every text at `pointer` is its length in four bytes (little endian) and then the text in UTF-8. The answer is a new
/// block of `4 + length` bytes: the length, one byte that is 1 for an error, and the text; the length counts that byte.
///
/// # Safety
/// `pointer` points at `len` bytes that the caller wrote.
#[no_mangle]
pub unsafe extern "C" fn ifcx_save_call(pointer: *const u8, len: usize) -> *mut u8 {
    let mut rest = std::slice::from_raw_parts(pointer, len);
    let mut texts = Vec::new();
    let mut answer = Ok(String::new());
    while let Some((size, after)) = rest.split_first_chunk::<4>() {
        let Some((text, after)) = after.split_at_checked(u32::from_le_bytes(*size) as usize) else {
            break;
        };
        match std::str::from_utf8(text) {
            Ok(text) => texts.push(text),
            Err(e) => answer = Err(e.to_string()),
        }
        rest = after;
    }
    let answer = answer.and_then(|_| call(&texts));
    let (error, text) = match &answer {
        Ok(text) => (0, text),
        Err(text) => (1, text),
    };
    let mut block = Vec::with_capacity(5 + text.len());
    block.extend((text.len() as u32 + 1).to_le_bytes());
    block.push(error);
    block.extend(text.as_bytes());
    Box::into_raw(block.into_boxed_slice()).cast()
}
