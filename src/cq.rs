//! Competency questions: the project's SPARQL queries, run against the ontology.
//!
//! Input is what AODK writes at its review step: a `queries/` folder with one `.rq` file per question
//! (the question as a `#` comment on the first lines, then the query) and, optionally, ontology files
//! with test individuals (`test-data.owl`). Each query runs over the ontology files and the test data
//! loaded together. A question is answered when its query returns a result and none of the properties
//! it names has two or more domains or ranges (pitfall P19), the rule of the AODK evaluation.
//!
//! The report runs the queries; it does not write them, and it cannot tell whether a query expresses
//! its question.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use horned_owl::model::*;
use horned_owl::ontology::component_mapped::ComponentMappedOntology;
use oxigraph::io::RdfFormat;
use oxigraph::sparql::{QueryResults, SparqlEvaluator};
use oxigraph::store::Store;

use crate::model::{Index, Origin};
use crate::owl::LoadedOntology;
use crate::report::{Chart, Direction, Finding, Section};

/// One competency question as the project records it.
#[derive(Debug, Clone)]
pub struct Question {
    /// The file name without its extension ("CQ01").
    pub id: String,
    /// The question, from the comment lines at the top of the file.
    pub text: String,
    /// The query, without the leading comment lines; empty when the file holds no query.
    pub query: String,
}

/// The competency questions of a project and their test data.
#[derive(Debug, Default)]
pub struct Requirements {
    pub questions: Vec<Question>,
    pub test_data: Vec<LoadedOntology>,
    /// Test-data files that could not be read, with the reason.
    pub unreadable: Vec<(String, String)>,
}

const QUERY_EXTENSIONS: &[&str] = &["rq", "sparql"];

/// Read `dir` (a project's `queries/` folder). Returns `None` when it holds no query file.
pub fn load(dir: &Path) -> Result<Option<(Requirements, Vec<PathBuf>)>, String> {
    let mut files: Vec<PathBuf> = fs::read_dir(dir)
        .map_err(|e| format!("{}: {e}", dir.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| p.is_file())
        .collect();
    files.sort();
    let mut req = Requirements::default();
    let mut read = Vec::new();
    for p in &files {
        let ext = p
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if QUERY_EXTENSIONS.contains(&ext.as_str()) {
            let text = fs::read_to_string(p).map_err(|e| format!("{}: {e}", p.display()))?;
            req.questions.push(parse_question(
                p.file_stem().and_then(|s| s.to_str()).unwrap_or(""),
                &text,
            ));
            read.push(p.clone());
        }
    }
    if req.questions.is_empty() {
        return Ok(None);
    }
    for p in files.iter().filter(|p| crate::owl::is_ontology_file(p)) {
        match crate::owl::load(p) {
            Ok(lo) => {
                req.test_data.push(lo);
                read.push(p.clone());
            }
            Err(e) => req.unreadable.push((p.display().to_string(), e)),
        }
    }
    Ok(Some((req, read)))
}

/// Split a query file into the question (leading `#` lines) and the query.
pub fn parse_question(id: &str, text: &str) -> Question {
    let text = text.trim_start_matches('\u{feff}');
    let mut question: Vec<&str> = Vec::new();
    let mut rest: Vec<&str> = Vec::new();
    let mut in_head = true;
    for line in text.lines() {
        let t = line.trim();
        if in_head && (t.is_empty() || t.starts_with('#')) {
            let q = t.trim_start_matches('#').trim();
            if !q.is_empty() {
                question.push(q);
            }
            continue;
        }
        in_head = false;
        rest.push(line);
    }
    let query = rest.join("\n");
    let has_query = query
        .lines()
        .any(|l| !l.trim().is_empty() && !l.trim().starts_with('#'));
    Question {
        id: id.to_string(),
        text: question.join(" "),
        query: if has_query { query } else { String::new() },
    }
}

/// The IRIs a query names: those written in full and prefixed names, resolved by its PREFIX lines.
pub fn iris_named(query: &str) -> BTreeSet<String> {
    // Comment lines only: a '#' elsewhere is usually part of an IRI.
    let body: String = query
        .lines()
        .filter(|l| !l.trim_start().starts_with('#'))
        .collect::<Vec<_>>()
        .join("\n");
    let mut out = BTreeSet::new();
    let mut prefixes: HashMap<String, String> = HashMap::new();
    let mut outside = String::new();
    let mut tokens_before: Vec<String> = Vec::new();
    let mut rest = body.as_str();
    // Walk the text, taking every <iri> out; the text around them is searched for prefixed names.
    while let Some(start) = rest.find('<') {
        let (before, after) = rest.split_at(start);
        let Some(end) = after.find('>') else {
            break;
        };
        let iri = &after[1..end];
        outside.push_str(before);
        outside.push(' ');
        let is_iri = !iri.is_empty() && !iri.contains(char::is_whitespace);
        if is_iri {
            tokens_before.clear();
            tokens_before.extend(before.split_whitespace().map(str::to_string));
            let n = tokens_before.len();
            // `PREFIX name: <iri>` declares a prefix; any other <iri> is a term.
            if n >= 2
                && tokens_before[n - 2].eq_ignore_ascii_case("prefix")
                && tokens_before[n - 1].ends_with(':')
            {
                let name = tokens_before[n - 1].trim_end_matches(':').to_string();
                prefixes.insert(name, iri.to_string());
            } else {
                out.insert(iri.to_string());
            }
            rest = &after[end + 1..];
        } else {
            // A comparison such as `?x < 5`, not an IRI.
            outside.push('<');
            rest = &after[1..];
        }
    }
    outside.push_str(rest);
    for token in outside.split(|c: char| !(c.is_alphanumeric() || "_:.-".contains(c))) {
        let token = token.trim_end_matches('.');
        let Some((prefix, local)) = token.split_once(':') else {
            continue;
        };
        if local.is_empty() || prefix.starts_with(|c: char| c.is_ascii_digit()) {
            continue;
        }
        if let Some(ns) = prefixes.get(prefix) {
            out.insert(format!("{ns}{local}"));
        }
    }
    out
}

/// Properties that the ontology files give two or more domains, or two or more ranges (pitfall P19).
fn multi_domain_or_range(ontologies: &[&LoadedOntology]) -> HashSet<String> {
    let mut domains: HashMap<String, HashSet<String>> = HashMap::new();
    let mut ranges: HashMap<String, HashSet<String>> = HashMap::new();
    let ope = |p: &ObjectPropertyExpression<ArcStr>| match p {
        ObjectPropertyExpression::ObjectProperty(ObjectProperty(i)) => i.to_string(),
        ObjectPropertyExpression::InverseObjectProperty(ObjectProperty(i)) => i.to_string(),
    };
    for lo in ontologies {
        for ac in lo.ontology.iter() {
            match &ac.component {
                Component::ObjectPropertyDomain(ax) => {
                    domains
                        .entry(ope(&ax.ope))
                        .or_default()
                        .insert(format!("{:?}", ax.ce));
                }
                Component::ObjectPropertyRange(ax) => {
                    ranges
                        .entry(ope(&ax.ope))
                        .or_default()
                        .insert(format!("{:?}", ax.ce));
                }
                Component::DataPropertyDomain(ax) => {
                    domains
                        .entry(ax.dp.0.to_string())
                        .or_default()
                        .insert(format!("{:?}", ax.ce));
                }
                Component::DataPropertyRange(ax) => {
                    ranges
                        .entry(ax.dp.0.to_string())
                        .or_default()
                        .insert(format!("{:?}", ax.dr));
                }
                _ => {}
            }
        }
    }
    domains
        .into_iter()
        .chain(ranges)
        .filter(|(_, v)| v.len() > 1)
        .map(|(k, _)| k)
        .collect()
}

/// Load one ontology file into the store: the file itself when it is RDF, otherwise (functional
/// syntax, or RDF the store cannot read) the ontology written out as RDF.
fn add_to_store(store: &Store, lo: &LoadedOntology) -> Result<(), String> {
    let ext = lo
        .path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let format = match ext.as_str() {
        "ttl" => Some(RdfFormat::Turtle),
        "nt" => Some(RdfFormat::NTriples),
        "ofn" => None,
        _ => Some(RdfFormat::RdfXml),
    };
    if let Some(f) = format {
        if let Ok(bytes) = fs::read(&lo.path) {
            if store.load_from_slice(f, bytes.as_slice()).is_ok() {
                return Ok(());
            }
        }
    }
    let cmo: ComponentMappedOntology<ArcStr, std::sync::Arc<AnnotatedComponent<ArcStr>>> =
        lo.ontology.clone().into();
    // "ttl" is horned-owl's name for its N-Triples output.
    let bytes = horned_owl::io::rdf::writer::write_to_rdf_format(Vec::new(), &cmo, "ttl")
        .map_err(|e| format!("{}: {e}", lo.path.display()))?;
    store
        .load_from_slice(RdfFormat::NTriples, bytes.as_slice())
        .map_err(|e| format!("{}: {e}", lo.path.display()))
}

enum Outcome {
    Answered,
    NoResult,
    Error(String),
}

fn run(store: &Store, query: &str) -> Outcome {
    let parsed = match SparqlEvaluator::new().parse_query(query) {
        Ok(p) => p,
        Err(e) => return Outcome::Error(format!("the query does not parse: {e}")),
    };
    let found = match parsed.on_store(store).execute() {
        Ok(QueryResults::Boolean(b)) => Ok(b),
        Ok(QueryResults::Solutions(mut it)) => match it.next() {
            None => Ok(false),
            Some(Ok(_)) => Ok(true),
            Some(Err(e)) => Err(e.to_string()),
        },
        Ok(QueryResults::Graph(mut it)) => match it.next() {
            None => Ok(false),
            Some(Ok(_)) => Ok(true),
            Some(Err(e)) => Err(e.to_string()),
        },
        Err(e) => Err(e.to_string()),
    };
    match found {
        Ok(true) => Outcome::Answered,
        Ok(false) => Outcome::NoResult,
        Err(e) => Outcome::Error(format!("the query could not be evaluated: {e}")),
    }
}

pub fn requirements(index: &Index) -> Section {
    const ID: &str = "requirements";
    const TITLE: &str = "Competency questions";
    let Some(req) = &index.requirements else {
        return Section::not_run(
            ID,
            TITLE,
            "needs the competency questions as queries: a queries/ folder with one .rq file per question, \
             as AODK writes at its review step",
        );
    };
    if index.ontologies.is_empty() {
        return Section::not_run(ID, TITLE, "needs an ontology file to run the queries on");
    }
    let mut s = Section::new(ID, TITLE);
    let finding = |check: &str, q: &Question, detail: String| Finding {
        check: check.into(),
        element: q.id.clone(),
        origin: Origin::Statements,
        source: None,
        status: None,
        detail: if q.text.is_empty() {
            detail
        } else if detail.is_empty() {
            q.text.clone()
        } else {
            format!("{} ({detail})", q.text)
        },
    };

    let store = Store::new().expect("in-memory store");
    for lo in index.ontologies.iter().chain(&req.test_data) {
        if let Err(e) = add_to_store(&store, lo) {
            s.notes.push(format!("Not loaded for the queries: {e}"));
        }
    }
    for (path, why) in &req.unreadable {
        s.notes
            .push(format!("Test data that could not be read: {path}: {why}"));
    }
    let all: Vec<&LoadedOntology> = index.ontologies.iter().chain(&req.test_data).collect();
    let p19 = multi_domain_or_range(&all);

    let (mut answered, mut no_result, mut no_query, mut errors, mut blocked) =
        (0u64, 0u64, 0u64, 0u64, 0u64);
    let mut named: BTreeSet<String> = BTreeSet::new();
    for q in &req.questions {
        if q.query.is_empty() {
            no_query += 1;
            s.findings
                .push(finding("question without a query", q, String::new()));
            continue;
        }
        let iris = iris_named(&q.query);
        let bad: Vec<&String> = iris.iter().filter(|i| p19.contains(*i)).collect();
        named.extend(iris.iter().cloned());
        match run(&store, &q.query) {
            Outcome::Answered if bad.is_empty() => answered += 1,
            Outcome::Answered => {
                blocked += 1;
                s.findings.push(finding(
                    "question not answered",
                    q,
                    format!(
                        "the query returns a result, but it uses a property with two or more domains or \
                         ranges: {}",
                        bad.iter().map(|b| b.as_str()).collect::<Vec<_>>().join(", ")
                    ),
                ));
            }
            Outcome::NoResult => {
                no_result += 1;
                s.findings.push(finding(
                    "question not answered",
                    q,
                    "the query returns no result".into(),
                ));
            }
            Outcome::Error(e) => {
                errors += 1;
                s.findings.push(finding("query could not be run", q, e));
            }
        }
    }
    let total = req.questions.len() as u64;
    s.metric("competency questions", total);
    s.metric("answered", answered);
    s.metric("not answered: no result", no_result);
    s.metric(
        "not answered: property with several domains or ranges",
        blocked,
    );
    s.metric("without a query", no_query);
    s.metric("queries that could not be run", errors);
    s.metric("test-data files", req.test_data.len());
    s.charts.push(Chart::Ratio {
        title: "Competency questions answered".into(),
        part: answered,
        whole: total,
        direction: Direction::HigherIsBetter,
    });

    // Terms of the ontology files that no question names.
    let mut checked = 0u64;
    let mut used = 0u64;
    for t in index.terms.iter().filter(|t| {
        t.origin == Origin::Statements
            && matches!(
                t.kind.as_str(),
                "class" | "object property" | "data property"
            )
    }) {
        let Some(iri) = &t.iri else { continue };
        checked += 1;
        if named.contains(iri) {
            used += 1;
        } else {
            s.findings.push(Finding {
                check: "no competency question names the term".into(),
                element: t.label.clone(),
                origin: Origin::Statements,
                source: None,
                status: None,
                detail: t.curie.clone().unwrap_or_else(|| iri.clone()),
            });
        }
    }
    s.metric("classes and properties checked", checked);
    s.metric("named by at least one question", used);
    s.charts.push(Chart::Ratio {
        title: "Classes and properties that a question names".into(),
        part: used,
        whole: checked,
        direction: Direction::Neutral,
    });
    s.notes.push(
        "Each query runs over the ontology files and the test data loaded together, without reasoning. A \
         question is answered when its query returns a result and none of the properties it names has two \
         or more domains or ranges (pitfall P19). The report runs the queries but does not write them: \
         whether a query expresses its question depends on whoever wrote it."
            .into(),
    );
    s.finish()
}
