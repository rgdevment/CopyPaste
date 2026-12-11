use super::{Clauses, page_columns};
use rusqlite::types::ToSql;

const GROUPED_COLUMNS: &str = "items.group_key NOT IN ('', '?') AS grouped,
    CASE WHEN items.group_key IN ('', '?') THEN 0
        ELSE MAX(MAX(items.modified_at, COALESCE(items.last_used_at, 0)))
             OVER (PARTITION BY items.group_key) END AS newest,
    items.group_key AS name,
    MAX(items.modified_at, COALESCE(items.last_used_at, 0)) AS touched";

const GROUPED_KEY: &str =
    "grouped || char(31) || newest || char(31) || name || char(31) || touched";

const APART: char = '\u{1f}';

pub(super) fn grouped_sql(clauses: &Clauses, resumed: bool) -> String {
    let past = if resumed {
        "WHERE (grouped, newest, name, touched, id) < (?, ?, ?, ?, ?)"
    } else {
        ""
    };
    format!(
        "SELECT {}, '', page.key, '', items.group_key, 0, 0, 0
         FROM (SELECT id, {GROUPED_KEY} AS key, grouped, newest, name, touched
               FROM (SELECT items.id AS id, {GROUPED_COLUMNS} {})
               {past} ORDER BY grouped DESC, newest DESC, name DESC, touched DESC, id DESC
               LIMIT ?) AS page
         JOIN items ON items.id = page.id
         ORDER BY page.grouped DESC, page.newest DESC, page.name DESC, page.touched DESC,
                  page.id DESC",
        page_columns(),
        clauses.source()
    )
}

pub(super) fn grouped_bound(key: &str) -> [Box<dyn ToSql>; 4] {
    let number = |said: Option<&str>| said.and_then(|n| n.parse::<i64>().ok()).unwrap_or(i64::MIN);
    let (head, touched) = key.rsplit_once(APART).unwrap_or((key, ""));
    let mut parts = head.splitn(3, APART);
    let grouped = number(parts.next());
    let newest = number(parts.next());
    let name = parts.next().unwrap_or_default().to_owned();
    [
        Box::new(grouped),
        Box::new(newest),
        Box::new(name),
        Box::new(number(Some(touched))),
    ]
}
