# Architecture

## Scheduler input

`PortfolioJob` binds a stable job ID and portfolio ID to a typed operational task, non-negative due epoch, priority, and active flag. The scheduler requires a positive batch limit and a non-negative reference epoch, and rejects duplicate job IDs even when a duplicate is inactive.

## Selection policy

Active jobs due at or before the supplied reference time are ordered by earliest due epoch, descending priority, then job ID. The output distinguishes selected work, due work deferred by capacity, active future work, and inactive work. The core is pure and makes no wall-clock reads, so identical input produces identical output.

## Boundaries

Task variants cover reconciliation, cash snapshot refresh, statement preparation, and import validation. The scheduler plans work only: it does not run jobs, submit trades, access customer systems, or persist a queue. Tests exercise due/future/inactive cases and all input errors.
