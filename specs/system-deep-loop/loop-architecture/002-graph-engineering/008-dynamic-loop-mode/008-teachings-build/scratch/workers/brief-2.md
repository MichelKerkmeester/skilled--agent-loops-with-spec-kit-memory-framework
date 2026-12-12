Gate 3 is pre-resolved to specs/system-deep-loop/loop-architecture/002-graph-engineering/008-dynamic-loop-mode/008-teachings-build. Do not run validate.sh. Do not commit. Edit only the one file named below. Make exactly one change.

File: .skilled/commands/deep/assets/deep-loop.yaml
Near line 51 there is a key `finding_counts:` whose value is a quoted string containing "Use 0 for each count that is absent". Replace that whole quoted value (keep the key and indentation) with this quoted string:
"Read each count from the line the executor prints for it: p0_count and p1_count from its final COUNTS p0=<n> p1=<n> line, fixed_count from its FIXED <n> line. A count the item's role never prints, such as fixed_count on a review-only item, is 0. When a line the item must print is missing, record the row as failed with a note naming the missing line, never as 0."

Keep the file valid YAML. Change nothing else. When done, print the changed line.
