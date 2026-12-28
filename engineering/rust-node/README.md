# Strings against numbers, and SQLite 3.54 planning cached queries again

Code and raw results for "I ported 48 Node routes to Rust, then kept Node". The 48-route port itself is closed.

- `scoring/run.sh`: the same scoring in Node and Rust, with tags as strings and as numbers. Needs Node and cargo, takes under a minute. `NODES="/path/node24 /path/node26" ./run.sh` compares Node versions. Our run: `scoring/m3-pro.tsv`, two rounds on a MacBook Pro M3 Pro.
- `reprepare/run.sh`: counts how often SQLite prepares a cached statement again, on three rusqlite versions. Needs cargo and a C compiler, takes about a minute. Our run: `reprepare/m5-max.tsv`, Mac Studio M5 Max.

What to look for: with rusqlite 0.42.0 (SQLite 3.54.1) the ORDER BY and JOIN queries are prepared again on every call. With `SQLITE_DBCONFIG_ENABLE_QPSG` on, or with 0.44.0 (SQLite 3.55.0), that is gone or almost gone. The same cause is described in [cznic/sqlite issue 264](https://gitlab.com/cznic/sqlite/-/issues/264).

If your numbers disagree, open an issue with your Node, rustc and chip.
