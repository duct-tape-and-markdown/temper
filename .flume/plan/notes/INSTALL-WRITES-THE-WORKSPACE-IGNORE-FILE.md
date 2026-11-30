# Install writes the workspace ignore file

Shipped as written. `ensure_workspace_gitignore` (src/install.rs) runs on the
yes path's real-write branch beside `ensure_package_json`, so `--dry-run`
writes nothing. Lines: `node_modules/` and `/tap.jsonl`, the latter built
from `tap::LOG_FILENAME` (now `pub(crate)`).

Convergence call: an absent file is written whole; a present one gains only
the lines it lacks (appended), so an author's own lines survive and a
converged file is byte-identical. The spec says install writes the file but
not whether it owns it whole; append-missing was the reading that keeps both
"byte-identical on re-run" and "never re-serialize a file you don't own".

Observed: the dogfood's root .gitignore still carries `/.temper/node_modules/`
and `/.temper/tap.jsonl`. They are now redundant once a re-install writes
`.temper/.gitignore`. That cleanup belongs to the human harness.
