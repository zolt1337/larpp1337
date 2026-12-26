# Fork notes — `larpp1337`

This is a personal, experimental fork of
[larp-more-better](https://github.com/larp-more-better/larp-more-better).
It is based on **v0.9.0 — Moonshot** (`763996d` after the cherry-picks listed
below) and adds performance and memory-management improvements backported from
the v0.8.1-era `improvements` branch.

It is not an official release and is not affiliated with the upstream project.
The GPL-3.0-or-later license, credits and lineage of the upstream project still
apply. **No proprietary title files or copyrighted game assets are included.**

## Improvements on top of v0.9.0

Already committed on the fork:

- `queue`: submit each heap-ahead list once in `ExecuteCommandLists` (#749)
- `heapahead`: wait for every ordered refresh being recorded (#750)
- `mips`: deduplicate identical small loaded textures (#775)
- `pipeline`: shed translated DXIL again after warmup when new code piles up (#796)
- `host`: skip range publication for submissions without writes (#811)
- `texevents`: copy a linear video plane into its upload in one pass (#871)
- `cardmem`: streamed texture detail follows the output behind upscalers (#673)

Added in the latest pass over the tree:

- `cardmem`: ask Windows to reserve part of the card for the game (#740).
  New `LARP_CARD_RESERVE` switch in `docs/environment-variables.md`;
  on by default for 3–12 GB cards, asks once before the swap chain is made.
- `descriptor`: keep views in steady use from being let go (#877).
  A view bound at a steady interval is no longer treated as idle.
- `mips`: read the compaction scan in parts under the handles lock (#792).
  The scan no longer holds the handles lock for the whole slot table at once.
- `draw`: key the own-table stage cache by the records too (#754).
  A table refilled in place with a view of another length no longer reuses
  the stale staged copy.
- `draw`: retain validated input bindings across repeated setters (#815) and
  build vertex buffer views in place for active slots (#807).

## Verification

Checked on Windows x64 against `larp-gpu` unit tests:

- `cardmem::reserve::tests` — 4 tests passed
- `descriptor::stage::idle_tests::a_view_in_steady_use_is_never_let_go` — passed
- `mips::compaction_tests::a_look_reads_a_bounded_part_of_the_slots_under_one_hold_of_the_lock` — passed
- `mips::compaction_tests::a_look_drops_kept_textures_in_the_sparsest_heaps_only` — passed
- `draw::tests::in_place_vertex_updates_match_full_array_rebuild` — passed
- `draw::tests::repeated_input_writes_only_invalidate_views_read_by_the_recorded_layout` — passed

Known gaps:

- `draw::table_memo_tests::a_table_filled_again_gets_a_view_of_the_new_length`
  is `#[ignore = "requires D3D12"]` and still needs a run on real D3D12 hardware.
- No full release build or in-game runtime test has been done for this pass.

## Branches

- `main` — v0.9.0 base plus all of the work above.
- `improvements` — the earlier v0.8.1-based branch where the same ideas were
  first implemented; kept for reference only.
