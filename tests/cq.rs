use std::path::PathBuf;

use ontoreport::cq::{iris_named, parse_question};
use ontoreport::report::{Report, Section};

fn run() -> Report {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cq");
    let index = ontoreport::load(&dir).expect("fixture loads");
    // The test data is read for the queries only: its individuals are not terms of the ontology.
    assert_eq!(index.ontologies.len(), 1);
    ontoreport::report(&index)
}

fn section<'a>(r: &'a Report, id: &str) -> &'a Section {
    r.sections.iter().find(|s| s.id == id).expect("section")
}

fn metric(s: &Section, name: &str) -> serde_json::Value {
    s.metrics
        .iter()
        .find(|m| m.name == name)
        .unwrap_or_else(|| panic!("metric {name}"))
        .value
        .clone()
}

fn found(s: &Section, check: &str) -> Vec<String> {
    s.findings
        .iter()
        .filter(|f| f.check == check)
        .map(|f| f.element.clone())
        .collect()
}

#[test]
fn each_question_is_run_and_classified() {
    let r = run();
    let s = section(&r, "requirements");
    assert!(s.ran);
    assert_eq!(metric(s, "competency questions"), 5);
    assert_eq!(metric(s, "answered"), 1);
    assert_eq!(metric(s, "not answered: no result"), 1);
    assert_eq!(
        metric(s, "not answered: property with several domains or ranges"),
        1
    );
    assert_eq!(metric(s, "without a query"), 1);
    assert_eq!(metric(s, "queries that could not be run"), 1);
    assert_eq!(found(s, "question not answered"), vec!["CQ02", "CQ04"]);
    assert_eq!(found(s, "question without a query"), vec!["CQ03"]);
    assert_eq!(found(s, "query could not be run"), vec!["CQ05"]);
    let cq02 = s.findings.iter().find(|f| f.element == "CQ02").unwrap();
    assert!(cq02.detail.starts_with("CQ02: Who created a given item?"));
}

#[test]
fn terms_that_no_question_names_are_listed() {
    let r = run();
    let s = section(&r, "requirements");
    assert_eq!(metric(s, "classes and properties checked"), 8);
    // Item, belongsTo, createdBy, soldBy and SoldItem appear in a query; category1 is test data.
    assert_eq!(metric(s, "named by at least one question"), 5);
    assert_eq!(
        found(s, "no competency question names the term"),
        vec!["category", "person", "unused"]
    );
}

#[test]
fn the_section_is_not_run_without_queries() {
    let file = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/cq/onto.ttl");
    let r = ontoreport::report(&ontoreport::load(&file).unwrap());
    assert!(!section(&r, "requirements").ran);
}

#[test]
fn structural_metrics_count_logical_definitions() {
    let r = run();
    let s = section(&r, "quality");
    assert_eq!(metric(s, "classes"), 5);
    assert_eq!(metric(s, "classes with a logical definition"), 1);
    assert_eq!(metric(s, "object properties"), 3);
    let score = metric(s, "OQuaRE score").as_f64().unwrap();
    assert!((1.0..=5.0).contains(&score), "{score}");
    assert!(s
        .metrics
        .iter()
        .any(|m| m.name == "DITOnto, depth of the hierarchy (value)"));
}

#[test]
fn a_query_file_gives_the_question_and_the_query() {
    let q = parse_question(
        "CQ07",
        "# CQ07: What is it?\n# (second line)\n\nASK { ?s ?p ?o }\n",
    );
    assert_eq!(q.text, "CQ07: What is it? (second line)");
    assert_eq!(q.query, "ASK { ?s ?p ?o }");
    assert!(parse_question("CQ08", "# only a question\n")
        .query
        .is_empty());
}

#[test]
fn named_iris_resolve_prefixes() {
    let iris = iris_named(
        "PREFIX ex: <http://x.org/ns#>\nPREFIX : <http://y.org/>\n\
         SELECT ?a WHERE { ?a ex:knows :bob . ?a <http://z.org/p> ?v . FILTER(?v < 5) }",
    );
    let got: Vec<&str> = iris.iter().map(String::as_str).collect();
    assert_eq!(
        got,
        vec![
            "http://x.org/ns#knows",
            "http://y.org/bob",
            "http://z.org/p"
        ]
    );
}
