//! Strict input validators and quoting helpers for values that end up in
//! remote shell commands or SQL.

use anyhow::{Result, bail};

/// POSIX single-quote a string for safe use as one shell word.
pub fn sh_quote(s: &str) -> String {
    format!("'{}'", s.replace('\'', "'\\''"))
}

/// Render a SQL string literal (single quotes doubled).
pub fn sql_literal(s: &str) -> String {
    format!("'{}'", s.replace('\'', "''"))
}

/// Lowercase slug: `^[a-z0-9][a-z0-9-]{0,62}$`. Also matches lowercase UUIDs.
pub fn is_slug(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 63
        && (b[0].is_ascii_lowercase() || b[0].is_ascii_digit())
        && b.iter()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || *c == b'-')
}

pub fn validate_slug(what: &str, s: &str) -> Result<()> {
    if !is_slug(s) {
        bail!(
            "invalid {what} \"{s}\" — expected lowercase letters, digits and hyphens (max 63 chars)"
        );
    }
    Ok(())
}

/// Hostname: dot-separated labels of `[A-Za-z0-9-]`, no leading/trailing hyphen, <= 253 chars.
pub fn validate_domain(s: &str) -> Result<()> {
    let ok = !s.is_empty()
        && s.len() <= 253
        && s.split('.').all(|l| {
            !l.is_empty()
                && l.len() <= 63
                && !l.starts_with('-')
                && !l.ends_with('-')
                && l.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'-')
        });
    if !ok {
        bail!("invalid domain \"{s}\" — expected a hostname such as example.com");
    }
    Ok(())
}

/// Stripe Connect account id: `^acct_[A-Za-z0-9]+$`.
pub fn validate_stripe_account(s: &str) -> Result<()> {
    let ok = s
        .strip_prefix("acct_")
        .is_some_and(|r| !r.is_empty() && r.bytes().all(|c| c.is_ascii_alphanumeric()));
    if !ok {
        bail!("invalid Stripe account \"{s}\" — expected acct_ followed by letters/digits");
    }
    Ok(())
}

/// Env var name: `^[A-Z_][A-Z0-9_]*$`.
pub fn validate_env_key(s: &str) -> Result<()> {
    let b = s.as_bytes();
    let ok = !b.is_empty()
        && (b[0].is_ascii_uppercase() || b[0] == b'_')
        && b.iter()
            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_');
    if !ok {
        bail!("invalid env var name \"{s}\" — expected [A-Z_][A-Z0-9_]*");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slug_accepts_and_rejects() {
        assert!(is_slug("onehealthclinics"));
        assert!(is_slug("one-health-1"));
        assert!(is_slug("3f2b8c1e-aaaa-4bbb-8ccc-0123456789ab"));
        for bad in [
            "",
            "-x",
            "X",
            "a b",
            "x'; id; echo '",
            "a$(id)",
            "a;b",
            &"a".repeat(64),
        ] {
            assert!(!is_slug(bad), "{bad}");
        }
    }

    #[test]
    fn domain_validation() {
        assert!(validate_domain("onehealthclinics.com").is_ok());
        assert!(validate_domain("shop.a-b.example.co").is_ok());
        for bad in [
            "",
            "x.com;id",
            "$(id).com",
            "a..b",
            "-a.com",
            "a.com-",
            "a b.com",
            "a.com\n",
        ] {
            assert!(validate_domain(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn stripe_account_validation() {
        assert!(validate_stripe_account("acct_1AbC23").is_ok());
        for bad in ["acct_", "acct_1;id", "xacct_1", "acct_1 2", ""] {
            assert!(validate_stripe_account(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn env_key_validation() {
        assert!(validate_env_key("JWT_SECRET").is_ok());
        assert!(validate_env_key("_X1").is_ok());
        for bad in [".*", "", "1A", "a_b", "A=B", "A B", "A.B"] {
            assert!(validate_env_key(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn quoting() {
        assert_eq!(sh_quote("a'b"), "'a'\\''b'");
        assert_eq!(sql_literal("a'b"), "'a''b'");
    }
}
