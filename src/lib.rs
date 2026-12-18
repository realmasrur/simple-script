#![no_std]

#[link(wasm_import_module = "bsn")]
extern "C" {
    fn get(key: i64) -> i64;
    fn set(key: i64, value: i64);
}

/// Adds `by` to the counter and returns the new total.
#[no_mangle]
pub extern "C" fn inc(by: i64) -> i64 {
    unsafe {
        let total = get(0) + by;
        set(0, total);
        total
    }
}

/// Returns the counter. Use "Read (free)" with any number.
#[no_mangle]
pub extern "C" fn count(_unused: i64) -> i64 {
    unsafe { get(0) }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
