use advent_of_code_2026::utils::fancy_microwave::FAButton;
use FAButton::*;

#[test]
fn parse_buttons_test() {
    for n in 0..=9 {
        assert_eq!(Ok(AddNumber(n)), FAButton::try_from(format!("[{n}]").as_str()));
        assert_eq!(Ok(MultiplyBy(n)), FAButton::try_from(format!("[*{n}]").as_str()));
        assert_eq!(Ok(DivideBy(n)), FAButton::try_from(format!("[/{n}]").as_str()));
    }

    for from in 0..=9 {
        for to in (0..=9).filter(|&to| to != from) {
            assert_eq!(
                Ok(ReplaceBy(from, to)),
                FAButton::try_from(format!("[{from}->{to}]").as_str())
            );
        }
    }

    assert_eq!(Ok(ToOctal), FAButton::try_from("[oct]"));
    assert_eq!(Ok(BackSpace), FAButton::try_from("[bksp]"));
}
