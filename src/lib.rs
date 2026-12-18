#![no_std]

#[link(wasm_import_module = "bsn")]
extern "C" {
    fn get(key: i64) -> i64;
    fn set(key: i64, value: i64);
    fn caller() -> i64;
}

const TOTAL: i64 = 1;

/// Say gm. Returns how many times this wallet has said it.
/// Call it with any number of 1 or more.
#[no_mangle]
pub extern "C" fn gm(_unused: i64) -> i64 {
    unsafe {
        let me = caller();
        let mine = get(me) + 1;
        set(me, mine);
        set(TOTAL, get(TOTAL) + 1);
        mine
    }
}

/// Total gms from everyone. Use "Read (free)" with any number.
#[no_mangle]
pub extern "C" fn total(_unused: i64) -> i64 {
    unsafe { get(TOTAL) }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo) -> ! {
    core::arch::wasm32::unreachable()
}
