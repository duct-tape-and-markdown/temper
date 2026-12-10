# FALSE-COMMENTS-LOCK-HEADER-AND-TESTS

Shipped as written. The builtin_lock.toml header no longer says `requirement`
carries no clause row or an empty default contract. The fill-default sentence
was cut rather than reworded, because `requirement.count` is a clause over the
kind's population and the old wording denied that. The three test docs were
corrected. No declaration row and no test body moved.

The example lock's `engine` line was re-stamped by a real
`cargo run -- emit examples/base-harness/.temper` with the SDK and tsc
vendored as the emit test's message describes, then unvendored. Only the
engine line moved. The full `cargo test` is green.

The header still has no mechanical guard. Every prose edit to
src/builtin_lock.toml stales the example lock's unreleased stamp, so any
future entry touching that header needs the example lock in its files[].
