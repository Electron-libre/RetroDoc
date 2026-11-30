---
id: FBK
status: accepted
adrs: [0044]
---

# Feedback export

## Intent

A tester of RetroDoc turns the reviews they made in `retrodoc ui` into a feedback file they can read then attach to
their report: the verdicts on each kind of section, beside the scores the run gave them, the size and languages of
the application and what the run cost, with nothing that names their application.

## Requirements

### Behaviour

- **FBK-1** (deterministic) `retrodoc feedback` must write the feedback of the repository to a file, then print
  that file's content and its path on stdout.
- **FBK-2** (deterministic) `retrodoc feedback` must not call an LLM nor open any network connection.
- **FBK-3** (deterministic) The feedback must count, per kind of section (domain, feature, use case), the sections
  of the docs, those reviewed, the reviews by status (`validated`, `wrong`, `to_review`), the outdated reviews and
  the sections with a human edit.
- **FBK-4** (deterministic) The feedback must list each review of a section the docs hold as one anonymous row: its
  kind, its status, whether it is outdated, whether its section has a human edit, and the confidence and business
  language scores of its section, so that the verdicts can be set against the scores.
- **FBK-5** (deterministic) The feedback must give the size of the application: the number of source files the
  last complete `generate` hashed, and that number per file extension.
- **FBK-6** (deterministic) The feedback must give the last `generate` of `usage.json`: its wall time, and per model
  its calls, its calls without usage and its prompt, completion and cached tokens.
- **FBK-7** (deterministic) The feedback must not hold the name, slug, description, narrative or comment of a
  section, a file path, the name of the repository, nor the author of a review or an edit.
- **FBK-8** (deterministic) With `--comments`, each row of a review must also hold its comment.
- **FBK-9** (deterministic) With `--comments`, the command must print a warning that "the comments can name the
  application".

### Contract

- **FBK-10** (deterministic) The file must be JSON, holding a `version` (1) and the version of RetroDoc that wrote it.
- **FBK-11** (deterministic) The file must be `.retrodoc/feedback.json` by default, the path given by `--output`
  otherwise, written whole aside then renamed.
- **FBK-12** (deterministic) The rows of the reviews must be sorted by kind, status, then scores, never by the id of
  their section.
- **FBK-13** (deterministic) A model name that is a file path (it starts with `/`, `~` or `.`, or holds a `\` or more
  than one `/`) must be reduced to its file name.
- **FBK-14** (deterministic) A repository with no generated docs must fail with a non-zero exit code naming
  `retrodoc generate`, and write no file.
- **FBK-15** (deterministic) A `reviews.json` that cannot be read, or of a later format, must fail the command with
  its error, and write no file.
- **FBK-16** (deterministic) No `generate` in `usage.json`, or no `source-hashes.json`, must leave the run or the
  size out of the file (`null`), not fail the command.
- **FBK-17** (deterministic) An `edits.json` that cannot be read, or of a later format, must fail the command with its
  error, and write no file.
- **FBK-18** (deterministic) An `--output` that names `.retrodoc/reviews.json`, `.retrodoc/edits.json` or a file under
  `.retrodoc/cache/` must be refused, the file left as it was.

## Scenarios

- **FBK-H1** (happy; FBK-1, FBK-3, FBK-4, FBK-5, FBK-6, FBK-7, FBK-10, FBK-11) Given a generated application whose
  tester marked a feature wrong and a use case validated in `retrodoc ui`, when they run `retrodoc feedback`, then
  `.retrodoc/feedback.json` holds two rows with their verdicts and scores, the counts per kind, the extensions of the
  source files and the tokens of the run, and none of the names of the application; the content is printed so they
  read it before they attach it.
- **FBK-H2** (happy; FBK-8, FBK-9) Given the same tester willing to share their comments, when they run
  `retrodoc feedback --comments`, then each row holds its comment and the command warns that the comments may name
  the application.
- (FBK-3) Given no review, then the counts of reviews are zero and the rows empty, and the command succeeds.
- (FBK-4) Given a review of a section the docs no longer hold, then it is neither a row nor counted.
- (FBK-13) Given a run on a local model named `/home/me/models/qwen.gguf`, `~/models/x/qwen.gguf` or
  `models/x/qwen.gguf`, then the model is `qwen.gguf`; one named `deepseek/deepseek-chat` is kept as is.
- (FBK-18) Given `--output .retrodoc/reviews.json`, then the command fails and the reviews are byte for byte the same.
- (FBK-14) Given a repository never generated, then the command fails and no `feedback.json` is written.
- (FBK-15) Given a `reviews.json` holding invalid JSON, then the command fails and no file is written.

## Non-goals

- Sending the feedback anywhere: the tester attaches the file themselves.
- The reviews of a past run or the run history: only the docs and reviews as they are now.
- Hiding what a file extension or a model name could tell: they are kept, the author needs them.
- The text of the edits: only whether a section was edited.
