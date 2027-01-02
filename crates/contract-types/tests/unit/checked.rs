//! One function checks the values of every package.

use dizge_contract_types::Checked;
use dizge_contracts_lib::PageInfo;
use dizge_contracts_sample_images::RenameImageRequest;

/// Stands for a library that passes a request on, whatever it is.
fn ask<T: Checked>(request: T) -> Result<T, String> {
    request.check()?;
    Ok(request)
}

fn page(number: i64) -> PageInfo {
    PageInfo {
        number,
        size: 2,
        total: 5,
        total_pages: 3,
    }
}

const PROBLEM: &str = "/number: TOO_SMALL: may not be less than 1";

#[test]
fn one_function_takes_the_types_of_every_package() {
    let rename = RenameImageRequest {
        name: "beach".to_owned(),
        note: None,
    };

    assert_eq!(ask(rename.clone()), Ok(rename));
    assert_eq!(ask(page(1)), Ok(page(1)));
    assert_eq!(ask(page(0)), Err(PROBLEM.to_owned()));
}

#[test]
fn what_is_around_a_value_lets_it_be_checked() {
    assert_eq!(ask(Some(page(0))), Err(PROBLEM.to_owned()));
    assert_eq!(ask(Box::new(page(0))), Err(PROBLEM.to_owned()));
    assert_eq!(ask(&page(0)), Err(PROBLEM.to_owned()));
    assert_eq!(ask(None::<PageInfo>), Ok(None));
    assert_eq!(ask(Vec::<PageInfo>::new()), Ok(vec![]));
}

#[test]
fn a_mistake_in_a_list_has_the_place_of_its_entry() {
    let wrong = PageInfo { size: 0, ..page(0) };
    let pages = vec![page(1), wrong, page(2), page(0)];

    assert_eq!(
        pages.check(),
        Err([
            "/1/number: TOO_SMALL: may not be less than 1",
            "/1/size: TOO_SMALL: may not be less than 1",
            "/3/number: TOO_SMALL: may not be less than 1",
        ]
        .join("\n"))
    );
}

/// A service can use its own type in the place of a `T`.
#[test]
fn a_type_outside_of_a_contract_may_have_rules_too() {
    struct Even(i64);

    impl Checked for Even {
        fn check(&self) -> Result<(), String> {
            if self.0 % 2 == 0 {
                return Ok(());
            }
            Err(": NOT_VALID: has to be even".to_owned())
        }
    }

    assert_eq!(
        vec![Even(2), Even(3)].check(),
        Err("/1: NOT_VALID: has to be even".to_owned())
    );
}
