# CHECK-FINDS-THE-REFERENCE-SKILL-BY-A-LOCK-RECORDED-ROLE

Shipped. The role mark (markRole/roleOf) sits beside markHarnessPass in
sdk/src/kind.ts, and withFields carries both marks. The reference marks its
skill `gate-guide`, emit lowers it as an optional payload `role`, and the
engine writes it as a `role` lock column that only marked rows carry, so the
built-in lock is unchanged. check.rs reads the column through
EmitOwnedEntry.role and names no bundle constant.

Base-buildability: tests/it/reporters.rs imports no new symbol. The marked
fixture deserializes a PayloadMember from JSON, so `role` is ignored at the
base. The Announcement-literal test (the_map_pointer_rides_only_beside_a_finding)
moved to src/reporter.rs unit tests because Announcement.temper_skill is now
a GuideSkill { name, path }. The line's test was checked by overlaying the
new file on the base: it builds there and fails on its `is_none` assertion.

The `.temper/lock.toml` dogfood re-emit is outside build's writable paths.
tests/it/dogfood.rs asserts that the checkout SDK's real emit records the role.
The committed dogfood lock gains `role = "gate-guide"` on the next human
emit or cut.
