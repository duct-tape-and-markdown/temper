# emit ensures the workspace gitignore: shipped, two observations

- `EmitOptions::frozen` is still a no-op in `src/drift.rs` for everything
  except this new gitignore write. The Install section says "`emit --frozen`
  writes nothing", but a frozen emit still writes its projections and lock.
  Only the gitignore half is pinned here. The rest is a spec/code gap for
  plan to reconcile (an entry, or a ruling that frozen means network only).
- Editing `src/drift.rs` sets off the dogfood guard's `root.fresh` finding:
  `skill:engineering/supporting-doc/shared-concept` declares it as an input.
  A build tick can't re-emit `.temper/`, so the dogfood lock goes stale until
  the next interactive re-emit. That re-emit also adds `.temper/.gitignore` to
  the dogfood, as this entry's notes predicted.
- The gauntlet projection-tree snapshot now lists `.temper/.gitignore`. It was
  re-blessed in this commit.
