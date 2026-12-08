# Changelog

The notable changes of each version, newest first ([Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
[Semantic Versioning](https://semver.org/)). Each section is written by `cardinal run release <version>` from the commits,
then reread before the release is committed.

## [0.16.0] - 2026-12-08

### Milestones

- A web interface that reads first and reviews fast

### Added

- show the review form of a section in a panel after its content
- give every row of the debt list one layout
- offer only the kinds of the run in the debt filter
- review the debt in place, item after item
- show the rules of a section as rows grouped by kind
- show the scores that need attention, on one legend
- fold the header into menus and the tree on a narrow window

### Fixed

- keep the content readable beside the review panel
- name the Open action of a debt row and hide its gauge
- say a save on the debt page above its list
- frame the fields at a 3:1 contrast and no text under 12 px
- keep the grids wide and every confidence badge on its level

## [0.15.0] - 2026-12-01

### Milestones

- A public beta

### Added

- show the RetroDoc logo in the header and as the page icon
- name RetroDoc in the header and scroll wide tables in place
- read the actors page actor by actor
- link each actor of a domain map to its section
- measure the mix of codegraph edges and the lexical follow
- resolve the references of Python files
- resolve the references of Ruby files
- follow the resolved references in slices
- cut the slices of the passes along resolved references
- give each actor a page of its own
- take the sections a human settled out of the debt
- list the sections a human settled under "Fixed"
- give the use cases pass the human corrections
- give the features pass the human corrections
- give the domains pass the human corrections
- save the edit and the review of a section together
- review and correct a section in one form
- unfold the text of a section marked wrong
- keep the saved slug of a use case written again
- keep the saved slug of a feature written again
- keep the saved slug of a domain written again
- settle a disputed section and propose a verdict
- settle a section with the agent from its form
- fill the section form with the verdict the agent proposes
- estimate the units a review marked wrong asks again
- count the units pending reviews ask in the estimate
- confirm an outdated edit from the form of its section
- write the proposal of a settling for the reader
- log the calls and tokens of each settling question
- log the tool calls of each settling question
- let a settling propose in the last request of a question
- propose a corrected section as validated
- say under the statuses of a form what each one means
- accept a partial correction proposed as wrong
- log why each proposal of a settling question was refused
- state the rules of a proposal in the schema of its tool
- let the comment of a proposal hold 600 characters
- keep and print the judge's rating of each batch
- mark a rating of the narratives off the self-rated score
- rate again a batch of narratives flipped to technical
- count the reviews of a tester as anonymous feedback
- write the reviews as feedback with retrodoc feedback
- install a released retrodoc in one command with install.sh
- say what to do on a missing, refused or broke API key
- stop the run on a refused key or no credit left
- refuse a directory that is not the root of a Git repository
- hold each call to a token cap set on the tracker
- cap the tokens of a command with --token-cap or token_cap
- end a chat on the refusal of its token cap
- write the measured model of the provider at init
- place the resources the domains left out in a domain
- write deepseek-flash with its thinking off at init

### Fixed

- list only the actors of the use cases of the run
- resolve wildcard imports and name modules without guessing
- settle the review of the page of an actor
- compare the dates of a review and an edit as instants
- keep the corrections of features under --force
- compare the section form with the text its page showed
- match saved slugs only to the same section
- show settling refusals and keep the settled section in view
- settle the review findings of the estimate of reviews
- keep the outdated mark of a field a save leaves untouched
- keep an edit another page saved when a field is left untouched
- source a proposal from its evidence, log each settle question
- end the last request of a settling on the demand of the verdict
- unfold the fields of a section when validated is chosen
- log a refused proposal as its call was checked
- name the runs whose rating of the narratives is left out
- settle the high review of the re-rating of a flipped batch
- settle the high review of the hidden runs with lists
- refuse feedback over unreadable edits or the human work
- settle the review of the first-run errors
- settle the review of the token cap
- read a configured docs path whatever the case of its name
- read every case variant of a configured docs path
- name the key, model and provider of the other provider in hints
- place what the model leaves in its own bucket too
- leave the uncategorized bucket out of the readers of the docs
- scope the uncategorized rule to the pages of the last run
- show the remote images of the docs as links
- set a Content-Security-Policy on every response
- keep the ask page and the remote images whole under the policy
- keep the filled-in effort with the model it goes with
- keep the key variable of [llm] for a pass on its provider
- make the key variable of a pass follow its endpoint
- send no key of [llm] to the own server of another provider
- keep the domain of a pending context with saved features
- keep the domain of edited contexts only, once each

## [0.14.0] - 2026-11-23

### Milestones

- The readers of the docs out of the pipeline

### Added

- hide the intent files of hidden.txt in the hidden series
- add the Vingilot reference, checked by its author
- write and print one debt report, built from the docs as shown
- record the format of the cache and refuse another in the readers
- refuse a cache of another format in generate before any write
- compare the slices and routes of codegraph in parsed_slices
- check and record the cache format in the single-pass commands
- move an older cache aside on generate --force
- record the fingerprint parts of the doc verdicts

### Fixed

- keep hide-intent inside the clone, fail on a bad list
- name the reconciled items as shown in the read model too
- read a cache with no artifact in any format
- count the codegraph routes once each in parsed_slices
- keep a cache format stamp true through stops and --force
- show the verdicts of an older reconciliation file again
- read the progress files as strictly as the pipeline
- refuse a cache of another format in scan and benchmark
- check the format before the config in scan

## [0.13.0] - 2026-11-07

### Milestones

- A web interface that invites to act

### Added

- screenshot every page of the web interface, design variables
- one set of components for every page of the web interface
- show that a form is being sent
- show why a form was refused beside its fields
- say that a review or an edit was saved
- make the question field of the ask page a composer
- suggest questions on an empty ask conversation
- make the debt and rules filters chips that apply on change
- compare two runs of the history from the runs table
- search the docs as the query is typed, in a panel under it
- drive the search panel from the keyboard
- put the review and edit actions under a section heading
- offer to review or edit a section from its debt item
- lead the home page to the debt and explain an empty run
- render the narrative of a use case as Markdown
- preview the narrative of a use case as it is typed
- confirm before an edit is reverted
- set the headings of a narrative under its section
- lead the relative links of a narrative to the collected docs

### Fixed

- take the narrow screenshots at their real width, with the empty state of every page
- swap only the error answers that name their swap
- keep the reader's place and touch keyboards in the composer
- answer the history swap with its fragment and keep the focus
- keep the search panel closed once dismissed and its state true
- name the debt actions and drop the dead ends of the review
- quiet the review and edit actions of the debt rows
- confirm the revert from the form and keep errors on preview
- keep the email autolinks and encoded dots of a narrative

## [0.12.0] - 2026-11-06

### Milestones

- Ask the documentation in the web interface

### Added

- `retrodoc ui --ask` serves an ask page that questions the docs like `chat`, each answer with its sources linked to
  their pages and its warnings
- the ask page shows each tool call of the agent as it runs, then the calls and tokens of the question and of the
  conversation

### Fixed

- the ask page stays responsive while a question runs, and its sessions stay apart
- a question of the ask page ends with an exchange when its stream breaks or its task stops, and keeps its session

## [0.11.0] - 2026-11-06

### Milestones

- Ask the documentation

### Added

- let a provider offer tools and read the calls of the model
- answer a question with a bounded loop over the read tools
- list the sources of an answer, checked against the tools
- answer a question about the application with retrodoc ask
- warn of the low confidence and stale code of the sources
- check a question set of retrodoc ask on linkding
- ask the question set with and without the code tools
- judge "not documented" by the LLM, measure ask on linkding
- give the reasoning of a thinking model back with its calls
- bound the tool results of ask and fold its last request
- keep the earlier questions of a conversation
- add retrodoc chat over the conversation of the agent
- give back the reasoning of OpenRouter and Ollama

### Fixed

- read the odd tool calls of a server safely
- keep as sources only what a tool showed, read spans whole
- keep the judgements of ask answers sound on failures
- report a refusal of the tools at once, without the fallback
- tell a refusal of the tools from other errors naming them
- send the last request of ask as one user message
- lower the budget of the tool results of ask to 40000
- end retrodoc chat on Ctrl-C with the recap of its calls

## [0.10.0] - 2026-11-05

### Milestones

- Edit the docs
- Pre-run cost estimate

### Added

- store the human edits of the docs sections
- show the human edits over the generated sections
- render the human edits in the written docs
- show an edit saved while the servers run
- list an edit outdated by a later run in the debt
- say in the answers when a section is a human edit
- show the human edit of a section on its page
- edit a section from its page with an htmx form
- mark edited sections in lists and fold their generated text
- mark the edited sections in the rendered Markdown
- measure the calls and tokens of each pass per unit of input
- keep the measured ratios of each pass for the estimate
- measure the cost of each pass per source file
- estimate the calls and tokens of a run before it
- print the estimate of a generate before its first call
- save the estimate of a generate with its run
- set each pass of the recap against its estimate
- report how the saved estimates of the measured runs held

### Fixed

- keep the layout of the files of reviews and edits
- refuse unreadable edits before a run and ignore blank fields
- name only the fields an edit changes as shown
- clean the generated text too before comparing an edit
- keep the mark of an edit on one line
- refuse a measured run whose artifacts are not its own
- estimate the files and models a generate really uses
- keep the estimate comparison honest
- estimate the joint reading of the business files
- turn the joint reading off when its two models differ
- show the passes the estimate leaves out in the recap
- estimate and open only the passes of the run path
- open only the providers of the passes the run calls

## [0.9.0] - 2026-11-05

### Milestones

- Human review of the docs

### Added

- store the human reviews of the docs sections
- show the human review of each section on its page
- review a section from its page with an htmx form
- count the human reviews in the debt of the docs
- count the human reviews in the debt of the run snapshot
- show the share of the reviewed sections on the audit page
- list the sections marked wrong in the debt report
- give the human review of a section in the MCP answers
- tell a review outdated when its section or files changed
- keep an outdated validation in the debt and say outdated
- flag an outdated review on its page and in the lists
- say an outdated review in the answers of the sections

### Fixed

- keep every review a save of the web interface makes
- keep the review form whole when a save fails
- keep the review answers off the async threads and on one line
- read only the cited files to tell a review outdated

## [0.8.0] - 2026-11-04

### Milestones

- Run history

### Added

- build and store a snapshot of the figures of a run
- save the snapshot of the run at the end of generate
- compute the difference between two saved runs
- compare two saved runs on a history page
- show the trends of the saved runs on the audit page
- draw a line chart per score of the audit trends

### Fixed

- write a snapshot atomically, with the commit the run read
- tell runs apart and round falls on the history page
- round the trends like the badges and cut a time on a character

## [0.7.0] - 2026-11-04

### Milestones

- Release and code hygiene
- Measured quality at the current code
- Explore the documentation debt and audit it

### Added

- reject wrong judge pairs and count the unaudited ones
- set aside the features the features pass marks technical
- check the evidence of the benchmark reference
- ask the map of the contexts at temperature 0
- leave the technical files out of the map of the contexts
- keep the slugs of the contexts a forced map matches
- merge the one-file contexts of the map
- leave the domains with no feature out of the docs
- count only the domains a feature belongs to
- spread the files of a layer context to their users
- spread the catch-all contexts of the map
- propose the saved support to a forced map call
- pair the unpaired items with the covered reference ones
- add the judge's second call to a saved judgement
- list the debt of the docs as typed items
- show the debt of the docs on a filterable page
- give the figures of the audit of the docs
- show an audit dashboard of the docs
- keep what the docs leave out in the read model
- list the code no doc covers and the project docs in the debt
- show the code no doc covers and the project docs in the debt
- rank the debt items by weakness, churn and entry points
- show the priority of each debt item, churn read at start
- weigh the debt items by kind, commits of the busiest file

### Fixed

- resolve an id only when every segment given matches
- make the docs builders order-free and the lookups linear
- keep the source access through From and share the use case id
- share one list item and keep it on one line
- show an inverted line range with the lower line first
- fail the render when two items fold into one path
- order the cited lines once for the docs, MCP and web
- resolve a business path with a trailing slash to its file
- resolve a trailing-slash file the same way when reading
- report the released version 0.6.0 and guard it
- read the newest changelog heading whatever its form
- correct the judge audit of the benchmark baseline
- refuse a pair both kept and rejected in matches.yaml
- lint the default build of the pipeline, one judgement path
- keep external exchanges out of the technical features
- treat operations commands and jobs as technical features
- keep slice merges of technical features in the docs
- make the reference evidence check refuse stale inputs
- keep the one-file entry point contexts of the map
- tie the number of domains to the scoring version
- place each file of a layer context once, before the split
- stamp version 4 on a run judged without the second call
- count the debt items at each request of the home page
- correct the figures of the audit dashboard
- correct the debt view of the code after review
- count no commit for a debt item whose feature left the run
- make the scenarios of the debt priority reachable and tested

## [0.6.0] - 2026-11-02

### Milestones

- Web interface for a first-time reader
- Docs in the reader's language

### Added

- print the whole request of the reading passes
- print the whole request of the other LLM passes
- judge the saved rules again on a judgement change
- follow renames in the history of a cited file
- name the documented application in the web interface
- open the home page on where to start reading
- group the header links by how a reader uses them
- link each use case to its neighbours in its feature
- dress the interface in the Meta Lambda charter and credit
- draw the domains as a map linked by their shared concepts
- draw the map of a domain with its actors and concepts
- write the generated docs in the language of the config
- match doc sections by the identifiers of an item
- warn when no doc section matches in another docs language
- write the fixed text of the docs in French
- write the frame of the pages in the language of the docs
- write the pages of the items in the language of the docs
- remove the pages no run produces any more
- find the language tag from native names and regional tags

### Fixed

- follow exact renames on big moves and skip empty files
- log the ignored business paths at info
- read text-only steps and drop empty use cases at info
- warn only of what the surface passes really lose
- keep the saved order of the features a rerun reuses
- keep the saved feature order in the partial saves
- write a saved brief again when the docs language changed
- search routes without their verbs in the reconciliation
- remove the stale pages safely
- read a region only as two letters or three digits

## [0.5.0] - 2026-11-02

### Milestones

- Browse the docs in a web interface

### Added

- serve the domains of the last run in a local web interface
- add the ui command to browse the docs in a browser
- show the page of a domain with its existing docs
- show the page of a feature
- show the page of a use case with its diagram drawn
- show the cited code of a file with its history
- show the tree of the source files with their citations
- show the collected docs of the repository as pages
- show the glossary with the use cases of each concept
- search the docs from every page
- list the business rules with filters by kind and place
- show which actors take part in the use cases of each feature

### Fixed

- refuse foreign hosts and keep the pages off the async workers
- show the rationale of the rules and encode the doc links
- refuse a range past the end and link to the next lines
- strip doc front matter and answer htmx with no run
- keep the whole page on an htmx history restore

## [0.4.0] - 2026-11-01

### Milestones

- Business rules quality

### Added

- replay the rules judgement on the rules a run stated
- show the rules judgement what is not business
- give the rules replay the put-backs of the source run
- leave out of the search the entries sharing only common words

### Fixed

- give the rules replay the evidence generate gives
- read only the [rules] of the source run for the put-backs
- name the unknown words in the not-documented search answer
- keep every name of the prompts and lists on one line

## [0.3.0] - 2026-10-30

### Milestones

- A large application, one bounded context at a time

### Added

- `contexts` warns of each context left over the size limit with its file count and the reason it was not split.

### Fixed

- The actors pass reads every authorization file within its budget, a long one as an excerpt, and names the files
  the budget leaves out.
- The authorization code sent to the actors pass stays within its budget, markers of the excerpts included.
- Each context slug stays unique across a split level.

## [0.2.0] - 2026-10-30

### Milestones

- Language and framework agnostic

### Added

- `scan` and `roles` count the files of the languages `roles.yaml` promotes to source.
- The files no rule of `roles.yaml` matches get a role from their paths, in one more call.

### Fixed

- The roles given to the unmatched files are kept out of `roles.yaml`.
- Templates, markup, stylesheets and data are never promoted to source; only the denied extensions a file holds are
  reported.
- Singular, BDD and Android variant test layouts are read as tests.
- Blade, PHP and Drupal view templates (`.blade.php`, `.html.php`, `.tpl.php`) and CakePHP `.ctp` templates are
  kept out of the source files.

## [0.1.0] - 2026-10-30

### Milestones

- Foundation
- Repo map
- Domains
- Features, use cases and diagrams
- Confidence and debt report
- Writing and CLI ergonomics
- Business-level documentation
- Scalability and cost control
- MCP server over the generated docs
- Top-down redesign

First numbered release.
