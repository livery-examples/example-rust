use super::example_ffi_rs_checked_add;

#[test]
fn checked_add_handles_success_null_and_overflow() {
    let mut out = 0_i32;
    // SAFETY: `&raw mut out` is valid, aligned, and writable for one `i32`.
    assert_eq!(
        unsafe { example_ffi_rs_checked_add(20, 22, &raw mut out) },
        0
    );
    assert_eq!(out, 42);
    // SAFETY: Null pointer is explicitly handled and returns `-1`.
    assert_eq!(
        unsafe { example_ffi_rs_checked_add(1, 2, std::ptr::null_mut()) },
        -1
    );
    // SAFETY: `&raw mut out` is valid, aligned, and writable for one `i32`.
    assert_eq!(
        unsafe { example_ffi_rs_checked_add(i32::MAX, 1, &raw mut out) },
        -2
    );
}
