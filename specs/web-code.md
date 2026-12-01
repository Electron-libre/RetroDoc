---
id: WCD
status: accepted
adrs: [0016, 0039]
---

# Code, files and collected docs in the web interface

## Intent

The code pages of `retrodoc ui` show whoever takes an application over the source files the docs cite, the
lines a citation names and what cites them, the files page which files of the run the docs cover, and the docs
pages the Markdown docs of the repository the run reads.

## Requirements

### Behaviour

- **WCD-1** (deterministic) The files page, `/files`, must show the tree of the source files of the last run (those
  whose hash it recorded, those the docs cite and those the debt page lists), each directory with the number of its
  files cited out of its files, each file with the number of features, use cases and rules that cite it.
- **WCD-2** (deterministic) On the files page, a cited file must be a link to its page.
- **WCD-3** (deterministic) The page of a file the docs cite, `/code/<path>`, must show its lines numbered, within the
  window `read_source` serves: from the first line, 200 lines by default and 400 at most, a line longer than 400
  characters cut.
- **WCD-4** (deterministic) With `?lines=<start>-<end>` (or `?lines=<start>`), the page of a file must show its lines
  from 10 before `start` to 10 after `end`, within the window of WCD-3, and mark the lines `start` to `end` as cited.
- **WCD-5** (deterministic) The page of a file must list the last 10 commits that changed it, each with its short
  hash, its date and its subject, without its author.
- **WCD-6** (deterministic) The page of a file must list the features, the use cases and the business rules that cite
  it, each a link to its page (a rule to the page of its feature).
- **WCD-7** (deterministic) Each cited line of a step, source file of a feature and code evidence of a rule must be a
  link to the page of its file, at its lines when it has some.
- **WCD-8** (deterministic) The page of a collected doc, `/docs/<path>`, must show the Markdown doc of the
  repository at that path, among those `retrodoc generate` reads, rendered as HTML.

### Contract

- **WCD-9** (deterministic) The page of a file must be flagged as stale when the file was modified or deleted since
  the run.
- **WCD-10** (deterministic) The status 404 and the not-found page must answer a `/code/` path that is not a plain
  path inside the repository, or that no feature, step or rule cites and no item of the debt page lists (DBT-21).
- **WCD-11** (deterministic) The page of a cited file must say why and show none of its lines when `read_source`
  refuses to show it (a symbolic link on its way, deleted, binary, larger than 1 MB, a range past its end).
- **WCD-12** (deterministic) On the files page, a file no doc cites must be flagged `not cited`, with a link to its
  page only when an item of the debt page lists it (DBT-21).
- **WCD-13** (deterministic) The page of a file whose window ends before its last line must link to the page showing
  the next lines, `?from=<line>`, which shows the window from that line with no line marked.
- **WCD-14** (deterministic) On the page of a cited file, a rule that cites it must link to its item on the page of
  its feature (`#rule-<slug>`).
- **WCD-15** (deterministic) Each heading of a collected doc page must carry the anchor `anchor` gives its text, the
  one the links of WIT-15 point to.
- **WCD-16** (deterministic) The raw HTML of a collected doc must be shown as text, not as markup.
- **WCD-17** (deterministic) A link or an image of a collected doc must be shown as its text alone when its URL has a
  scheme other than `http`, `https` or `mailto`.
- **WCD-18** (deterministic) The status 404 and the not-found page must answer a `/docs/` path that is not one of the
  collected docs.
- **WCD-19** (deterministic) A remote image of a collected doc, of a narrative (WIT-8) or of an answer or a proposal
  of the ask page (`specs/web-ask.md`) must be shown as its alt text (its URL when the alt text is blank), as the text of a link
  to its URL, or alone inside a link, and never as an `<img>`. An image is
  remote when its URL has the scheme `http` or `https`, or opens on two characters each `/` or `\` (a URL of the
  scheme of the page), the blanks and control characters ignored as WCD-17 ignores them; any other image of a safe
  URL stays an `<img>`.

## Scenarios

- **WCD-H1** (happy; WCD-1, WCD-2, WCD-3, WCD-5, WCD-6) Given a run whose feature, use case and rule cite
  `app/invoice.rb`, when the reader opens `/files` and follows that file, then its page shows its lines numbered,
  the last commits that changed it and the feature, the use case and the rule that cite it.
- **WCD-H2** (happy; WCD-7, WCD-4) Given a step that cites lines 40 to 42 of `app/invoice.rb`, when the reader
  follows that citation from the page of its use case, then the page of the file shows those lines marked among the
  lines around them.
- **WCD-H3** (happy; WCD-8) Given a Markdown doc of the repository among those `retrodoc generate` reads, when the
  reader opens `/docs/<its path>`, then the page shows the doc rendered as HTML.
- (WCD-4) Given `?lines=` that is not a line or a range of lines, then the page shows the file from its first line,
  with no line marked.
- (WCD-4) Given `?lines=1-3`, then the window starts at line 1.
- (WCD-11) Given `?lines=` whose start is past the end of a file whose last lines are within the 10 lines before it,
  then the page says the range is past the end rather than showing those last lines.
- (WCD-11) Given an empty cited file, then the page says it is empty; with `?lines=`, that the range is past the end.
- (WCD-13) Given cited lines wider than the window, then the link to the next lines follows the last line shown.
- (WCD-5) Given a repository with no git history, then the page says the history is not available and still shows
  the lines.
- (WCD-9) Given a file with no recorded hash, then the page is not flagged.
- (WCD-10) Given `/code/../secret.txt`, `/code/%2E%2E/secret.txt` or a file of the repository no doc cites and the
  debt does not list, then the answer is 404 and holds none of its content.
- (WCD-11) Given a cited symbolic link to a file outside the repository, then the page says links are not followed
  and holds none of the target's content.
- (WCD-7) Given a cited reference with no line, then it links to the page of its file with no `lines`.
- (WCD-1) Given a cited file whose hash the run did not record (left out by the file budget), then it is in the tree.
- (WCD-1) Given a directory of two files of which one is cited, then it shows `1/2` cited.
- (WCD-8) Given a repository with no run yet, then its collected docs are still served.
- (WCD-8) Given a doc that opens on a YAML front matter, then the page shows the doc without it.
- (WCD-15) Given two headings with the same text, then both carry the same anchor, as the links of WIT-15 do.
- (WCD-17) Given `[x](javascript:alert(1))`, then the page shows `x` with no link; a relative link is kept.
- (WCD-19) Given `![build](https://ci.example/badge.svg)` in a collected doc, then the page shows a link `build` to
  that URL and no `<img>`; given `![](https://ci.example/badge.svg)`, then the text of the link is the URL.
- (WCD-19) Given `[![build](https://ci.example/badge.svg)](https://ci.example/job)`, then the page shows one link
  `build` to the job, no link nested in it.
- (WCD-19) Given `![logo](//cdn.example/logo.png)` or `![logo](/\cdn.example/logo.png)`, then it is a remote image;
  given `![diagram](img/flow.png)`, then it stays an `<img>`.
- (WCD-19) Given an answer of the ask page holding `![x](https://evil.example/?q=secret)`, then the answer shows a link,
  which the browser does not follow until the reader clicks it.

## Non-goals

- The files and images a collected doc links to are not served: only the collected Markdown docs are.
- No line of a file the docs don't cite is ever served: the files page shows only the path of such a file (ADR 0016).
- No syntax highlighting: the code is plain text with line numbers.
