//! The Rust examples of the pages, as doc tests, and the JSON on the pages of the contracts.

#[cfg(doctest)]
mod pages {
    #[doc = include_str!("../../../../README.md")]
    struct Readme;
    #[doc = include_str!("../../../../docs/use-in-rust.md")]
    struct UseInRust;
    #[doc = include_str!("../../../../docs/contracts/lib/health.md")]
    struct LibHealth;
    #[doc = include_str!("../../../../docs/contracts/lib/http.md")]
    struct LibHttp;
}

#[cfg(test)]
mod json {
    use dizge_contracts_lib::{
        DataResponse, ErrorResponse, HealthReport, PagedResponse, ValidationFailure,
    };
    use serde_json::{Value, from_str, from_value, json};

    fn blocks(page: &str) -> impl Iterator<Item = &str> {
        let blocks = page.split("```json\n").skip(1);
        blocks.map(|block| block.split("```").next().expect("the JSON ends"))
    }

    #[test]
    fn the_page_of_health_shows_a_report() {
        let page = include_str!("../../../../docs/contracts/lib/health.md");
        let json = blocks(page).next().expect("the page has JSON");

        let report: HealthReport = from_str(json).expect("it is a report");

        assert_eq!(report.checks.len(), 2);
    }

    #[test]
    fn the_page_of_http_shows_each_answer() {
        let page = include_str!("../../../../docs/contracts/lib/http.md");
        let blocks: Vec<_> = blocks(page).collect();
        let [value, list, error, refused] = blocks[..] else {
            panic!("{} answers", blocks.len());
        };

        from_str::<DataResponse<Value>>(value).expect("it is one value");
        let list: PagedResponse<Value> = from_str(list).expect("it is a page");
        assert_eq!(list.page.total_pages, 3);
        from_str::<ErrorResponse>(error).expect("it is an error");
        let refused: ErrorResponse = from_str(refused).expect("it is an error");
        let failure: ValidationFailure =
            from_value(json!(refused.context)).expect("the context is a failure");
        assert_eq!(failure.field_errors.len(), 2);
    }
}
