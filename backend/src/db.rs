use sea_orm::{ConnectionTrait, DatabaseBackend, Statement, Value};

/// Build a dialect-aware parameterized `Statement` that works on both SQLite (`?`)
/// and PostgreSQL (`$1`, `$2`, ...).
pub fn stmt<C: ConnectionTrait>(db: &C, sql: &str, values: Vec<Value>) -> Statement {
    let backend = db.get_database_backend();
    if backend == DatabaseBackend::Postgres {
        Statement::from_sql_and_values(backend, rewrite_pg_placeholders(sql), values)
    } else {
        Statement::from_sql_and_values(backend, sql, values)
    }
}

/// Build a dialect-aware parameterless `Statement`.
pub fn stmt_raw<C: ConnectionTrait>(db: &C, sql: impl Into<String>) -> Statement {
    Statement::from_string(db.get_database_backend(), sql.into())
}

/// Rewrite `?` SQLite placeholders to `$1, $2, ...` for PostgreSQL while ignoring
/// any `?` inside single-quoted string literals.
pub fn rewrite_pg_placeholders(sql: &str) -> String {
    let mut out = String::with_capacity(sql.len() + 16);
    let mut idx = 1usize;
    let mut in_single = false;
    let mut chars = sql.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\'' {
            out.push(c);
            if in_single && chars.peek() == Some(&'\'') {
                // Escaped single quote inside string literal
                out.push(chars.next().unwrap());
            } else {
                in_single = !in_single;
            }
        } else if c == '?' && !in_single {
            out.push('$');
            out.push_str(&idx.to_string());
            idx += 1;
        } else {
            out.push(c);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::rewrite_pg_placeholders;

    #[test]
    fn rewrites_placeholders_and_preserves_string_literals() {
        let sql = "SELECT * FROM users WHERE email = ? AND note != 'apa?' AND id = ?";
        assert_eq!(
            rewrite_pg_placeholders(sql),
            "SELECT * FROM users WHERE email = $1 AND note != 'apa?' AND id = $2"
        );
    }
}
