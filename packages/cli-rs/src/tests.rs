use super::{main, render_output};

#[test]
fn formats_joined_arguments() {
    assert_eq!(render_output(["123456789"]), "cbf43926 3421780262");
    assert_eq!(render_output(Vec::<&str>::new()), "00000000 0");
}

#[test]
fn invokes_main_entry() {
    main();
}
