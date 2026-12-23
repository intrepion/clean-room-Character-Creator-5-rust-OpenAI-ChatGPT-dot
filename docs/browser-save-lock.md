# Serialize local browser saves

Local project persistence uses one authoritative IndexedDB
readwrite transaction, coordinated by a same-origin Web Lock
keyed to the existing project-storage key. An existing
localStorage project is migrated once, and successful writes
update the legacy mirror. Lock-only experimentation uncovered
a real remaining risk: both tabs reported success on one
subpath run, despite serialization, because localStorage
reads can be stale. The new compare and write occur in the
same IndexedDB transaction. A stale tab is rejected without replacing the
winning save, and the losing tab can download its own
project. When lock support or storage is unavailable, saving
fails closed with recovery through Download project.

The editor captures the requested snapshot on Save click.
While the lock is queued, edits remain possible, but another
Save cannot be queued from that same button. If the working
character changes before the write, the saved snapshot and
the newer unsaved character remain distinct. A failed write
releases the lock and preserves the prior local project.

The real browser regressions hold the actual exclusive lock
to ensure neither competing save writes before release,
then verify one success and one recoverable conflict.
Additional cases cover unsupported locks, edits while waiting,
and injected storage failure with a subsequent successful
retry. These tests cover cooperating Formwright tabs;
arbitrary other applications or older loaded versions that
ignore the lock are not synchronized by it. No project format, geometry, dependency or deployment change.

Both complete browser suites passed at the root and deployed
subpath (11 each, 22 total). The controlled stale-mirror
case verifies the winner on a newly opened tab. A migration
test restores the old legacy value on reload and confirms
the authoritative committed project still wins. Both
previously exported project and GLB files remain byte-exact
at either hosting path. No user project data was accessed in
these isolated browser tests.
