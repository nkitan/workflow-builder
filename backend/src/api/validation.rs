use crate::error::AppError;

/// Trim and validate a required, length-bounded text field.
pub fn required_text(field: &str, value: &str, max_len: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field} must not be empty")));
    }
    if trimmed.chars().count() > max_len {
        return Err(AppError::Validation(format!(
            "{field} must be at most {max_len} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// Trim an optional text field, treating a blank value as `None`.
pub fn optional_text(
    field: &str,
    value: Option<String>,
    max_len: usize,
) -> Result<Option<String>, AppError> {
    match value {
        None => Ok(None),
        Some(raw) => {
            let trimmed = raw.trim();
            if trimmed.is_empty() {
                return Ok(None);
            }
            if trimmed.chars().count() > max_len {
                return Err(AppError::Validation(format!(
                    "{field} must be at most {max_len} characters"
                )));
            }
            Ok(Some(trimmed.to_string()))
        }
    }
}

/// Map unique constraint violations to a 409 with a friendly message.
pub fn map_unique_violation(err: sqlx::Error, message: &str) -> AppError {
    if let sqlx::Error::Database(db_err) = &err {
        if db_err.is_unique_violation() {
            return AppError::Conflict(message.to_string());
        }
    }
    AppError::from(err)
}

/// Optional pagination query parameters with safe bounds.
#[derive(Debug, serde::Deserialize)]
pub struct Pagination {
    pub limit: Option<i64>,
    pub offset: Option<i64>,
}

impl Pagination {
    pub fn limit_or_default(&self, default: i64, max: i64) -> i64 {
        self.limit.unwrap_or(default).clamp(1, max)
    }

    pub fn offset_or_zero(&self) -> i64 {
        self.offset.unwrap_or(0).max(0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn required_text_trims_and_limits() {
        assert_eq!(required_text("Name", "  hello ", 10).unwrap(), "hello");
        assert!(required_text("Name", "   ", 10).is_err());
        assert!(required_text("Name", "12345678901", 10).is_err());
    }

    #[test]
    fn optional_text_blank_becomes_none() {
        assert_eq!(
            optional_text("Description", Some("  ".to_string()), 5).unwrap(),
            None
        );
        assert_eq!(
            optional_text("Description", Some(" hi ".to_string()), 5).unwrap(),
            Some("hi".to_string())
        );
        assert!(optional_text("Description", Some("toolong".to_string()), 5).is_err());
    }

    #[test]
    fn pagination_clamps_to_bounds() {
        let p = Pagination {
            limit: Some(1000),
            offset: Some(-5),
        };
        assert_eq!(p.limit_or_default(50, 100), 100);
        assert_eq!(p.offset_or_zero(), 0);
        let p = Pagination {
            limit: None,
            offset: None,
        };
        assert_eq!(p.limit_or_default(50, 100), 50);
        assert_eq!(p.offset_or_zero(), 0);
    }
}
