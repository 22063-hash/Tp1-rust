use std::collections::HashMap;

use crate::parser::FailedLogin;

pub fn count_by_ip(events: &[FailedLogin]) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for event in events {
        *counts.entry(event.ip.clone()).or_insert(0) += 1;
    }

    let mut results: Vec<(String, usize)> = counts.into_iter().collect();
    results.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    results
}

pub fn count_by_user(events: &[FailedLogin]) -> Vec<(String, usize)> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for event in events {
        *counts.entry(event.user.clone()).or_insert(0) += 1;
    }

    let mut results: Vec<(String, usize)> = counts.into_iter().collect();
    results.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    results
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn counts_failed_logins_by_ip() {
        let events = vec![
            FailedLogin {
                user: "root".to_string(),
                ip: "198.51.100.23".to_string(),
            },
            FailedLogin {
                user: "admin".to_string(),
                ip: "203.0.113.10".to_string(),
            },
            FailedLogin {
                user: "test".to_string(),
                ip: "203.0.113.10".to_string(),
            },
        ];

        let result = count_by_ip(&events);

        assert_eq!(
            result,
            vec![
                ("203.0.113.10".to_string(), 2),
                ("198.51.100.23".to_string(), 1),
            ]
        );
    }
}
