/// Myers diff algorithm — produces minimal edit script between two sequences.
pub fn diff_lines(old: &str, new: &str) -> Vec<DiffLine> {
    let old_lines: Vec<&str> = old.lines().collect();
    let new_lines: Vec<&str> = new.lines().collect();

    let lcs = longest_common_subsequence(&old_lines, &new_lines);
    let mut result = Vec::new();

    let mut old_idx = 0;
    let mut new_idx = 0;

    for (oi, ni) in lcs {
        while old_idx < oi {
            result.push(DiffLine::Removed(old_lines[old_idx].to_string()));
            old_idx += 1;
        }
        while new_idx < ni {
            result.push(DiffLine::Added(new_lines[new_idx].to_string()));
            new_idx += 1;
        }
        result.push(DiffLine::Context(old_lines[old_idx].to_string()));
        old_idx += 1;
        new_idx += 1;
    }

    while old_idx < old_lines.len() {
        result.push(DiffLine::Removed(old_lines[old_idx].to_string()));
        old_idx += 1;
    }
    while new_idx < new_lines.len() {
        result.push(DiffLine::Added(new_lines[new_idx].to_string()));
        new_idx += 1;
    }

    result
}

#[derive(Debug, Clone, PartialEq)]
pub enum DiffLine {
    Context(String),
    Added(String),
    Removed(String),
}

impl std::fmt::Display for DiffLine {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DiffLine::Context(l) => write!(f, " {}", l),
            DiffLine::Added(l) => write!(f, "+{}", l),
            DiffLine::Removed(l) => write!(f, "-{}", l),
        }
    }
}

/// LCS via dynamic programming — returns pairs of (old_index, new_index).
fn longest_common_subsequence<'a>(old: &[&'a str], new: &[&'a str]) -> Vec<(usize, usize)> {
    let m = old.len();
    let n = new.len();

    let mut dp = vec![vec![0u32; n + 1]; m + 1];

    for i in 1..=m {
        for j in 1..=n {
            if old[i - 1] == new[j - 1] {
                dp[i][j] = dp[i - 1][j - 1] + 1;
            } else {
                dp[i][j] = dp[i - 1][j].max(dp[i][j - 1]);
            }
        }
    }

    // Backtrack
    let mut result = Vec::new();
    let mut i = m;
    let mut j = n;
    while i > 0 && j > 0 {
        if old[i - 1] == new[j - 1] {
            result.push((i - 1, j - 1));
            i -= 1;
            j -= 1;
        } else if dp[i - 1][j] >= dp[i][j - 1] {
            i -= 1;
        } else {
            j -= 1;
        }
    }

    result.reverse();
    result
}

pub fn format_diff(path: &str, old_content: &str, new_content: &str) -> String {
    let lines = diff_lines(old_content, new_content);
    let mut output = String::new();
    output.push_str(&format!("diff --mini-git a/{} b/{}\n", path, path));
    output.push_str(&format!("--- a/{}\n", path));
    output.push_str(&format!("+++ b/{}\n", path));

    for line in &lines {
        output.push_str(&format!("{}\n", line));
    }
    output
}
