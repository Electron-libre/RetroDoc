//! The generated documentation as typed data, independent of how it is
//! answered: the MCP tools turn it into Markdown for an LLM, the web interface
//! into HTML pages (ADR 0039). Loaded once from what the last `generate` saved, the human edits
//! applied over the sections (`specs/section-edit.md`).

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use retrodoc_core::artifacts::domains::UNCATEGORIZED_SLUG;
use retrodoc_core::artifacts::{BehaviourCoverage, DomainMap, Glossary, Scope};
use retrodoc_core::cache::format::{self as cache_format, FormatError};
use retrodoc_core::model::{BusinessRule, Domain, Feature, RuleEvidence, UseCase};
use retrodoc_core::reconcile::{reconcile, ItemKind, Judgements, Reconciliation};
use retrodoc_core::report::domain_models;
use retrodoc_ingest::existing_docs::ExistingDoc;

use crate::corpus::{build_entries, rule_entries, section_entries, EntryKind};
use crate::edits::{self, Edits};
use crate::freshness::Freshness;
use crate::search::SearchIndex;
use crate::source::SourceAccess;

/// The domains, features and use cases of a run.
#[derive(Debug, Clone, Default)]
pub struct Sections {
    pub domains: Vec<Domain>,
    pub features: Vec<Feature>,
    pub use_cases: Vec<UseCase>,
}

/// The artifacts of a run, the human edits shown over them, and the search index over what is
/// shown and the collected docs.
#[derive(Clone)]
pub struct GeneratedDocs {
    /// The sections as shown: the edits applied over the generated ones.
    shown: Sections,
    /// The sections as the run generated them.
    generated: Sections,
    edits: Edits,
    /// The domains of the run as clustered, the code no domain holds included.
    map: DomainMap,
    rules: Vec<BusinessRule>,
    glossary: Glossary,
    index: SearchIndex,
    freshness: Option<Freshness>,
    uncovered: Uncovered,
    /// The commits of the history that changed each file; `None` when it was not read.
    churn: Option<HashMap<String, u32>>,
    /// Where the docs were loaded from, to read the code they cite.
    repo_root: Option<PathBuf>,
}

/// What the docs leave out, read once with them (`specs/debt-view.md`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Uncovered {
    /// Where the items stand against the collected docs, from the saved verdicts (no LLM call);
    /// `None` when there is no collected doc to compare them with.
    pub reconciliation: Option<Reconciliation>,
    /// Source files the clustering left in no domain, and those of the features left out for a
    /// domain `domains.yaml` lacks (EDM-10).
    pub no_domain: Vec<PathBuf>,
    /// Source files the file budget left out, in path order.
    pub skipped: Vec<PathBuf>,
    /// The saved behaviour coverage, `None` but for a `surface` run.
    pub coverage: Option<BehaviourCoverage>,
}

impl Uncovered {
    /// The source files of the code no doc covers, the files of the entry points included, repeats
    /// included.
    #[must_use]
    pub fn paths(&self) -> Vec<String> {
        let coverage = self.coverage.as_ref();
        let support = coverage.map(|c| c.technical_support.as_slice());
        let mut paths: Vec<String> = [
            &self.no_domain[..],
            &self.skipped[..],
            support.unwrap_or_default(),
        ]
        .into_iter()
        .flatten()
        .map(|p| p.display().to_string())
        .collect();
        paths.extend(coverage.into_iter().flat_map(|c| {
            c.unplaced_entry_points
                .iter()
                .filter_map(|id| crate::debt::entry_file(id).map(str::to_string))
        }));
        paths
    }
}

impl GeneratedDocs {
    #[must_use]
    pub fn new(
        domains: Vec<Domain>,
        features: Vec<Feature>,
        use_cases: Vec<UseCase>,
        glossary: Glossary,
        docs: &[ExistingDoc],
    ) -> Self {
        let index = SearchIndex::new(build_entries(
            &domains, &features, &use_cases, &glossary, docs,
        ));
        let generated = Sections {
            domains,
            features,
            use_cases,
        };
        Self {
            shown: generated.clone(),
            generated,
            edits: Edits::default(),
            map: DomainMap::default(),
            rules: Vec::new(),
            glossary,
            index,
            freshness: None,
            uncovered: Uncovered::default(),
            churn: None,
            repo_root: None,
        }
    }

    /// Sets the business rules, found by the search too; a second call replaces the first rules.
    #[must_use]
    pub fn with_rules(mut self, rules: Vec<BusinessRule>) -> Self {
        let mut entries = self.index.entries().to_vec();
        entries.retain(|e| e.kind != EntryKind::Rule);
        entries.extend(rule_entries(&rules, &self.shown.features));
        self.index = SearchIndex::new(entries);
        self.rules = rules;
        self
    }

    /// Shows `edits` over the generated sections, in place of the edits shown before; an edit of a
    /// section the docs don't hold is left out. The search then finds the edited text.
    #[must_use]
    pub fn with_edits(mut self, edits: Edits) -> Self {
        self.shown = edits::apply(self.generated.clone(), &edits);
        self.edits = edits;
        if let Some(reconciliation) = self.uncovered.reconciliation.take() {
            self.uncovered.reconciliation = Some(self.named_as_shown(reconciliation));
        }
        let mut entries = section_entries(
            &self.shown.domains,
            &self.shown.features,
            &self.shown.use_cases,
        );
        entries.extend(
            self.index
                .entries()
                .iter()
                .filter(|e| {
                    !matches!(
                        e.kind,
                        EntryKind::Domain
                            | EntryKind::Feature
                            | EntryKind::UseCase
                            | EntryKind::Rule
                    )
                })
                .cloned(),
        );
        entries.extend(rule_entries(&self.rules, &self.shown.features));
        self.index = SearchIndex::new(entries);
        self
    }

    /// Tells whether the code the docs cite changed since they were generated.
    #[must_use]
    pub fn with_freshness(mut self, freshness: Freshness) -> Self {
        self.freshness = Some(freshness);
        self
    }

    /// Sets what the docs leave out.
    #[must_use]
    pub fn with_uncovered(mut self, uncovered: Uncovered) -> Self {
        self.uncovered = uncovered;
        self
    }

    /// Sets the commits of the history that changed each file, by path, which rank the debt.
    #[must_use]
    pub fn with_churn(mut self, churn: HashMap<String, u32>) -> Self {
        self.churn = Some(churn);
        self
    }

    /// Reads the churn of [`Self::with_churn`] from the history of `HEAD` under the repository the
    /// docs were loaded from (one walk); left unset, with a warning, when it can't be read.
    #[must_use]
    pub fn with_history(self) -> Self {
        let Some(root) = self.repo_root.clone() else {
            return self;
        };
        tracing::info!("reading the git history that ranks the debt");
        match retrodoc_ingest::git_history::collect_history(&root) {
            Ok(history) => self.with_churn(
                history
                    .into_iter()
                    .map(|(path, h)| (path.display().to_string(), h.commit_count))
                    .collect(),
            ),
            Err(error) => {
                tracing::warn!(%error, "no git history: the debt counts no commit");
                self
            }
        }
    }

    /// Reads what the last `generate` saved under `.retrodoc/cache/` plus the
    /// collected `docs`, with the edits of `.retrodoc/edits.json` shown over it (none, with a
    /// warning, when the file can't be read), the features of no published domain (the
    /// "uncategorized" bucket's, those of a domain `domains.yaml` lacks or of no `domains.yaml`),
    /// their use cases and rules left out as the Markdown leaves them out. `None` before a first `generate` (no features saved);
    /// use cases not saved yet count as none. The items are not reconciled with
    /// the docs: [`Self::reconciled`] does it.
    ///
    /// # Errors
    ///
    /// The cache is of another format than this binary reads (`specs/cache-format.md`).
    pub fn load(repo_root: &Path, docs: &[ExistingDoc]) -> Result<Option<Self>, FormatError> {
        Self::load_with_edits(repo_root, docs, saved_edits(repo_root))
    }

    /// Reads what the last `generate` saved, as [`Self::load`] does, with `edits` shown over it in
    /// place of the saved ones: a reader that must fail on a file of edits it can't read loads it
    /// itself.
    ///
    /// # Errors
    ///
    /// As [`Self::load`].
    pub fn load_with_edits(
        repo_root: &Path,
        docs: &[ExistingDoc],
        edits: Edits,
    ) -> Result<Option<Self>, FormatError> {
        cache_format::check(repo_root)?;
        let Some(features) = retrodoc_core::artifacts::load_features(repo_root) else {
            return Ok(None);
        };
        // A feature is documented only under a published domain: the Markdown leaves the others
        // out (the bucket's, those of a domain `domains.yaml` lacks), so do the readers of the
        // docs, with their use cases and rules (WEB-125, EDM-7).
        let map = DomainMap::load(repo_root).unwrap_or_default();
        let (features, left_out): (Vec<Feature>, Vec<Feature>) = features
            .into_iter()
            .partition(|f| map.without_uncategorized().any(|d| d.slug == f.domain_slug));
        let unpublished = left_out
            .iter()
            .filter(|f| f.domain_slug != UNCATEGORIZED_SLUG)
            .count();
        if unpublished > 0 {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| {
                tracing::warn!(
                    "{unpublished} feature(s) belong to no published domain of `domains.yaml`: they \
                     are left out of the docs until a `retrodoc generate` writes their domain (EDM-9)"
                );
            });
        }
        // Their files are code no published domain holds (EDM-10).
        let mut no_domain: Vec<PathBuf> = map.uncategorized_paths().cloned().collect();
        let mut seen: HashSet<PathBuf> = no_domain.iter().cloned().collect();
        for path in left_out.iter().flat_map(|f| &f.source_paths) {
            if seen.insert(PathBuf::from(path)) {
                no_domain.push(PathBuf::from(path));
            }
        }
        let left_out: HashSet<String> = left_out.into_iter().map(|f| f.slug).collect();
        let mut use_cases = retrodoc_core::artifacts::load_use_cases(repo_root).unwrap_or_default();
        use_cases.retain(|u| !left_out.contains(&u.feature_slug));
        let glossary = Glossary::load(repo_root).unwrap_or_default();
        let mut rules = retrodoc_core::artifacts::load_rules(repo_root).unwrap_or_default();
        // A rule is `<feature-slug>-<n>`.
        rules.retain(|r| {
            !r.slug
                .rsplit_once('-')
                .is_some_and(|(f, _)| left_out.contains(f) && r.belongs_to_feature(f))
        });
        let uncovered = Uncovered {
            reconciliation: None,
            no_domain,
            skipped: Scope::load(repo_root)
                .map(|s| s.skipped)
                .unwrap_or_default(),
            coverage: BehaviourCoverage::load(repo_root),
        };
        let generated = Sections {
            domains: domain_models(&map, &features),
            features,
            use_cases,
        };
        // The index built once, over the sections as shown.
        let shown = edits::apply(generated.clone(), &edits);
        let mut loaded = Self::new(
            shown.domains,
            shown.features,
            shown.use_cases,
            glossary,
            docs,
        )
        .with_rules(rules)
        .with_freshness(Freshness::load(repo_root))
        .with_uncovered(uncovered)
        .with_repo_root(repo_root);
        loaded.generated = generated;
        loaded.edits = edits;
        loaded.map = map;
        Ok(Some(loaded))
    }

    /// Reconciles the items with the collected `docs` from the verdicts saved under the repository
    /// the docs were loaded from (no LLM call): what [`Uncovered::reconciliation`] holds; none with no
    /// collected doc.
    #[must_use]
    pub fn reconciled(mut self, docs: &[ExistingDoc]) -> Self {
        let Some(root) = self.repo_root.as_deref().filter(|_| !docs.is_empty()) else {
            return self;
        };
        self.uncovered.reconciliation = Some(self.reconcile(root, docs));
        self
    }

    /// The items reconciled with the collected `docs` from the verdicts saved under `root`, named
    /// as shown (SED-40).
    pub(crate) fn reconcile(&self, root: &Path, docs: &[ExistingDoc]) -> Reconciliation {
        let judgements = Judgements::load(root);
        if judgements.of_an_older_version() {
            static WARNED: std::sync::Once = std::sync::Once::new();
            WARNED.call_once(|| {
                tracing::warn!(
                    "the verdicts on the project docs were saved by an older version of retrodoc: they \
                     are not shown until the next `retrodoc generate` (REC-17)"
                );
            });
        }
        self.named_as_shown(reconcile(
            &self.map,
            // The verdicts were given on the generated text.
            &self.generated.features,
            &self.generated.use_cases,
            &self.rules,
            &retrodoc_ingest::doc_corpus::corpus(docs),
            &judgements,
        ))
    }

    /// `reconciliation` with the name of each domain, feature and use case as shown, edited.
    fn named_as_shown(&self, mut reconciliation: Reconciliation) -> Reconciliation {
        for item in &mut reconciliation.items {
            let mut parts = item.label.rsplit('/');
            let (last, before) = (parts.next().unwrap_or_default(), parts.next());
            let shown = match item.kind {
                ItemKind::Domain => self
                    .domains()
                    .iter()
                    .find(|d| d.slug == item.label)
                    .map(|d| &d.name),
                ItemKind::Feature => self
                    .features()
                    .iter()
                    .find(|f| f.slug == last && Some(f.domain_slug.as_str()) == before)
                    .map(|f| &f.name),
                ItemKind::UseCase => self
                    .use_cases()
                    .iter()
                    .find(|u| u.slug == last && Some(u.feature_slug.as_str()) == before)
                    .map(|u| &u.name),
                ItemKind::Rule => None,
            };
            if let Some(name) = shown {
                item.name.clone_from(name);
            }
        }
        reconciliation
    }

    /// Lets [`Self::source_access`] read the code under `repo_root`.
    #[must_use]
    pub fn with_repo_root(mut self, repo_root: &Path) -> Self {
        self.repo_root = Some(repo_root.to_path_buf());
        self
    }

    /// Where the docs were loaded from, `None` when they were not loaded from a repository.
    #[must_use]
    pub fn repo_root(&self) -> Option<&Path> {
        self.repo_root.as_deref()
    }

    /// The commits of the history that changed each file, by path; `None` when the history was
    /// not read.
    #[must_use]
    pub fn churn(&self) -> Option<&HashMap<String, u32>> {
        self.churn.as_ref()
    }

    /// The bounded access to the files the docs cite, `None` when the docs
    /// were not loaded from a repository.
    #[must_use]
    pub fn source_access(&self) -> Option<SourceAccess> {
        let root = self.repo_root.as_deref()?;
        Some(SourceAccess::new(root, self.cited_paths()))
    }

    /// The bounded access to the files the docs cite and to those of the code no doc covers
    /// ([`Uncovered::paths`]), for a human auditing the debt; `None` when the docs were not loaded
    /// from a repository.
    #[must_use]
    pub fn source_access_with_debt(&self) -> Option<SourceAccess> {
        let root = self.repo_root.as_deref()?;
        let paths = self.cited_paths().into_iter().chain(self.uncovered.paths());
        Some(SourceAccess::new(root, paths))
    }

    /// The files the docs cite: the source files of the features, the lines
    /// of the steps and the code evidence of the rules, repeats included.
    #[must_use]
    pub fn cited_paths(&self) -> Vec<String> {
        let features = self
            .shown
            .features
            .iter()
            .flat_map(|f| f.source_paths.iter());
        let steps = self
            .shown
            .use_cases
            .iter()
            .flat_map(|u| &u.steps)
            .flat_map(|s| s.source_refs.iter().map(|r| &r.path));
        let code = self
            .rules
            .iter()
            .flat_map(|r| &r.evidence)
            .filter_map(|e| match e {
                RuleEvidence::Code { source } => Some(&source.path),
                _ => None,
            });
        features.chain(steps).chain(code).cloned().collect()
    }

    /// The domains as shown, edited.
    #[must_use]
    pub fn domains(&self) -> &[Domain] {
        &self.shown.domains
    }

    /// The features as shown, edited.
    #[must_use]
    pub fn features(&self) -> &[Feature] {
        &self.shown.features
    }

    /// The use cases as shown, edited.
    #[must_use]
    pub fn use_cases(&self) -> &[UseCase] {
        &self.shown.use_cases
    }

    /// The sections as shown, edited.
    #[must_use]
    pub fn sections(&self) -> &Sections {
        &self.shown
    }

    /// The sections as the run generated them, no edit applied.
    #[must_use]
    pub fn generated(&self) -> &Sections {
        &self.generated
    }

    /// The domains of the run as clustered; none when the docs were not loaded from a run.
    #[must_use]
    pub fn domain_map(&self) -> &DomainMap {
        &self.map
    }

    /// The edits shown over the sections, those of sections the docs don't hold included.
    #[must_use]
    pub fn edits(&self) -> &Edits {
        &self.edits
    }

    #[cfg(test)]
    pub(crate) fn features_mut(&mut self) -> &mut [Feature] {
        &mut self.shown.features
    }

    #[must_use]
    pub fn rules(&self) -> &[BusinessRule] {
        &self.rules
    }

    #[must_use]
    pub fn glossary(&self) -> &Glossary {
        &self.glossary
    }

    #[must_use]
    pub fn index(&self) -> &SearchIndex {
        &self.index
    }

    /// `None` when the docs were built without it (tests).
    #[must_use]
    pub fn freshness(&self) -> Option<&Freshness> {
        self.freshness.as_ref()
    }

    /// What the docs leave out; nothing when the docs were built without it (tests).
    #[must_use]
    pub fn uncovered(&self) -> &Uncovered {
        &self.uncovered
    }

    /// The features of the domain `slug`, in order.
    pub fn features_of<'a>(&'a self, slug: &'a str) -> impl Iterator<Item = &'a Feature> + 'a {
        self.shown
            .features
            .iter()
            .filter(move |f| f.domain_slug == slug)
    }

    /// The use cases of the feature `slug`, in order.
    pub fn use_cases_of<'a>(&'a self, slug: &'a str) -> impl Iterator<Item = &'a UseCase> + 'a {
        self.shown
            .use_cases
            .iter()
            .filter(move |u| u.feature_slug == slug)
    }
}

/// The edits saved under `repo_root`, none, with a warning, when the file can't be read.
pub(crate) fn saved_edits(repo_root: &Path) -> Edits {
    edits::load(repo_root).unwrap_or_else(|error| {
        tracing::warn!("the docs are shown as generated, with no edit: {error}");
        Edits::default()
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use retrodoc_core::artifacts::{BehaviourCoverage, DomainCluster, DomainMap, Scope};
    use retrodoc_core::model::Feature;
    use retrodoc_core::reconcile::Status;
    use retrodoc_ingest::existing_docs::ExistingDoc;

    use super::GeneratedDocs;

    fn saved_run() -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        retrodoc_core::artifacts::save_features(
            root,
            &[Feature {
                back_office: false,
                technical: false,
                slug: "pay-invoice".into(),
                domain_slug: "billing".into(),
                name: "Pay an invoice".into(),
                description: String::new(),
                source_paths: vec!["app/pay.rb".into()],
                entry_points: Vec::new(),
                confidence: None,
            }],
        )
        .unwrap();
        let cluster = |slug: &str, paths: &[&str]| DomainCluster {
            slug: slug.into(),
            name: slug.into(),
            paths: paths.iter().map(PathBuf::from).collect(),
            ..DomainCluster::default()
        };
        DomainMap {
            domains: vec![
                cluster("billing", &["app/pay.rb"]),
                cluster("uncategorized", &["lib/odd.rb"]),
            ],
        }
        .save(root)
        .unwrap();
        Scope {
            max_files: 1,
            analysed: 1,
            skipped: vec!["vendor/big.rb".into()],
        }
        .save(root)
        .unwrap();
        BehaviourCoverage {
            unplaced_entry_points: vec!["app/admin.rb#purge".into()],
            technical_support: vec!["lib/util.rb".into()],
            ..BehaviourCoverage::default()
        }
        .save(root)
        .unwrap();
        dir
    }

    #[test]
    fn the_load_keeps_what_the_docs_leave_out() {
        let dir = saved_run();
        let docs = GeneratedDocs::load(dir.path(), &[]).unwrap().unwrap();
        let uncovered = docs.uncovered();
        assert_eq!(uncovered.no_domain, [PathBuf::from("lib/odd.rb")]);
        assert_eq!(uncovered.skipped, [PathBuf::from("vendor/big.rb")]);
        let coverage = uncovered.coverage.as_ref().unwrap();
        assert_eq!(coverage.unplaced_entry_points, ["app/admin.rb#purge"]);
        assert_eq!(coverage.technical_support, [PathBuf::from("lib/util.rb")]);
        assert_eq!(uncovered.reconciliation, None, "no collected doc");
    }

    #[test]
    fn the_load_reconciles_the_items_with_the_collected_docs() {
        let dir = saved_run();
        let collected = [ExistingDoc {
            path: "README.md".into(),
            content: "# Shipping\n\nParcels leave on Monday.\n".into(),
        }];
        let docs = GeneratedDocs::load(dir.path(), &collected)
            .unwrap()
            .unwrap()
            .reconciled(&collected);
        let reconciliation = docs.uncovered().reconciliation.as_ref().unwrap();
        let feature = reconciliation
            .items
            .iter()
            .find(|i| i.label == "billing/pay-invoice")
            .unwrap();
        assert_eq!(feature.status, Status::Undocumented);
    }

    // spec: SED-40 (internal: the web debt reads this reconciliation; a judged verdict needs an LLM run through the binary)
    #[test]
    fn the_reconciled_items_take_the_edited_names_and_keep_their_verdicts() {
        let dir = saved_run();
        let root = dir.path();
        retrodoc_core::artifacts::save_use_cases(
            root,
            &[retrodoc_core::model::UseCase {
                entry_points: Vec::new(),
                primary_actor: None,
                narrative: None,
                business_language: None,
                slug: "by-card".into(),
                feature_slug: "pay-invoice".into(),
                name: "Pay by card".into(),
                description: String::new(),
                steps: Vec::new(),
                diagram_mermaid: None,
                confidence: None,
                narrative_check: None,
            }],
        )
        .unwrap();
        std::fs::write(
            root.join(".retrodoc/edits.json"),
            r#"{"version":1,"edits":[
                {"kind":"domain","id":"billing","name":"Accounts","author":null,
                 "edited_at":"2026-11-19T10:00:00Z","fingerprint":"f"},
                {"kind":"feature","id":"pay-invoice","name":"Settle a bill","author":null,
                 "edited_at":"2026-11-19T10:00:00Z","fingerprint":"f"},
                {"kind":"use_case","id":"pay-invoice/by-card","name":"Settle with a card","author":null,
                 "edited_at":"2026-11-19T10:00:00Z","fingerprint":"f"}]}"#,
        )
        .unwrap();
        let collected = [ExistingDoc {
            path: "README.md".into(),
            content: "# Pay an invoice\n\nCustomers pay an invoice.\n".into(),
        }];

        let docs = GeneratedDocs::load(root, &collected)
            .unwrap()
            .unwrap()
            .reconciled(&collected);

        let item = |docs: &GeneratedDocs, label: &str| {
            let items = &docs.uncovered().reconciliation.as_ref().unwrap().items;
            let item = items.iter().find(|i| i.label == label).unwrap();
            (item.name.clone(), item.status)
        };
        assert_eq!(item(&docs, "billing").0, "Accounts");
        assert_eq!(
            item(&docs, "billing/pay-invoice"),
            ("Settle a bill".to_string(), Status::Matched),
            "the verdict of the generated name"
        );
        assert_eq!(
            item(&docs, "billing/pay-invoice/by-card").0,
            "Settle with a card"
        );
        let unedited = docs.with_edits(crate::edits::Edits::default());
        assert_eq!(item(&unedited, "billing/pay-invoice").0, "Pay an invoice");
    }

    // spec: SED-29 (internal: the load both servers share; their warning goes to the log)
    #[test]
    fn a_file_of_edits_that_cannot_be_read_shows_the_docs_as_generated() {
        let dir = saved_run();
        std::fs::write(dir.path().join(".retrodoc/edits.json"), "{ not json").unwrap();

        let docs = GeneratedDocs::load(dir.path(), &[]).unwrap().unwrap();

        assert_eq!(docs.features()[0].name, "Pay an invoice");
        assert_eq!(docs.edits().edits(), []);
    }
}
