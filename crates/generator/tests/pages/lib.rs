//! The Rust examples of the pages, as doc tests, and the JSON on the pages of the contracts.

#[cfg(doctest)]
mod pages {
    #[doc = include_str!("../../../../README.md")]
    struct Readme;
    #[doc = include_str!("../../../../docs/use-in-rust.md")]
    struct UseInRust;
    #[doc = include_str!("../../../../docs/contracts/lib/health.md")]
    struct LibHealth;
}

#[cfg(test)]
mod json {
    use dizge_contracts_lib::HealthReport;

    #[test]
    fn the_page_of_health_shows_a_report() {
        let page = include_str!("../../../../docs/contracts/lib/health.md");
        let (_, json) = page.split_once("```json\n").expect("the page has JSON");
        let (json, _) = json.split_once("```").expect("the JSON ends");

        let report: HealthReport = serde_json::from_str(json).expect("it is a report");

        assert_eq!(report.checks.len(), 2);
    }
}
