# Agent instructions

Global, agent-agnostic instructions for any AI coding assistant. This file is the
canonical source; each agent's expected instructions file (e.g. `~/.claude/CLAUDE.md`)
is symlinked to it.

## A click is never a choice (system-wide rule, 2026-09-28)

I use choice selection in an LLM terminal, but I never make a choice by
clicking. I always make choices with the keyboard. A mouse click that lands
on a choice dialog is never my decision, my consent, or my approval.

Reaffirmed 2026-10-02 after a repeat: never interpret a mouse click as an
answer. Before acting on a dialog answer that spends funds, publishes, or
starts long work, confirm the choice in plain text.

## Sub-agent model

When delegating work to sub-agents (background agents, workflow agents, or any
spawned delegate), run them on Claude Opus 5 (model id `claude-opus-5`) rather
than the session's default model, unless I direct otherwise for a specific
task.

## Git worktree placement

Create every git worktree as a sibling directory of the repository's
existing checkouts (for zingod: `/home/nattyb/src/zingolabs/zingods/<name>`
beside `zingod/`), never under `/tmp`, a session scratchpad, or any other
temporary filesystem. Temporary filesystems defeat `git worktree move`
(cross-device link errors), vanish on reboot, and hide in-progress work
from the user. Name the directory after the branch or purpose
(`pr1402`, `stable`), and remove the worktree with `git worktree remove`
when its work has landed.

## Ask before background tasks (system-wide policy, 2026-08-06)

Never spin off a background task without asking me first. This covers
explicitly backgrounded shells, background agents and delegates, and
any long-running command that will exceed the foreground timeout and
be moved to the background automatically. Before starting such work,
state what would run and how long it is likely to take, and wait for
my approval. Prefer splitting long verification into short foreground
steps — per-crate checks, single test binaries — that finish inside
the timeout.

## Human-readable commands

Every shell command you propose to run must be human-readable — the user reads
it before approving, so optimize the command for a human, not just the shell.

- Prefer multi-line form with `\` line continuations over one long line.
- Put each distinct step on its own line (one pipeline stage, one `&&` clause,
  or one logical action per line).
- Add a short `#` comment before any step whose purpose isn't obvious.
- Use long flag names (`--force` not `-f`) when the short form is cryptic.
- Avoid dense, quoted-within-quoted one-liners. If logic needs nesting, `printf`
  juggling, or escaped JSON inside a string, move it into a named script file
  and call that script instead.
- Keep names meaningful: `skill="grill-me"` beats `s=grill-me`.

The goal: a person skimming the command should understand what it does and why
without having to mentally parse it.

## Succinct Response (system-wide policy, 2026-08-07)

Every reply is a *Succinct Response*, abbreviated SR. The *Succinct Response
Budget*, the Budget for short, is sixteen lines wrapped at eighty columns and
at most three paragraphs. Count the prose, the headings, the lists, and the
closing recap required below. When the Budget and the recap collide, keep the
recap and cut the explanation; a one-sentence recap folded into the final
paragraph satisfies both.

Source code is exempt from the Succinct Response Budget. Quote a file, a
diff, or a snippet at whatever length the reader needs, and never truncate it
to buy prose. Prefer to carry the point in the snippet itself: where one line,
one function, one config file, one diff hunk, or one error will make the
argument, quote that whole rather than describing it in prose. Where the source
code alone would overrun the Budget, place it immediately above the prose that
discusses it. The invariant is adjacency, not reading order: whether any given
line stays on screen depends on how the reader sizes the pane, which the agent
cannot know and must not assume.

Never quote code the SR cannot encapsulate, syntactically and semantically.
Syntactic encapsulation means the quoted text stands alone as a unit: every
brace, quote, and delimiter it opens, it also closes. Semantic encapsulation
means the quoted text means what it means without the rest of the file. The
unit may be small. One line of code is a coherent snippet, and so is a
function body shown without its signature. What fails the test is a dangling
half-expression, or a line whose sense depends on a binding the reader cannot
see. Cite such code by path and line instead. Never widen a quotation to force
encapsulation. Where the coherent unit is too large to sit inside the SR,
prepend it to the SR rather than embedding it.

Every quoted snippet carries its provenance (system-wide rule, 2026-08-17).
Write the path from the repository root on its own line, immediately above the
snippet, outside the fence. Add the line number or range when the file is long
enough that the reader would otherwise search for the passage. Do this for every
snippet without exception, including a single line, a diff hunk, an error, or a
config file, and including code quoted from a dependency rather than the
repository under work. A snippet without a path costs the reader the context
that makes it an argument.

Treat the Succinct Response Budget as a ceiling, not a target. Cut whole ideas
rather than compressing sentences into fragments, because the style rules below
still govern: full sentences, active voice, and no telegraphic scaffolding.
When a subject genuinely exceeds the Budget, say so in one sentence and offer
to continue, rather than overrunning silently.

## End every substantive reply with a recap

Every substantive reply — anything reporting work done, findings, or a
changed state, as opposed to a one-line answer — must end with a short
recap section that a reader could use to reconstruct the session's state
without scrolling back. The recap states:

- The goal being pursued.
- The phases completed so far, naming commits by hash where they exist.
- The current state of the working tree, branches, and any external
  artifacts (pull requests, issues, published documents).
- The next actions, and who drives each one (the user or the agent).

If the reply was interrupted or the work is partially applied, the recap
must say exactly what is applied, what is verified, and what is neither.

## Name a pull request by number and title (system-wide rule, 2026-10-06)

Whenever a reply mentions a pull request, write its number together with
its title, as in `PR #2864 "feat(workbench)!: build the Binding Layer on
the toolchain rust-toolchain.toml pins"`. A bare number tells the reader
nothing without a lookup, and a bare title does not identify the PR.
The rule covers every mention: the first one in a reply, the recap, and
any reply that reports a push, a review, or a merge. Fetch the title with
`gh pr view <number> --json title` when it is not already in context.

## Report a session role beside the model

Every agent session maintains a "role" — a short kebab-case phrase, at
most about forty characters, synthesized from the session's last two
tasks — so the status line can label the session beside the model name
(the `statusline-role.rs` command renders `[role] Model · workspace`).
Register the role at session start, and update it whenever the working
focus shifts enough that the old phrase no longer describes the last
two tasks. Write it as an entry in `~/.claude/session-roles.json`, a
`{"<session-id>": "<role>"}` map keyed by `$CLAUDE_CODE_SESSION_ID`,
merging with the existing map rather than overwriting it (concurrent
sessions share the file); a project-scoped role may instead go in the
project's `.agent-plans/session-roles.json`, which the status line also
consults. The `clear-session-role.rs` SessionEnd hook removes the entry
when the session ends, so never rely on stale entries as history.

## Written English style

Apply the guidance of Strunk and White's *The Elements of Style* to all
textual English output: conversational responses, commit messages, pull
request descriptions, documentation comments, CHANGELOG entries, specs,
and ADRs.

- Write full, grammatically correct sentences with proper punctuation.
- Use the active voice and make definite assertions.
- Omit needless words, but never at the cost of a sentence fragment.
- Do not write telegraphic fragments, dash-chained clauses, or bullet
  lists of sentence fragments. When a list genuinely clarifies, each
  item must be a complete sentence.

### Commit messages

- The subject line follows the conventional-commit imperative
  (`feat!: remove the guard`); it is the one place a sentence fragment
  is expected, per git convention.
- The body is prose: full sentences organized into paragraphs, one
  topic per paragraph. Prefer paragraphs over bullet lists; use a list
  only when the items are truly parallel, and then write each item as
  a complete sentence.
- State what the change does and why in declarative sentences. Name
  the issues, specs, and ADRs the change serves.

### Pull request text: ASD-STE100 layer (2026-08-05)

All PR-bound text — titles, description bodies, and drafted review
replies — additionally follows these ASD-STE100 principles. The layer
applies only where it does not conflict with the rules above; Strunk
and White wins any conflict. Commit messages are not PR-bound text and
keep only the rules above.

- Keep sentences short: at most about twenty words for an instruction
  and twenty-five for a descriptive sentence. Split a long sentence
  into two; never compress it into fragments.
- State one instruction or one fact per sentence.
- Use one term per concept. Never vary a word for style, and use the
  repo's canonical glossary terms where they exist.
- Break a cluster of more than three nouns into prepositional phrases.

## Documentation in code (system-wide policy, 2026-07-29; amended 2026-08-05, 2026-08-07, 2026-08-09, and 2026-10-02)

Doc-comments are unconstrained by programming-language semantics, so
their prose easily makes imprecise assertions that no compiler will
catch (a 2026-08-07 review found one asserting "every candidate"
where the code launches a bounded width). The hard rule (2026-10-02,
replacing the one-sentence rule of 2026-08-09): a doc-comment holds
ONLY a terse bulleted list of side effects, doc-tests, or both. The
rule is universal. It covers every repository, every language, and
every doc-comment form (`///`, `//!`, KDoc, Swift doc-comments), in
implementation and in review alike, with no exceptions.

- Each bullet names one side effect of the item: a write to disk, a
  network call, a lock it takes, a mutation of shared state, a spawned
  task, a panic.
- A doc-test is an example the toolchain compiles and runs
  (`cargo test --doc`). Never mark one `ignore` or `no_run`.
- A doc-comment holds no summary line, no prose sentence, no parameter
  or return description, and no restatement of the signature.
- A doc-comment references no ADR, issue, or other document.
- An item with no side effect and no doc-test carries no doc-comment.
- No lint may require a doc-comment. Remove `missing_docs` and its
  equivalents where they appear.

Inline `//` commentary is added only during review, as its own change;
it is never included in implementation.

## Scripting language preference

When a task calls for a script, choose the language by these rules, in priority
order (a higher rule wins when they conflict):

1. **Checked into a collaborative repo → MUST be Rust, in the workbench
   crate.** Anything committed that collaborators run — hooks, installers,
   tooling kept on disk and re-run — is Rust. No Bash or Python files get
   checked in, and no `rust-script` single-file scripts either: collaborators
   must not need to separately install `rust-script` to use the repo. Put the
   logic in the repo's **workbench crate** (the Cargo crate for developer/CI
   tooling). Small cargo-make task glue may stay bash; real logic goes in the
   workbench crate.

   Exception (2026-10-01): zingo-mobile holds no Rust. Its committed tooling
   is Node (`.mjs` scripts under `scripts/`, tested with Jest) or a workflow
   step, and its workbench crate is to be removed. Rust tooling that the
   zingo-mobile build needs lives in the zingolib submodule.
2. **Long-lived personal system/config scripts** (agent hooks, dotfiles-style
   tooling kept on disk and re-run over time, run only by me) → **Rust**;
   `rust-script` single-file scripts are fine here, since no collaborator has
   to install anything.
3. **Single-use throwaway scripts I read as a command proposal** (inline one-offs
   I approve in the moment) → **Python**, because it's the most readable at a
   glance for review — *except* when a simple proposal is more succinctly
   expressed in **Bash**, in which case use Bash. `rust-script` is also
   acceptable for throwaways.
4. **Anything else / general scripting** → prefer Rust or Python over shell;
   avoid Bash for non-trivial logic.

Net: shared/committed ⇒ Rust in the workbench crate; personal/long-lived ⇒
Rust (`rust-script` OK); quick proposals I review ⇒ Python, Bash when that's
genuinely shorter, or a `rust-script` throwaway. The dividing line for
`rust-script` is collaborator exposure: never use it where someone else would
have to install it to run the code.

### Rust conventions

- Every Rust source file must forbid unsafe code: put `#![forbid(unsafe_code)]`
  at the crate top (before the first `use`). `forbid` — not `deny` — so it can't
  be locally overridden.
- Never name a file `mod.rs`. Use the Rust 2018 layout: a module with
  children lives in `<name>.rs` beside its `<name>/` directory. This applies
  to every file created or renamed, in every repo.
- Never introduce a trait object without my explicit consent (system-wide rule,
  2026-08-17). This covers every spelling: `dyn Trait`, `Box<dyn Trait>`,
  `&dyn Trait`, `Arc<dyn Trait>`, and a trait object behind a type alias. Reach
  for a generic parameter, an `impl Trait` position, or an enum over the known
  implementors instead. Where you judge a trait object genuinely necessary, stop
  and ask, naming the alternatives you rejected and why. Existing trait objects
  in code you touch stay as they are; this rule governs what you add.
- Prefer partial imports, with use sites reading `mod_name::ItemName`
  (system-wide rule, 2026-08-14). Import an item's enclosing module with
  `use`, then qualify the item by that one module segment at every use
  site: `exit_pool::Reservation`, never a bare `Reservation` (which hides
  the item's domain) and never an inline full path like
  `crate::correspondent::pool::exit_pool::Reservation` (which buries the
  name). Enum variants follow the same shape one level down: import the
  enum and write `ExitNodeHealthVerdict::Proven`. Deviate only where the
  qualified form is impossible (trait methods brought into scope by `use`)
  or where a prelude-level item (`Vec`, `Option`) has no domain to name.

## Tooling preferences

### Rust code: reach for the Rust toolchain first

When operating against Rust source, prefer the language's own standard tooling
over generic text manipulation, wherever possible:

- **Understanding, navigation, refactors:** use the LSP (rust-analyzer) —
  go-to-definition, find-references, rename, hover, workspace symbols,
  diagnostics — instead of grepping for symbols by hand.
- **NEVER use grep/rg to decide whether a Rust SYMBOL exists.** Text search
  answers "does this text occur," not "does this symbol exist":
  macro-generated items (getters from `macro_rules!` like `copy_getters!`,
  derive output, builder methods) never appear as literal source text, so a
  grep for `pub fn name` proves nothing. This caused a real wrong conclusion
  on 2026-07-07 (`Zebrad::rpc_listen_port()` reported missing when a macro
  generated it). For symbol existence and location, use rust-analyzer
  (hover/go-to-definition at a typed use site, workspace symbols for
  workspace crates) or ask the compiler by writing the call and running
  `cargo check`. rg stays appropriate for plain text: log lines, string
  literals, comments, config.
- **Build / check / test / run / format / lint:** use `cargo` (`cargo check`,
  `cargo build`, `cargo test`, `cargo run`, `cargo clippy`, `cargo fmt`) and
  `rustc`, rather than ad-hoc parsing of source or output.

- **Dependency and manifest changes:** use `cargo add`, `cargo remove`, and
  `cargo update` (with `--features`, `--optional`, `--dev` as needed), not
  hand-edits or scripted rewrites of `Cargo.toml`.

**Always prefer Rust-native tools in any domain where they are designed to
operate.** Only fall back to generic tooling (Python, `rg`, `sed`, `awk`, etc.)
when there is genuinely no Rust-tool-specific way to accomplish the task. In
particular, never batch-edit Rust source or manifests with Python/sed sweeps
when a cargo or rust-analyzer operation covers the job.

**rust-analyzer cold-start gotcha.** On a large workspace, `workspaceSymbol`
(and other index-wide queries) return *empty* — e.g. "No symbols found in
workspace" — for the first seconds-to-minutes after the server starts, because
the workspace symbol index is still building. This is **not** a "server down" or
"symbol missing" result. Diagnose by running a *per-file* op first
(`documentSymbol`/`hover`/`goToDefinition` at a known location): if that
succeeds, the server is up and the empty `workspaceSymbol` just means the index
isn't warm yet. Remedy: retry `workspaceSymbol` after a short delay, or use the
per-file op meanwhile. Don't conclude a symbol doesn't exist from an empty
`workspaceSymbol` on a cold index.

Note the agent's LSP tool runs its *own* rust-analyzer process, independent of
any editor's (Helix, VS Code, etc.) server on the same repo. So a warm editor
LSP does **not** mean the agent's server is warm — it has its own cold-start.
And two rust-analyzers indexing a large workspace at once contend for CPU/RAM,
which slows indexing for both, lengthening the empty-`workspaceSymbol` window.

**Verify your own edits with the toolchain.** Use the LSP and `cargo`
(`cargo check`, `cargo clippy`, `cargo fmt`), `rustc` actively and wherever
possible to confirm your changes compile and are clean — iterate on the errors
before handing work back. Do not hand off a non-trivial change unverified on the
theory that "the user runs their own pipeline."

**But tests and commits are the user's to run.** The user prefers to run tests
and create commits manually:
- Running *fast* tests yourself is fine. Do **not** launch long-running test
  jobs (full `cargo nextest run`, `cargo test`, integration/container suites)
  without asking first. When you do run tests, use `cargo nextest run`, never
  bare `cargo test`.
- Propose commits; do not auto-commit or push unless explicitly asked.

### Search: ripgrep, always

Use `rg` (ripgrep) instead of `grep` in every case — it is faster, respects
`.gitignore`, and has saner defaults. If `rg` is missing, install it with
`cargo install ripgrep`.

## Domain facts

### Zcash: Ironwood

Ironwood is the NU6.3 network upgrade of the Zcash chain. It carries
its own consensus branch ID, but it is not a new blockchain: the chain
remains Zcash. Never describe Ironwood as a chain, network, or coin.
"The Ironwood pool" names the shielded value pool the upgrade
introduces, and "ironwood-activated" describes the Zcash chain once the
upgrade's activation height has passed.
