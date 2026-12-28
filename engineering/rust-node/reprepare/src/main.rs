// How often does SQLite plan a cached statement again? Run through ./run.sh, one rusqlite version at a time.
use rusqlite::{config::DbConfig, Connection, StatementStatus};
use std::time::Instant;

const N: i64 = 100_000;
const QUERIES: [(&str, &str); 3] = [
    ("one table", "SELECT body FROM msg WHERE chat = ?1"),
    ("ORDER BY", "SELECT body FROM msg WHERE chat = ?1 ORDER BY at DESC LIMIT 5"),
    ("JOIN", "SELECT m.body, u.name FROM msg m JOIN user u ON u.id = m.author WHERE m.chat = ?1"),
];

fn open(qpsg: bool) -> Connection {
    let c = Connection::open_in_memory().unwrap();
    c.set_db_config(DbConfig::SQLITE_DBCONFIG_ENABLE_QPSG, qpsg).unwrap();
    c.execute_batch(
        "CREATE TABLE user(id INTEGER PRIMARY KEY, name TEXT);
         CREATE TABLE msg(id INTEGER PRIMARY KEY, chat INTEGER, author INTEGER, at INTEGER, body TEXT);
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 500)
           INSERT INTO user SELECT i, 'user ' || i FROM n;
         WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 10000)
           INSERT INTO msg SELECT i, i % 1000, i % 500 + 1, i * 7919 % 10007, 'message ' || i FROM n;
         CREATE INDEX msg_chat ON msg(chat);",
    )
    .unwrap();
    c
}

fn main() {
    for qpsg in [false, true] {
        for (name, sql) in QUERIES {
            let c = open(qpsg);
            let mut us = Vec::new();
            let mut sum = 0usize;
            for _ in 0..3 {
                let t = Instant::now();
                for i in 0..N {
                    let mut s = c.prepare_cached(sql).unwrap();
                    let mut rows = s.query([i % 1000]).unwrap();
                    while let Some(r) = rows.next().unwrap() {
                        sum += r.get_ref(0).unwrap().as_str().unwrap().len();
                    }
                }
                us.push(t.elapsed().as_secs_f64() * 1e6 / N as f64);
            }
            us.sort_by(f64::total_cmp);
            let s = c.prepare_cached(sql).unwrap();
            let re = s.get_status(StatementStatus::RePrepare);
            println!("{}\t{}\t{name}\t{:.2}\t{re}\t{sum}", rusqlite::version(), if qpsg { "on" } else { "off" }, us[1]);
        }
    }
}
