# DELIVER-LITERAL-GLOB-BASE-IS-ITSELF

Shipped as written. `literal_base` now keeps every leading pattern-free
segment, so a wildcard-free glob is its own base; `deliver::touches` needed
no change. Side effect worth knowing: a wildcard-free glob naming a directory
(`sdk/src`) now has that directory as its base, so a directory word inside it
(`sdk/src/x`) touches the rule — consistent with "names a directory inside a
glob's literal base". `touches` is still the only caller.
