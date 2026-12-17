//! Plain-language explanations of every metric, KPI and chart: what it is and how it is measured.
//! Shown behind the (?) icons in the HTML report and included in the JSON next to each metric.

/// The explanation for a metric, KPI or chart title. The origin in parentheses ("(ontology file)"),
/// a "(top N)" suffix and the source in "terms by status: <source>" are ignored when looking up.
pub fn about(name: &str) -> Option<&'static str> {
    let mut key = name.trim().to_lowercase();
    if let Some(i) = key.find(" (") {
        key.truncate(i);
    }
    if key.starts_with("terms by status:") {
        key = "terms by status".into();
    }
    let text = match key.as_str() {
        // ── overview ────────────────────────────────────────────────────
        "terms" => "How many terms the report looked at: those declared in the ontology files it read, plus the \
                    candidate terms listed on the review desk.",
        "sources reused" => "How many different ontologies and vocabularies the review desk takes terms from \
                             (for example IAO, OBI, ENVO).",
        "findings" => "The total number of problems the report found, across all sections. Each finding names \
                       the term or group it concerns.",
        "where the findings are: section › check › source" => {
            "The findings broken down by section, then by the check that raised them, then by the source \
             ontology. Click a row to open the level below."
        }

        // ── structure ───────────────────────────────────────────────────
        "classes reaching the top class" => {
            "The share of classes whose chain of parents leads up to the top class (BFO's 'entity' or \
             owl:Thing). Measured by following each class's parents, by label, through every ontology file and \
             review-desk entry the project has. Higher is better."
        }
        "top class" => {
            "The class every other class should lead up to. When the project uses BFO it is BFO's 'entity', and              a class whose parents stop anywhere else counts as broken. Otherwise it is owl:Thing, and a class              with no recorded parent is simply a root under it."
        }
        "classes checked" => {
            "How many classes the tree check looked at: every class in the ontology files, and the desk \
             candidates that are not marked Out."
        }
        "classes without a path to the top class" => {
            "Classes whose parents never lead to the top class: every route upward ends at a parent the \
             project does not record. Such a class floats outside the hierarchy."
        }
        "tree errors recorded by the desk" => {
            "Problems of the same kind that the review desk had already listed itself. The desk computed them \
             against the full source releases, so the two lists are compared rather than expected to match."
        }
        "classes without a path, by source" => "Where the classes without a path to the top class come from.",
        "where parent chains break" => {
            "The parents at which chains most often stop: labels that are used as a parent but have no recorded \
             parent themselves. Fixing one of these usually repairs many classes at once."
        }

        // ── consistency and pitfalls ────────────────────────────────────
        "ontology files that could not be read" => {
            "Ontology files in the project folder that the reader could not parse. They are listed as findings              with the reason, and everything else is reported without them."
        }
        "ontology files read" => "How many ontology files (OWL, functional syntax, Turtle or N-Triples) were read.",
        "axioms and annotations" => {
            "How many statements the files contain: class and property declarations, logical axioms (such as \
             'A is a kind of B') and annotations (labels, definitions)."
        }
        "consistent under owl 2 el" => {
            "Whether the ontology can be true at all. A reasoner (whelk, OWL 2 EL) checks whether the axioms \
             force the top class, or any named class, to have no members. 'no' means something contradicts."
        }
        "unsatisfiable classes" => {
            "Classes that can never have any members because their axioms contradict each other (the reasoner \
             infers them equal to owl:Nothing). Usually a modelling error such as a class placed under two \
             disjoint parents."
        }
        "satisfiable classes" => {
            "The share of classes that can have members, i.e. are not contradicted by the axioms. Measured with \
             the whelk reasoner over all files read. Higher is better."
        }
        "imports not loaded" => {
            "Ontologies the files import but that were not found in the project folder. Axioms in them are not \
             seen, so consistency and the tree check cover only the files read."
        }
        "pitfall instances, open" => {
            "Occurrences of common modelling mistakes (the OOPS! pitfall catalogue, as checked by OWL-MCP) that \
             the project has not recorded a decision about."
        }
        "pitfall instances, decided" => {
            "Pitfall occurrences the project has recorded a decision about in decisions.json, for example \
             'accepted by design' with a reason."
        }
        "pitfall instances by importance" => {
            "Pitfall occurrences grouped by how serious the OOPS! catalogue rates them (critical, important, \
             minor), split into those still open and those with a recorded decision."
        }
        "pitfall instances by pitfall" => "Which pitfalls occur most often, counting each affected term once per pitfall.",

        // ── reuse fidelity ──────────────────────────────────────────────
        "reused terms checked" => {
            "How many terms taken from other ontologies or vocabularies were compared with the release they \
             came from. Desk candidates marked Out are not counted."
        }
        "reused terms matching their release" => {
            "The share of reused terms that agree with their source release: present, not obsolete, under no \
             obsolete parent, with the same label and definition (ignoring case, spacing and a final full stop). \
             Higher is better."
        }
        "obsolete in the source release" => {
            "Reused terms that their source has retired (owl:deprecated, or a label starting 'obsolete'). The \
             release often names a replacement, shown in the finding."
        }
        "not in the source release" => {
            "Reused identifiers that none of the releases read contains: a typing error in the identifier, a \
             term from a different source than recorded, or a term the source has removed."
        }
        "under an obsolete class in the source release" => {
            "Reused terms that sit, in their source release, under an obsolete class: their parent or a class \
             further up has been retired. Usually the source has not yet moved them; worth knowing before \
             relying on their place in the hierarchy."
        }
        "label differs from the release" => {
            "Reused terms whose name in the project differs from the name in the source release. A qualifier \
             in brackets that the desk adds, such as '(DwC)', is ignored."
        }
        "definition differs from the release" => {
            "Reused terms whose definition in the project differs from every definition the source release \
             gives: an edited, outdated or newer text."
        }
        "definition not in the release" => {
            "Reused terms that have a definition in the project although their source release gives none: the \
             text was written for the project and needs its own source."
        }
        "identifiers with two names" | "identifier with two names" => {
            "Identifiers that the project uses under two different names, for example in two desk groups. One \
             identifier should have one name."
        }
        "source releases read" => {
            "How many source release files were read: OBO releases on the dates the project recorded, and the \
             sources listed in releases.toml."
        }
        "source releases that could not be read" => {
            "Releases that could not be downloaded or read; terms from them are not checked. The reason is in \
             the section notes."
        }
        "releases that differ from the recorded version" => {
            "Releases whose file states a different version from the one the project recorded, because the \
             recorded version could not be downloaded and the current one was used."
        }
        "reuse problems by source release" => {
            "For each source release, how many reused terms have each kind of problem."
        }
        "desk terms with no release to check against, by source" => {
            "Desk candidates whose source has no release ontoreport could read: add the source to \
             releases.toml to check them."
        }

        // ── provenance ──────────────────────────────────────────────────
        "terms with a definition" => {
            "The share of terms that have a definition: a textual definition (IAO:0000115 or skos:definition) \
             or, for BFO, an elucidation. Individuals are not counted. Higher is better."
        }
        "terms checked" => "How many terms were checked for definitions: classes and properties, not individuals.",
        "without a definition" => "Terms that have no definition text at all.",
        "definitions with their own source annotation" => {
            "Definitions that carry a 'definition source' annotation (IAO:0000119) saying where the text comes \
             from. Counted for information: a reused term is already sourced by the release it was taken from."
        }
        "definitions without a source annotation" => {
            "Definitions that carry no 'definition source' annotation (IAO:0000119). Each is listed as a \
             finding, so that the project can decide whether the release the term was taken from is source \
             enough."
        }
        "placeholder namespaces" => {
            "Namespaces on a host reserved for examples and tests, such as example.org. Identifiers on them \
             do not resolve, so the ontology needs a persistent address before it is published."
        }
        "terms without a definition, by source" => "Where the terms without a definition come from.",
        "definitions without a source annotation, by source" => {
            "Where the definitions without a source annotation come from."
        }

        // ── traceability ────────────────────────────────────────────────
        "groups naming a requirement" => {
            "The share of kept groups on the review desk that say which competency question or use case they \
             serve, by naming an identifier such as A1 or B12. Higher is better."
        }
        "groups checked" => "Groups of terms on the review desk that are kept (In) or still open (Debatable).",
        "groups naming a competency question or use case" => {
            "Groups whose 'serves' note names at least one requirement identifier (such as A1, B12 or X3)."
        }
        "groups with a reason but no question" => {
            "Groups that explain in words why they are included but name no requirement identifier."
        }
        "groups with neither" => "Groups with no requirement and no reason: nothing records why they are there.",
        "distinct requirements named" => "How many different requirement identifiers the groups name in total.",
        "how each group is justified, by source" => {
            "For each source, how many of its kept groups name a requirement, give only a reason, or give neither."
        }
        "groups serving each requirement" => "How many kept groups name each requirement identifier.",

        // ── review status ───────────────────────────────────────────────
        "terms by status" => "How many of this source's candidate terms the review desk lists as In, Debatable or Out.",
        "candidate terms kept" => {
            "The share of candidate terms on the review desk marked In. Neither good nor bad in itself: it shows \
             how much of each source the project chose to reuse."
        }
        "terms by status, by source" => "For each source, how many candidate terms are In, Debatable or Out.",
        "source › category › group" => {
            "The review desk's candidates broken down by source, then the desk's category, then the group, \
             with the In / Debatable / Out counts at each level. Click a row to open the level below."
        }

        // ── semantic coherence ──────────────────────────────────────────
        "concept families scored" => {
            "How many concept families were scored. A concept family is a class with two or more direct \
             subclasses: the parent and its children."
        }
        "mean css" | "mean css in the subset" => {
            "Child Similarity Score: how alike the children of a family are. Each class is turned into a vector \
             by a sentence-embedding model; CSS is the average cosine similarity over every pair of siblings, \
             averaged over all families. Higher means siblings are more alike, as siblings should be."
        }
        "mean pss" | "mean pss in the subset" => {
            "Parent Similarity Score: how alike each child is to its parent, as the average cosine similarity \
             between the parent's vector and each child's vector, averaged over all families."
        }
        "mean pda" | "mean pda in the subset" => {
            "Parent Difference Agreement: whether the children differ from their parent by about the same \
             amount. It is one minus the standard deviation of the parent-child similarities, averaged over \
             all families. Close to 1 means the children sit at an even distance from the parent."
        }
        "children that may not belong" | "child may not belong under its parent" => {
            "Children whose family scores better without them. For each child of a family with three or more \
             children, the report compares the family's sibling similarity and agreement with and without it \
             (diff = 0.05 × change in PDA + 0.95 × change in CSS). Below −0.012 the child is flagged, the rule \
             validated against domain experts in 2023. A flag is a candidate for review, not an error."
        }
        "concept families by sibling similarity" => {
            "How many families fall in each band of sibling similarity (CSS). Families in the low bands have \
             children that the model sees as unrelated to each other."
        }
        "parents with the most children that may not belong" => {
            "The parents whose families have the most flagged children: the places in the hierarchy most \
             worth a look."
        }

        // ── corpus fit ──────────────────────────────────────────────────
        "domain concepts" => {
            "How many concepts the domain-concept list holds after normalization. The list is extracted from a \
             corpus of the domain's literature (in 2023, 10,000 oceanography papers), keeping concepts that \
             appear in at least ten papers."
        }
        "classes compared" => "How many classes were compared with the domain concepts.",
        "shared concepts" => {
            "Concepts that are both a class label and a domain concept, after lower-casing and reducing \
             plural nouns to the singular."
        }
        "classes in the domain-relevant subset" => {
            "The part of the ontology that touches the domain: classes with a shared label, every ancestor of \
             those classes, and their direct children."
        }
        "domain coverage" => {
            "How much of the domain the ontology covers: shared concepts divided by domain concepts. It measures \
             completeness. Higher is better."
        }
        "ontology relevance" => {
            "How much of the ontology is about the domain: shared concepts divided by all classes. It measures \
             conciseness. A large general ontology scores low even when it holds much of the domain."
        }
        "sub-ontology relevance" => {
            "Relevance within the domain-relevant subset: shared concepts divided by the classes in the subset. \
             It shows how focused the part of the ontology that touches the domain is."
        }
        "frequent domain concepts the ontology lacks, by papers" => {
            "Domain concepts with no matching class, by the number of papers that mention them: the most \
             frequent gaps first. Candidates to add, after checking that they are concepts and not general words."
        }
        "families in the subset" => {
            "Concept families inside the domain-relevant subset, as the 2023 evaluation scored them: a parent in \
             the subset with the children the subset keeps."
        }

        // ── new in 1.1.0: requirements, structural metrics ─────────────
        "terms placed differently in two source releases" => {
            "Reused terms that two source releases place under different parents, with no parent in common (for example a class that one ontology imports and files elsewhere). The project has to choose one placement."
        }
        "kept terms under an excluded parent" => {
            "Candidate terms that are kept (In or Debatable) although the review desk marked their parent Out, so the parent will not be in the ontology."
        }
        "competency questions answered" => {
            "The share of the project's competency questions whose query returns a result on the ontology and its test data, and uses no property with two or more domains or ranges. Higher is better."
        }
        "competency questions" => {
            "How many competency questions the project records as query files (queries/*.rq)."
        }
        "answered" => {
            "Questions whose query returns a result and uses no property with two or more domains or ranges."
        }
        "not answered: no result" => {
            "Questions whose query runs but returns nothing: the ontology or the test data lacks what the query asks for."
        }
        "not answered: property with several domains or ranges" => {
            "Questions whose query returns a result but names a property with two or more domains or ranges (pitfall P19). OWL reads these as an intersection, so the result does not show that the ontology models the question as intended."
        }
        "without a query" => {
            "Question files that hold a question but no query, so the question cannot be checked."
        }
        "queries that could not be run" => {
            "Queries that do not parse or fail when evaluated."
        }
        "test-data files" => {
            "Ontology files in the queries folder, read together with the ontology to run the queries. Their individuals are not counted as terms of the ontology."
        }
        "classes and properties checked" => {
            "Classes, object properties and data properties of the ontology files, checked for whether any question's query names them."
        }
        "named by at least one question" => {
            "Classes and properties that at least one query names. A term that no query names has no requirement recorded for it."
        }
        "classes and properties that a question names" => {
            "The share of classes and properties that at least one competency-question query names."
        }
        "classes" => {
            "Classes declared in the ontology files (owl:Thing and owl:Nothing are not counted)."
        }
        "leaf classes" => {
            "Classes with no subclass in the inferred hierarchy."
        }
        "object properties" => {
            "Object properties declared in the ontology files."
        }
        "data properties" => {
            "Data properties declared in the ontology files."
        }
        "individuals" => {
            "Named individuals declared in the ontology files."
        }
        "depth of the class hierarchy" => {
            "The longest chain of subclass links from a leaf class up to owl:Thing, in the hierarchy inferred by the reasoner."
        }
        "classes with two or more parents" => {
            "Classes with two or more direct parents in the inferred hierarchy."
        }
        "classes with a logical definition" => {
            "Classes that an equivalence axiom defines by a class expression (for example an intersection of a parent and a restriction), so that a reasoner can classify other classes under them."
        }
        "oquare score" => {
            "The overall OQuaRE score from 1 (worst) to 5: the mean of the seven quality characteristics, each the mean of sub-characteristics computed from the metric scores."
        }
        "oquare structural" => {
            "The OQuaRE structural characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "oquare functional adequacy" => {
            "The OQuaRE functional adequacy characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "oquare maintainability" => {
            "The OQuaRE maintainability characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "oquare operability" => {
            "The OQuaRE operability characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "oquare reliability" => {
            "The OQuaRE reliability characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "oquare transferability" => {
            "The OQuaRE transferability characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "oquare compatibility" => {
            "The OQuaRE compatibility characteristic, from 1 (worst) to 5: the mean of its sub-characteristics, each computed from the metric scores."
        }
        "anonto, annotations per class" => {
            "Labels and comments (rdfs:label, rdfs:comment) on classes, divided by the number of classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "aronto, attributes per class" => {
            "Data-property restrictions on classes, divided by the number of classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "cboonto, coupling: direct parents per class" => {
            "Direct parents summed over all classes, divided by the number of classes, in the inferred hierarchy. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "cbonto2, coupling: direct parents per class, second form" => {
            "The second coupling metric of OQuaRE; computed here by the same formula as CBOOnto. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "cronto, individuals per class" => {
            "Named individuals divided by classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "ditonto, depth of the hierarchy" => {
            "The longest path from a leaf class to owl:Thing. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "inronto, subclass relationships per class" => {
            "Subclass links divided by classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "lcomonto, lack of cohesion: mean path length" => {
            "The mean length of the paths from the leaf classes to owl:Thing. Long paths count as low cohesion. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "naconto, direct parents per leaf class" => {
            "Direct parents of the leaf classes, divided by the number of leaf classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "noconto, children per non-leaf class" => {
            "Subclass links divided by the number of classes that have a subclass. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "nomonto, property usages per class" => {
            "Uses of properties in class axioms, divided by classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "ponto, asserted parents per class" => {
            "Asserted direct parents summed over all classes, divided by classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "pronto, share of property usages among relationships" => {
            "Property usages divided by property usages plus subclass links. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "rfconto, property usages and parents per class" => {
            "Property usages plus direct parents, divided by classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "rronto, share of subclass links among relationships" => {
            "Subclass links divided by subclass links plus property usages. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "tmonto, tangledness: share of classes with several parents" => {
            "Classes with two or more direct parents, divided by the number of classes minus one. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "tmonto2, ancestors per multi-parent class" => {
            "Direct parents of the classes that have several, divided by the number of such classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "wmconto, path length per leaf class" => {
            "The summed length of the paths from leaves to owl:Thing, divided by the number of leaf classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "wmconto2, paths per leaf class" => {
            "The number of paths from leaves to owl:Thing, divided by the number of leaf classes. Shown as its value and as OQuaRE's score from 1 (worst) to 5."
        }
        "placed differently in two sources" => {
            "Two source releases place this term under different parents, with no parent in common. The project has to choose one placement."
        }
        "kept term under an excluded parent" => {
            "The term is kept, but the review desk marked its parent Out, so the parent will not be in the ontology."
        }
        "definition without a source" => {
            "The definition carries no 'definition source' annotation (IAO:0000119)."
        }
        "placeholder namespace" => {
            "Identifiers on a host reserved for examples and tests, such as example.org. They do not resolve."
        }
        "question not answered" => {
            "The question's query returns no result, or it names a property with two or more domains or ranges."
        }
        "question without a query" => {
            "The question file holds no query, so the question cannot be checked."
        }
        "query could not be run" => {
            "The query does not parse or fails when evaluated."
        }
        "no competency question names the term" => {
            "No competency-question query names this class or property, so no requirement is recorded for it."
        }
        _ => return None,
    };
    Some(text)
}
