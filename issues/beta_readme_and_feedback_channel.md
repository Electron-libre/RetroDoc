---
priority: high
depends_on: [beta_on_other_stacks, prebuilt_binaries, export_the_reviews_as_feedback]
why: 'the README is the only guide of a tester and the channel is where the feedback lands; the beta opens with them'
---
# Write the README of the beta and open a feedback channel

# Goal
The README says "Status: v1 (MVP)", installs from source, gives no typical token volume or duration, and does not say that the
code of the application is sent to the LLM provider. The GitHub repository has issues but no template and no
discussions. Expected: a README of the beta (status, install, supported stacks, typical token volume and duration, known
limits, what leaves the machine), issue templates for a bug, docs found wrong and docs found useless, discussions
open, and the way to attach the feedback file.

# Findings
* 2026-11-30: `gh repo view`: public, issues on, discussions off; no `.github/ISSUE_TEMPLATE`.
* 2026-11-30: the README names OpenRouter and DeepSeek and the local `base_url`, but not what is sent to them.

# Approach
1. "What leaves your machine": the files and history excerpts sent per pass, to which provider, and the local
   `base_url` as the alternative.
2. The supported stacks and token volumes from `beta_on_other_stacks`, the tokens left to convert by the tester at the
   prices of their plan; the install from `prebuilt_binaries`; the feedback file from
   `export_the_reviews_as_feedback`.
3. The issue templates and the discussions (a repository setting the user changes).

# Milestone
A public beta

# Resources
* `README.md`, `PRODUCT.md` (Scope of v1, Risks), `docs/tutorial.md`, skill `update-docs`.

# Hints
* Name no private application; the figures of a large private one are given generically.
