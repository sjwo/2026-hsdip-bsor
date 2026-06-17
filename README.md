# Bounded Suboptimal Rectangle & Round-Robin Rectangle Searches

This repository contains some of the code used to generate the results presented in "Bounded-Suboptimal Beam Search" by
Devin W. Thomas, **Stephen Wissow**, Michael Bauer, Paige McAfee, and Wheeler Ruml, presented at the ICAPS-26 Workshop on Heuristics and Search for Domain Independent Planning (HSDIP-26).

Please contact Steve with questions about this code: `sjw at cs dot unh dot edu`.

## Algorithms

Contributions:

- Bounded-Suboptimal Rectangle (BSOR)
- Round-Robin Rectangle (RRR)

Benchmarks:

- Weighted A* (wA*)
- A\*

## Usage

Pass `-h` or `--help` for a list of algorithms and domains and their parameters:

```
$ cargo run -- --help

usage: search [-h|--help] [-v|--debug] [--trace] --mem-limit-gb F64 --time-limit-sec F64 --limit-check-period U64 <ALGORITHM> [ALGORITHM_ARGS] -- <DOMAIN> [DOMAIN_ARGS]

options:
      --help, -h (toggle): show usage for this algorithm/domain and exit
      --debug, -v (toggle): set debug log level
      --trace (toggle): set trace log level (overrides -v/--debug)
      --mem-limit-gb (F64, default=0): halt search when max-RSS exceeds this many GiB; 0 = auto (total system RAM - 1 GiB) [0, inf)
      --time-limit-sec (F64, default=0): halt search when wall-clock seconds exceed this; 0 = no limit [0, inf)
      --limit-check-period (U64, default=10000): how many steps to wait between limit checks (all are checked at once) [1, inf)

algorithms:
  astar - A* search
    flags (optional):
      --dup (Enum, default=reopen): how to handle duplicate states with lower-g drop, reopen, update
  wastar - Weighted A* search
    positionals (required):
      weight (F64): scalar weight applied to heuristic [1, inf)
    flags (optional):
      --dup (Enum, default=reopen): how to handle duplicate states with lower-g drop, reopen, update
  round-robin-rectangle - bounded suboptimal round-robin algorithm that alternates expansions between astar and rectangle
    positionals (required):
      weight (F64): scalar weight applied to heuristic, corresponding to suboptimality bound (constant factor of optimal) [1, inf)
      aspect (F64): rectangle aspect ratio (0, inf)
  rectangle-allowance - bounded suboptimal rectangle allowance
    positionals (required):
      weight (F64): scalar weight applied to heuristic, corresponding to suboptimality bound (constant factor of optimal) [1, inf)
      aspect (F64): rectangle aspect ratio (0, inf)

domains:
  tiles - 15-puzzle tile-sliding domain
    positionals (required):
      cost (Enum): cost model unit, heavy, inverse, sqrt, reverse, reverse-inverse

```
