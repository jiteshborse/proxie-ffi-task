use proxie_ffi_task::*;

#[test]
fn integration() {
    assert_eq!(str_length("Proxie"), 6);
    assert_eq!(str_reverse("rust").unwrap(), "tsur");
    assert_eq!(to_uppercase("hello").unwrap(), "HELLO");
    assert_eq!(count_vowels("aeiouAEIOU"), 10);
}