use unicode_casefold::UnicodeCaseFold;

#[derive(Debug, PartialEq, Eq)]
pub struct CustomerIdentity {
    pub name: String,
    pub code: Option<String>,
    pub normalized_code: Option<String>,
    pub address: Option<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct EmptyCustomerName;

impl CustomerIdentity {
    pub fn new(
        name: &str,
        code: Option<&str>,
        address: Option<&str>,
    ) -> Result<Self, EmptyCustomerName> {
        let name = name.trim();
        if name.is_empty() {
            return Err(EmptyCustomerName);
        }

        let code = optional_text(code);
        let normalized_code = code.as_deref().map(fold_customer_code);
        Ok(Self {
            name: name.to_owned(),
            code,
            normalized_code,
            address: optional_text(address),
        })
    }
}

pub fn fold_customer_code(code: &str) -> String {
    code.case_fold().collect()
}

pub fn fold_customer_name(name: &str) -> String {
    name.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .case_fold()
        .collect()
}

/// Computes a natural sort key for customer codes so that:
/// - Customers with codes appear before customers without codes (`0` vs `1`)
/// - Alphabetical prefix comes first (case-folded), followed by numeric value if present
pub fn customer_code_sort_key(code: Option<&str>) -> (u8, String, u64, String) {
    let Some(raw) = code.map(str::trim).filter(|c| !c.is_empty()) else {
        return (1, String::new(), u64::MAX, String::new());
    };
    let folded = fold_customer_code(raw);
    let prefix_end = folded
        .find(|ch: char| ch.is_ascii_digit())
        .unwrap_or(folded.len());
    let (prefix, rest) = folded.split_at(prefix_end);
    let num_end = rest
        .find(|ch: char| !ch.is_ascii_digit())
        .unwrap_or(rest.len());
    let (digits, suffix) = rest.split_at(num_end);
    let number = if digits.is_empty() {
        u64::MAX
    } else {
        digits.parse::<u64>().unwrap_or(u64::MAX)
    };
    (0, prefix.to_owned(), number, suffix.to_owned())
}

/// Generates the next customer code based on the maximum numeric value among existing codes.
/// Searches for codes with a letter/prefix followed by digits (defaulting to prefix `"P"` and 3-digit padding, e.g. `P001`, `P018`).
pub fn next_customer_code<'a>(existing_codes: impl IntoIterator<Item = &'a str>) -> String {
    let mut max_p_num: Option<(u64, usize)> = None;
    let mut max_other: Option<(String, u64, usize)> = None;

    for raw in existing_codes {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            continue;
        }
        // Extract leading non-digit prefix and trailing digits
        let Some(first_digit_idx) = trimmed.find(|ch: char| ch.is_ascii_digit()) else {
            continue;
        };
        if first_digit_idx == 0 {
            continue;
        }
        let (prefix, digits_part) = trimmed.split_at(first_digit_idx);
        if !digits_part.chars().all(|ch| ch.is_ascii_digit()) {
            continue;
        }
        let Ok(num) = digits_part.parse::<u64>() else {
            continue;
        };
        let width = digits_part.len().max(3);
        if prefix.eq_ignore_ascii_case("P") {
            match max_p_num {
                Some((curr_max, curr_w)) if num > curr_max => {
                    max_p_num = Some((num, width.max(curr_w)));
                }
                None => {
                    max_p_num = Some((num, width));
                }
                _ => {}
            }
        } else {
            let upper_prefix = prefix.to_uppercase();
            match &max_other {
                Some((_, curr_max, curr_w)) if num > *curr_max => {
                    max_other = Some((upper_prefix, num, width.max(*curr_w)));
                }
                None => {
                    max_other = Some((upper_prefix, num, width));
                }
                _ => {}
            }
        }
    }

    if let Some((max_num, width)) = max_p_num {
        let next = max_num.saturating_add(1);
        return format!("P{next:0width$}");
    }
    if let Some((prefix, max_num, width)) = max_other {
        let next = max_num.saturating_add(1);
        return format!("{prefix}{next:0width$}");
    }
    "P001".to_owned()
}

fn optional_text(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_owned)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_identity_and_case_folds_codes() {
        let customer = CustomerIdentity::new(" Contoh ", Some(" Straße "), None).unwrap();
        assert_eq!(customer.name, "Contoh");
        assert_eq!(customer.code.as_deref(), Some("Straße"));
        assert_eq!(customer.normalized_code.as_deref(), Some("strasse"));
    }

    #[test]
    fn rejects_blank_names_and_clears_blank_optional_fields() {
        assert_eq!(
            CustomerIdentity::new(" \u{2003}", None, None),
            Err(EmptyCustomerName)
        );
        let customer = CustomerIdentity::new("Contoh", Some(" "), Some(" ")).unwrap();
        assert_eq!(customer.code, None);
        assert_eq!(customer.normalized_code, None);
        assert_eq!(customer.address, None);
    }

    #[test]
    fn generates_next_code_from_largest_number_and_sorts_naturally() {
        let codes = ["P001", "P002", "P017", "P005"];
        assert_eq!(next_customer_code(codes), "P018");
        assert_eq!(next_customer_code(std::iter::empty::<&str>()), "P001");

        let mut list = vec![Some("P017"), None, Some("P002"), Some("P001"), Some("P100")];
        list.sort_by_key(|c| customer_code_sort_key(*c));
        assert_eq!(
            list,
            vec![Some("P001"), Some("P002"), Some("P017"), Some("P100"), None]
        );
    }
}
