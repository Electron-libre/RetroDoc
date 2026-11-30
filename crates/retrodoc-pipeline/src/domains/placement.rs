//! The placement of the resources the clustering of the surface left out (`specs/left-out-resources.md`): one
//! short call shown the named domains and the left-out resources only, each placed in the domain it serves, or
//! left out when it serves none. What it does not place goes to the uncategorized domain, whose features are never
//! documented.

use std::fmt::Write as _;

use retrodoc_llm::LlmProvider;
use serde::Deserialize;

use super::{DomainCluster, UNCATEGORIZED_SLUG};
use crate::brief::ProductBrief;
use crate::error::PipelineError;
use crate::naming::normalize;
use crate::request::Request;
use crate::surface::Resource;

const PLACEMENT_SYSTEM_PROMPT: &str = "You are analyzing a software application whose resources (what \
users and systems can do, grouped by the business object they act on) were grouped into business domains. \
Some resources were left out of that grouping. Place each left-out resource in the domain it serves most, \
by the slug of that domain. Leave out a resource that serves no business domain (technical plumbing). Copy \
the resource names and the domain slugs verbatim from the lists. Reply with ONLY a single JSON object, no \
prose and no Markdown code fence, matching this shape: \
{\"placements\":[{\"resource\":\"...\",\"domain\":\"slug\"}]}.";

const DOMAINS_HEADER: &str = "Business domains:\n";
const LEFT_OUT_HEADER: &str = "\nResources left out (entry points by business object):\n";

pub(super) static REQUEST: Request<RawPlacements> =
    Request::new(PLACEMENT_SYSTEM_PROMPT, &[DOMAINS_HEADER, LEFT_OUT_HEADER]);

/// `placements` is required: an answer of another shape is unreadable, so asked once more.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct RawPlacements {
    placements: Vec<RawPlacement>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct RawPlacement {
    resource: String,
    domain: String,
}

fn placement_prompt(
    domains: &[&DomainCluster],
    left: &[&Resource],
    brief: &ProductBrief,
    corrected: &str,
) -> String {
    let mut prompt = brief.prompt_head();
    prompt.push_str(DOMAINS_HEADER);
    for domain in domains {
        let resources: Vec<String> = domain
            .resources
            .iter()
            .map(|r| format!("\"{r}\""))
            .collect();
        let _ = writeln!(
            prompt,
            "- \"{}\" ({}): {} Resources: {}",
            domain.slug,
            domain.name,
            domain.description,
            resources.join(", ")
        );
    }
    prompt.push_str(LEFT_OUT_HEADER);
    for resource in left {
        let _ = writeln!(
            prompt,
            "- \"{}\" ({} entry point(s) with the actions: {})",
            resource.name,
            resource.entry_count,
            resource.verbs.join(", ")
        );
    }
    prompt.push_str(corrected);
    prompt
}

/// Asks where the `left` resources go among the named `domains` (the uncategorized one never shown nor
/// placed into), the human corrections of the domains (`corrected`, the part the clustering prompt ends with)
/// given too, and returns, for each resource placed, the index of its domain in `domains`. A placement of a
/// resource not in `left`, into a domain not named, or of a resource placed already, is dropped at info; an
/// unreadable answer places nothing. No call when nothing is left out or no domain is named.
///
/// # Errors
///
/// Returns an error only if the LLM call itself fails.
pub(super) async fn place_left_out<'a>(
    domains: &[DomainCluster],
    left: &[&'a Resource],
    brief: &ProductBrief,
    corrected: &str,
    llm: &dyn LlmProvider,
) -> Result<Vec<(usize, &'a Resource)>, PipelineError> {
    let named: Vec<&DomainCluster> = domains
        .iter()
        .filter(|d| d.slug != UNCATEGORIZED_SLUG)
        .collect();
    if left.is_empty() || named.is_empty() {
        return Ok(Vec::new());
    }
    let prompt = placement_prompt(&named, left, brief, corrected);
    let Some(raw) = REQUEST
        .ask(
            llm,
            &prompt,
            "placement of the resources left out of the domains",
        )
        .await?
    else {
        return Ok(Vec::new());
    };

    let mut placed: Vec<(usize, &Resource)> = Vec::new();
    for placement in raw.placements {
        let key = normalize(&placement.resource);
        let resource = left.iter().find(|r| normalize(&r.name) == key);
        // The slug folded as the clustering's were, else the name of the domain.
        let slug = crate::features::slugify(&placement.domain);
        let name = normalize(&placement.domain);
        let domain = domains.iter().position(|d| {
            d.slug != UNCATEGORIZED_SLUG && (d.slug == slug || normalize(&d.name) == name)
        });
        match (resource, domain) {
            (Some(resource), Some(domain))
                if !placed.iter().any(|(_, r)| normalize(&r.name) == key) =>
            {
                placed.push((domain, resource));
            }
            _ => tracing::info!(
                resource = %placement.resource,
                domain = %placement.domain,
                "placement of a resource not left out, placed already or into no named domain, dropped"
            ),
        }
    }
    tracing::info!(
        placed = placed.len(),
        left_out = left.len(),
        "resources left out of the domains placed"
    );
    Ok(placed)
}
