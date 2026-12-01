# Test scaffolding beside common: folded

All five sites ride tests/it/common now: emit's builtin_row and builtin_loci's
inline lookup ride builtin_kind_row; locus_template rides
POST_TOOL_USE_BASH_PAYLOAD; reporters rides explain_in (its BIN const and
Command import went with it); root_contract's restamp_engine is gone, its
Some case on restamp_lock and its None case on a new common::drop_lock_stamp.
Both share a private rewrite_lock_stamp, so the stamp-line assertion lives
once. tests/ nets 20+/61-. Nothing else observed.
