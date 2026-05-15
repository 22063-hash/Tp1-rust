#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FailedLogin {
    pub user: String,
    pub ip: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseOutcome {
    Failed(FailedLogin),
    Ignored,
    Malformed,
}

pub fn parse_line(line: &str) -> ParseOutcome {
    if line.contains("Accepted password") {
        return ParseOutcome::Ignored;
    }

    if line.contains("Invalid user") && !line.contains("Failed password") {
        return ParseOutcome::Ignored;
    }

    if !line.contains("Failed password") {
        return ParseOutcome::Malformed;
    }

    let words: Vec<&str> = line.split_whitespace().collect();

    let from_pos = match words.iter().position(|word| *word == "from") {
        Some(pos) => pos,
        None => return ParseOutcome::Malformed,
    };

    let ip = match words.get(from_pos + 1) {
        Some(value) => value.to_string(),
        None => return ParseOutcome::Malformed,
    };

    let user = if line.contains("invalid user") {
        let user_pos = match words.iter().position(|word| *word == "user") {
            Some(pos) => pos,
            None => return ParseOutcome::Malformed,
        };

        match words.get(user_pos + 1) {
            Some(value) => value.to_string(),
            None => return ParseOutcome::Malformed,
        }
    } else {
        let for_pos = match words.iter().position(|word| *word == "for") {
            Some(pos) => pos,
            None => return ParseOutcome::Malformed,
        };

        match words.get(for_pos + 1) {
            Some(value) => value.to_string(),
            None => return ParseOutcome::Malformed,
        }
    };

    ParseOutcome::Failed(FailedLogin { user, ip })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_failed_login_for_normal_user() {
        let line = "Jan 10 08:16:03 srv01 sshd[1002]: Failed password for root from 198.51.100.23 port 55432 ssh2";

        let result = parse_line(line);

        assert_eq!(
            result,
            ParseOutcome::Failed(FailedLogin {
                user: "root".to_string(),
                ip: "198.51.100.23".to_string(),
            })
        );
    }

    #[test]
    fn parses_failed_login_for_invalid_user() {
        let line = "Jan 10 08:15:21 srv01 sshd[1001]: Failed password for invalid user admin from 203.0.113.10 port 34567 ssh2";

        let result = parse_line(line);

        assert_eq!(
            result,
            ParseOutcome::Failed(FailedLogin {
                user: "admin".to_string(),
                ip: "203.0.113.10".to_string(),
            })
        );
    }

    #[test]
    fn accepted_login_is_ignored() {
        let line = "Jan 10 08:16:44 srv01 sshd[1003]: Accepted password for student from 192.0.2.15 port 44822 ssh2";

        let result = parse_line(line);

        assert_eq!(result, ParseOutcome::Ignored);
    }

    #[test]
    fn malformed_line_does_not_crash() {
        let line = "MALFORMED LINE WITHOUT EXPECTED SSH FIELDS";

        let result = parse_line(line);

        assert_eq!(result, ParseOutcome::Malformed);
    }
}
