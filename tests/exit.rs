use qualm::exit::ExitCode;

#[test]
fn an_empty_code_describes_success() {
    assert!(ExitCode::empty().is_empty());
    assert_eq!(i32::from(ExitCode::empty()), 0);
}

#[test]
fn each_flag_has_its_own_bit() {
    assert_eq!(i32::from(ExitCode::VIOLATIONS), 0x1);
    assert_eq!(i32::from(ExitCode::LLM_ERRORS), 0x2);
}

#[test]
fn combines_the_flags() {
    let code = ExitCode::VIOLATIONS | ExitCode::LLM_ERRORS;

    assert!(code.contains(ExitCode::VIOLATIONS));
    assert!(code.contains(ExitCode::LLM_ERRORS));
    assert_eq!(i32::from(code), 0x3);
}
