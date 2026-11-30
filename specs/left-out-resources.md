---
id: LOR
status: accepted
adrs: [0020]
---

# Resources the domains left out

## Intent

The domains pass groups the resources of the application surface into business domains in one call; a resource
that call leaves out went to the `uncategorized` bucket, whose features are generated and paid for but never
documented. A second short call places what was left out among the domains found, so that a business object reaches
the docs and only what serves no business domain stays in the bucket.

## Requirements

### Behaviour

- **LOR-1** (deterministic) A resource the clustering answer leaves out, and that the placement call places in a
  domain the clustering answer named, must be saved in that domain of `domains.yaml`, with its files, and not in
  `uncategorized`.
- **LOR-2** (deterministic) A resource that neither the clustering answer nor the placement call places in a named
  domain must be saved in `uncategorized`, as before.
- **LOR-3** (deterministic) When the clustering answer leaves no resource out, the domains pass must make no
  placement call.

### Contract

- **LOR-4** (deterministic) The placement call must be shown only the resources left out and the named domains (slug,
  name, description, the resources the clustering gave them), never `uncategorized`.
- **LOR-5** (deterministic) A placement that names a resource not left out, or a domain the clustering did not name,
  must leave the resource it names where it was.
- **LOR-6** (deterministic) An unreadable placement answer must leave every left-out resource in `uncategorized`,
  the domains saved and the run going on.
- **LOR-7** (deterministic) When the clustering answer names no domain, the domains pass must make no placement call.
- **LOR-8** (deterministic) A rerun with the same surface, brief and model must reuse the saved domains, the
  placements included, and make neither the clustering nor the placement call.
- **LOR-9** (deterministic) A change of the placement request (its system prompt, answer schema or fixed texts) must
  redo the domains pass once.
- **LOR-10** (deterministic) A resource the clustering answer places in a domain it calls `uncategorized` must be
  offered to the placement call as a left-out resource.
- **LOR-11** (deterministic) A placement must find its domain by the slug folded as the clustering's slugs are, or
  else by the name of the domain.
- **LOR-12** (deterministic) The placement call must be given the human corrections of the domains the clustering
  call is given.

## Scenarios

- **LOR-H1** (happy; LOR-1, LOR-4) Given a surface whose resources `feed`, `entry` and `category`, and a clustering
  answer that names the domains `subscriptions` (`feed`) and `reading` (`entry`) and leaves `category` out, when the
  placement call places `category` in `subscriptions`, then `domains.yaml` lists `category` and its files under
  `subscriptions` and holds no `uncategorized` domain.
- **LOR-H2** (happy; LOR-3) Given a clustering answer that places every resource, when the domains are built, then one
  call is made.
- (LOR-2) Given `category` and `ui handler` left out, when the placement call places only `category`, then
  `ui handler` alone is in `uncategorized`.
- (LOR-5) Given a placement of `category` into `billing`, a slug the clustering did not name, then `category` stays in
  `uncategorized`; a placement of `feed`, which the clustering already placed, leaves `feed` in its domain.
- (LOR-10) Given a clustering answer that puts `webhook` in a domain it calls `uncategorized`, then the placement call
  is shown `webhook` and may place it in a named domain.
- (LOR-11) Given the domain `billing` named `Billing`, a placement into `Billing` or into `BILLING` places the resource
  in `billing`.
- (LOR-6) Given a placement answer that is not JSON, or JSON with no `placements`, then the left-out resources are in `uncategorized` and the
  domains are saved.
- (LOR-7) Given a clustering answer with no usable domain, then every resource is in `uncategorized` and no
  placement call is made.
- (LOR-8) Given a run whose placement call placed `category`, when the run is made again unchanged, then no call is
  made and `category` is still in its domain.

## Non-goals

- The entities the clustering leaves out: they stay in `uncategorized`, where they cost no feature.
- Folding the synonyms of a resource (`entry`, `entries`) before the clustering call.
- Keeping the clustering answer from being cut: the retry of an unreadable answer is unchanged.
- Which domain the placement call picks, or that it places a resource that names a business object: that depends on
  the model, measured by the replays of the domains pass, not required here.
- The estimate of the domains pass: a fixed pass, its bounds come from the measured table of ratios (`specs/run-estimate.md`).
- The domains built from the bounded contexts (`domains_from = "contexts"`), which have no clustering call.
