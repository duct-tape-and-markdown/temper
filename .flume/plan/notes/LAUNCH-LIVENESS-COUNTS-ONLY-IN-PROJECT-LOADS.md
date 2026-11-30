# Launch liveness counts only in-project loads

Shipped as named. A session enters the launch denominator when its record opens
with a `session_start` load and carries at least one `session_start` load inside
the project root (`is_off_root` false). It does not need its *first* load to be
in-project: user-scope memory can load ahead of project memory, and "first load
must be in-tree" would drop real sessions. The opening-record rule is unchanged.

`a_tap_log_naming_a_missing_launch_load_leaves_the_check_verdict_unchanged` relied
on the old bug (its only session loaded `~/.claude/CLAUDE.md`); it now adds an
in-project launch load so the session is still live.

The unjudged line now reads "opens with a launch load in the project". The
off-tree session count line starts "Outside the project:", as the field strand's
off-root record line does; both can appear in one strand, two lines sharing a lead.
