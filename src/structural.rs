//! Structural metrics of the ontology files: the OQuaRE metrics and quality model (richness, coupling,
//! cohesion, depth), and how many classes have a logical definition.

use std::collections::HashSet;

use horned_owl::model::*;

use crate::model::Index;
use crate::owl::quality::{CharacteristicDetail, QualityReport};
use crate::report::{Chart, Direction, Section};

/// Three decimals, so the JSON is short and the same on every platform.
fn r3(x: f64) -> f64 {
    if x.is_finite() {
        (x * 1000.0).round() / 1000.0
    } else {
        0.0
    }
}

/// Named classes that an equivalence axiom defines by a class expression (a logical definition).
fn logically_defined(index: &Index) -> usize {
    let mut defined: HashSet<&str> = HashSet::new();
    for lo in &index.ontologies {
        for ac in lo.ontology.iter() {
            let Component::EquivalentClasses(EquivalentClasses(ops)) = &ac.component else {
                continue;
            };
            if !ops
                .iter()
                .any(|ce| !matches!(ce, ClassExpression::Class(_)))
            {
                continue;
            }
            for ce in ops {
                if let ClassExpression::Class(Class(iri)) = ce {
                    defined.insert(iri.as_ref());
                }
            }
        }
    }
    defined.len()
}

pub fn structural(index: &Index) -> Section {
    if index.ontologies.is_empty() {
        return Section::not_run(
            "quality",
            "Structural metrics",
            "needs an ontology file (RDF/XML, OWL functional syntax, Turtle or N-Triples)",
        );
    }
    let mut s = Section::new("quality", "Structural metrics");
    let q: QualityReport = crate::owl::quality(&index.ontologies);
    let b = &q.basic_metrics;
    let classes = b.num_classes as u64;
    let logical = logically_defined(index) as u64;

    s.metric("classes", b.num_classes);
    s.metric("leaf classes", b.num_leaf_classes);
    s.metric("object properties", b.num_object_properties);
    s.metric("data properties", b.num_data_properties);
    s.metric("individuals", b.num_instances);
    s.metric("depth of the class hierarchy", b.max_depth);
    s.metric(
        "classes with two or more parents",
        b.num_multi_parent_classes,
    );
    s.metric("classes with a logical definition", logical);
    s.charts.push(Chart::Ratio {
        title: "Classes with a logical definition".into(),
        part: logical.min(classes),
        whole: classes,
        direction: Direction::Neutral,
    });

    s.metric("OQuaRE score", r3(q.model.oquare_value));
    let m = &q.model;
    let characteristics: [(&str, &CharacteristicDetail); 7] = [
        ("structural", &m.structural),
        ("functional adequacy", &m.functional_adequacy),
        ("maintainability", &m.maintainability),
        ("operability", &m.operability),
        ("reliability", &m.reliability),
        ("transferability", &m.transferability),
        ("compatibility", &m.compatibility),
    ];
    for (name, c) in characteristics {
        s.metric(format!("OQuaRE {name}"), r3(c.value));
    }

    let v = &q.metrics;
    let sc = &q.metrics_scaled;
    let rows: [(&str, f64, f64); 19] = [
        ("ANOnto, annotations per class", v.an, sc.an),
        ("AROnto, attributes per class", v.ar, sc.ar),
        ("CBOOnto, coupling: direct parents per class", v.cbo, sc.cbo),
        (
            "CBOnto2, coupling: direct parents per class, second form",
            v.cb2,
            sc.cb2,
        ),
        ("CROnto, individuals per class", v.cr, sc.cr),
        ("DITOnto, depth of the hierarchy", v.dit, sc.dit),
        ("INROnto, subclass relationships per class", v.inr, sc.inr),
        (
            "LCOMOnto, lack of cohesion: mean path length",
            v.lcom,
            sc.lcom,
        ),
        ("NACOnto, direct parents per leaf class", v.nac, sc.nac),
        ("NOCOnto, children per non-leaf class", v.noc, sc.noc),
        ("NOMOnto, property usages per class", v.nom, sc.nom),
        ("POnto, asserted parents per class", v.p, sc.p),
        (
            "PROnto, share of property usages among relationships",
            v.pr,
            sc.pr,
        ),
        (
            "RFCOnto, property usages and parents per class",
            v.rfc,
            sc.rfc,
        ),
        (
            "RROnto, share of subclass links among relationships",
            v.rr,
            sc.rr,
        ),
        (
            "TMOnto, tangledness: share of classes with several parents",
            v.tm,
            sc.tm,
        ),
        ("TMOnto2, ancestors per multi-parent class", v.tm2, sc.tm2),
        ("WMCOnto, path length per leaf class", v.wmc, sc.wmc),
        ("WMCOnto2, paths per leaf class", v.wmc2, sc.wmc2),
    ];
    for (name, raw, scaled) in rows {
        s.metric(format!("{name} (value)"), r3(raw));
        s.metric(format!("{name} (score 1 to 5)"), r3(scaled));
    }
    s.notes.push(
        "The OQuaRE metrics (Duque-Ramos et al., 2011) are computed over the class hierarchy inferred by \
         whelk, as in OWL-MCP's test_quality: each metric has a value and a score from 1 (worst) to 5, the \
         scores are averaged into seven quality characteristics, and these into one OQuaRE score. A class has \
         a logical definition when an equivalence axiom defines it by a class expression."
            .into(),
    );
    s.finish()
}
