# Separate the rule table from its boundaries

Run `sh labs/check.sh` from the repository root using Python 3, Rust 1.56
or newer, and standard shell utilities. This exercise uses fictitious
delivery points, not real rates.

The policy selects the first row whose inclusive distance limit admits the
input. The size adjustment has its own small, independent table. The
implementation validates both domains before lookup and uses an optional
result for invalid input. None is distinct from a valid zero result.

The independent reference enumerates policy outcomes by distance and size.
Each language checks 1,030 finite input combinations, including one invalid
value immediately outside either boundary of both integer inputs. A deliberately
wrong mutation shifts distance 9 into the next band; the test catches it on
six valid size/day combinations. This witness checks the suite's sensitivity
to one boundary error, not its ability to catch every possible mistake.
