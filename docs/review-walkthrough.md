# Walkthrough: review the generated docs

The docs RetroDoc writes are a first draft: each section carries a confidence, but only a human who knows the
application can say that it is right. This walkthrough follows one reader through a review session in the web
interface, from the list of what needs a human to a debt that shrinks: find the weak sections, read one against its
code, mark a wrong claim, correct a text, settle a doubtful section with the agent, and see what the next run does
with it.

The captures come from a real run on [linkding](https://github.com/sissbruecker/linkding), an open-source bookmark
manager (Django), the application of the [tutorial](tutorial.md). The reviewer, "Alex Reviewer", is the `user.name`
of the Git config of the repository: it signs every review and edit.

## The flow at a glance

```mermaid
flowchart LR
    home[Home page] -->|"Review the N items"| debt[Debt page]
    debt -->|filter, then Review| panel[Its form beside the list]
    debt -->|its link| section[Section page]
    section --> read[Read it against<br/>its code]
    read --> panel
    panel --> verdict{Verdict}
    verdict -->|right| validated[Validated]
    verdict -->|"a claim is wrong"| wrong[Wrong + comment]
    verdict -->|"right once corrected"| edit[Correct the text<br/>+ Validated]
    verdict -->|unsure| settle[Settle with the agent]
    settle -->|"Fill the form"| edit
    validated --> fixed[Debt: Fixed]
    wrong --> fixed
    edit --> fixed
    fixed -->|"the next item opens"| panel
    fixed -->|retrodoc generate| next[Next run keeps the edits,<br/>rewrites the wrong sections]
```

| Step | Where | LLM call |
|---|---|---|
| 1. Find what needs a human | home, debt page | no |
| 2. Read a section against its code | section page, code page | no |
| 3. Mark a wrong claim | review form, on the debt page or the section page | no |
| 4. Correct the text | review form | no |
| 5. Settle a doubtful section with the agent | review form, ask page (`--ask`) | yes, a few cents |
| 6. Watch the debt shrink | debt page, dashboard | no |
| 7. Run again | `retrodoc generate` | yes, only the sections marked wrong |

## 0. Start the web interface

```sh
retrodoc ui --path ~/src/linkding           # browse and review, no LLM call
retrodoc ui --path ~/src/linkding --ask     # adds the ask page and "Settle with the agent" (needs the API key)
# Serving the docs at http://127.0.0.1:8730/ (Ctrl+C to stop)
```

The reviews are saved in `.retrodoc/reviews.json` and the corrected texts in `.retrodoc/edits.json`, two files of
the repository that no `generate` rewrites: commit them to share the review with the team.

## 1. Find what needs a human

The home page says what the application does and for whom, and offers one main action: the items of the debt, the
sections that need a human.

![The home page of the linkding docs, with the button "Review the 93 items that need a human"](images/review-walkthrough/01-home.png)

The debt page lists them, ranked by priority: how weak the item is, crossed with how often its code changes and how
many entry points reach it. The chips filter by kind (low confidence, technical language, set apart, undocumented…),
each with its count, and the select by domain; the header gathers the other pages under three menus, "Read", "Look
up" and "Audit".

![From the home page to the debt page, filtered on "Low confidence"](images/review-walkthrough/find-the-debt.gif)

Filtered on "Low confidence", five items are left, the weakest first, each with the reason of its score; the line
above them counts how many are settled. The name of an item opens its page; its "Review" button opens the form of
its section in a panel beside the list, so that the list can be worked through without leaving it (step 3).

![The debt filtered on low confidence: five items, "0 of 5 settled", the first at 12%](images/review-walkthrough/02-debt-filtered.png)

## 2. Read a section against its code

A use case page reads in business terms first: its description, its confidence with the reasons, then the narrative
("What happens"); "Review" under the heading opens its form in a panel beside the text. The steps, each with the code
it cites, and the sequence diagram are folded under "Technical details".

![The page of the use case "View Bookmark Reader Mode": description, confidence 38% with its reasons, narrative](images/review-walkthrough/03-section.png)

Each cited file opens on the lines the step cites, with the docs that cite the file and its Git history. Here two of
the four steps cite no code, and the third cites lines of `Readability.js` that do not show what it describes: the
reasons for the 38%.

![Opening the technical details, then the code a step cites](images/review-walkthrough/read-a-section.gif)

## 3. Mark a wrong claim

The form has four statuses:

| Status | Means | What happens next |
|---|---|---|
| **Validated** | right as saved, with the corrections of the form | leaves the debt until its text is rewritten or its code changes |
| **Wrong** | a claim of it is wrong and not corrected here | leaves the debt; the next `generate` writes the section again, given the comment as what to fix |
| **To review** | not settled | enters the debt as "To review" |
| No review | the default | the section keeps its place in the debt |

"Process Pending HTML Snapshots on Startup", the first item of the debt filtered on low confidence, says that every
pending snapshot is processed when the application starts. The reviewer knows better: that happens only when
snapshots are enabled and background tasks are not turned off. Without leaving the debt page, they open its form with
"Review", pick **Wrong**, say why in the comment, and save.

![Marking "Process Pending HTML Snapshots on Startup" wrong from the debt page, with a comment, then saving](images/review-walkthrough/mark-wrong.gif)

The save comes back to the same list, with the same filters: the page says it was saved, the item has left the list,
"1 of 5 settled", and the form of the next item is open.

![After the save: "Saved.", "1 of 5 settled", the form of the next item open beside the list](images/review-walkthrough/05-next-item.png)

On the page of the section, the review shows its status, its author and its date above the form, and its status
beside "Review" under the heading.

![The saved review: Wrong, by Alex Reviewer, with its comment](images/review-walkthrough/05-marked-wrong.png)

## 4. Correct the text

"Generate Changelog" is right, but its narrative reads like code ("the GitHub API", "structured Markdown
sections"): the debt lists it under "Technical language", at 35%. Rather than wait for a rerun, the reviewer
rewrites it for a reader who is not a developer. Choosing **Validated** or **Wrong** unfolds "Correct the text": the name, the description and the
narrative, with a preview of the narrative as it is typed. A corrected section is saved **Validated**.

![Choosing Validated, rewriting the narrative with its live preview, then saving](images/review-walkthrough/correct-the-text.gif)

The page now shows the human text, marked "Human edit" with its author and date; "Generated by the last run" keeps
the text it replaces, and "Back to the generated text" drops the edit after a confirmation. The same text is what
`retrodoc render` writes and what the MCP server gives to coding agents.

![The section "Generate Changelog" after the save: "Human edit narrative by Alex Reviewer", the review Validated](images/review-walkthrough/07-edited.png)

## 5. Settle a doubtful section with the agent

Back to "View Bookmark Reader Mode": the reviewer is not sure the confidence of 38% says much. With
`retrodoc ui --ask`, the form holds a button **Settle with the agent**. The agent reads the section, its code, its
history and the project's docs with read-only tools, each call shown as it runs, then answers with what the code
shows, what it could not settle, and a proposed verdict. Here it read `Readability.js`, the routes and the Git
history, and proposes **Validated**: the library does extract the article as the narrative says.

![Settle with the agent: its tool calls, its answer and its proposed verdict, then "Fill the form"](images/review-walkthrough/settle-with-the-agent.gif)

The proposal is in the words of a reader who is not a developer, its evidence (the files and lines) folded apart.

![The proposed verdict: Validated, the documentation of reader mode is accurate, "Fill the form"](images/review-walkthrough/08-proposal.png)

"Fill the form" puts the proposal in the form of the section; nothing is saved until the reviewer reads it, changes
what they disagree with, and saves. Here the reviewer would not save it as is: the reader view opens the HTML
snapshot linkding saved for the bookmark (`bookmarks/views/assets.py`), it does not fetch the page again as the
narrative says. They correct that sentence of the narrative before saving. The agent proposes, the human decides.

![The review form filled with the proposal: "nothing is saved until you save the form"](images/review-walkthrough/09-proposal-filled.png)

This step is the only one that calls the LLM: on linkding, 9 calls and about 61,000 tokens, two thirds of them
cached, about one cent. The model is set in `[llm.passes.ask]` of `retrodoc.toml`.

## 6. Watch the debt shrink

Each validated or wrong section leaves the items left for the list "Fixed", at the foot of the debt page, with its
verdict, its comment, who reviewed and edited it, and the kinds of debt it took out. The dashboard counts the share
of the domains, features and use cases reviewed.

![The debt page scrolled to "Fixed", then the dashboard](images/review-walkthrough/debt-shrinks.gif)

![The list "Fixed": the two sections reviewed, with what each took out of the debt](images/review-walkthrough/10-debt-fixed.png)

![The "Human review" figures of the dashboard: 2 of 142 use cases reviewed, 1 validated, 1 wrong](images/review-walkthrough/11-human-review.png)

A review does not stay settled forever: when a later run rewrites the section, or when the code it cites changes,
the review is flagged as outdated and the section comes back to the items left, so that a human looks at it again.

## 7. Run again

The next `retrodoc generate` reads the reviews and the edits:

- a section marked **Wrong** is written again, once per review, with the comment given as what to fix;
- an **edited** section is given its human text as the one to keep, unless the code contradicts it;
- a **validated** section is given as the text to keep the next time its unit is asked for another reason.

An edit or a validation asks for no LLM call by itself. When a run does write an edited section again, the edit is
flagged as outdated on its page with the new generated text beside it: keep it, adapt it, or drop it.

`retrodoc report` and `docs/_retrodoc/coverage-report.md` list the sections marked wrong with their comment:

```markdown
## Sections marked wrong

- use case `bookmark-management/background-task-processing/process-pending-html-snapshots-on-startup`: Pending
  snapshots are picked up at startup only when snapshots are enabled and background tasks are not turned off;
  otherwise they stay pending.
```

## Where to go next

- [Tutorial](tutorial.md): the first run, from `retrodoc init` to the web interface.
- `specs/section-review.md`, `specs/section-edit.md`, `specs/section-form.md`, `specs/section-settle.md`,
  `specs/human-corrections.md`: the exact behaviour of each step.
- [docs/dev/web-ui.md](dev/web-ui.md): how these captures are made again (`scripts/doc-captures/`).
