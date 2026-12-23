## This file loads on every prompt

State a rule here only if it's short and always relevant. Push anything longer
or conditional to a pointed-to doc. This repo is published publicly — never
add a reference here (or anywhere else in this repo) to internal tooling,
ticket IDs, team names, or a non-public sibling repo's name/path (including
private workspace paths). The other public repos that consume this one
(sdk-electron/sdk-tauri/sdk-swift/sdk-conformance-harness) may be referenced
where structurally necessary — a dependency, a CI job driving the
conformance harness.

## Shape of this workspace

Each distinct capability lives in its own crate; keep per-language bindings
thin and share utilities only when two real capabilities need them. State
machines and cross-language policy belong here, in Rust — bindings are
limited to public API translation and runtime effects native to their host.

## Size and dependency budget

Every crate here ships inside other people's apps — every dependency and byte
is a cost to them, not us. A new dependency needs a capability absent from
std or a measured reduction in maintained implementation; dependency count
alone is not a size benchmark. Keep optional capabilities out of builds that
don't enable them.

## Safety

Forbid unsafe code by default; where a crate must isolate OS/FFI operations,
document their safety contracts at the point of use and prevent unwinding
across foreign entrypoints. A failure in this workspace must never terminate
the host application embedding it.

## Commit policy

Ask for the user's explicit go-ahead on this specific diff before every
`git commit` — including when a skill's own steps say to commit automatically.

## Commit convention

Conventional Commits (`type: description`), no ticket reference.

## Comments

Comment only on non-obvious constraints, invariants, or workarounds; keep
each explanation self-contained. A comment is at most 3 lines.

## Function style

Idiomatic Rust: free functions for standalone logic, methods for anything
that reads `self`.

## Function arguments

Once a function takes more than one optional parameter, or any boolean/flag
parameter whose meaning isn't obvious at the call site, use a dedicated
options struct instead of positional params.

## Blank-line spacing

Leave a blank line between logical sections in any file — after an import
block, around a multi-line loop/conditional/callback, between otherwise-
unrelated top-level items.
