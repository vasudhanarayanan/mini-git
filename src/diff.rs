/// Produces a line-level edit script between two texts, using the longest
/// common subsequence as the set of unchanged (context) lines.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_input_is_all_context() {
        let diff = diff_lines("a\nb\nc", "a\nb\nc");
        assert_eq!(
            diff,
            vec![
                DiffLine::Context("a".into()),
                DiffLine::Context("b".into()),
                DiffLine::Context("c".into()),
            ]
        );
    }

    #[test]
    fn empty_to_nonempty_is_all_additions() {
        let diff = diff_lines("", "x\ny");
        assert_eq!(
            diff,
            vec![DiffLine::Added("x".into()), DiffLine::Added("y".into())]
        );
    }

    #[test]
    fn nonempty_to_empty_is_all_removals() {
        let diff = diff_lines("x\ny", "");
        assert_eq!(
            diff,
            vec![DiffLine::Removed("x".into()), DiffLine::Removed("y".into())]
        );
    }

    #[test]
    fn single_line_change_keeps_surrounding_context() {
        // Middle line changes; first and last are preserved as context.
        let diff = diff_lines("a\nb\nc", "a\nB\nc");
        assert_eq!(
            diff,
            vec![
                DiffLine::Context("a".into()),
                DiffLine::Removed("b".into()),
                DiffLine::Added("B".into()),
                DiffLine::Context("c".into()),
            ]
        );
    }

    #[test]
    fn insertion_in_middle() {
        let diff = diff_lines("a\nc", "a\nb\nc");
        assert_eq!(
            diff,
            vec![
                DiffLine::Context("a".into()),
                DiffLine::Added("b".into()),
                DiffLine::Context("c".into()),
            ]
        );
    }

    #[test]
    fn lcs_picks_longest_common_run() {
        // The common subsequence between the two is [a, c]; only b/x differ.
        let old = vec!["a", "b", "c"];
        let new = vec!["a", "x", "c"];
        assert_eq!(longest_common_subsequence(&old, &new), vec![(0, 0), (2, 2)]);
    }

    #[test]
    fn lcs_of_disjoint_sequences_is_empty() {
        let old = vec!["a", "b"];
        let new = vec!["c", "d"];
        assert!(longest_common_subsequence(&old, &new).is_empty());
    }

    #[test]
    fn diff_line_display_uses_git_prefixes() {
        assert_eq!(DiffLine::Context("x".into()).to_string(), " x");
        assert_eq!(DiffLine::Added("x".into()).to_string(), "+x");
        assert_eq!(DiffLine::Removed("x".into()).to_string(), "-x");
    }

    #[test]
    fn format_diff_emits_header_and_body() {
        let out = format_diff("file.txt", "a", "b");
        assert!(out.contains("diff --mini-git a/file.txt b/file.txt"));
        assert!(out.contains("--- a/file.txt"));
        assert!(out.contains("+++ b/file.txt"));
        assert!(out.contains("-a"));
        assert!(out.contains("+b"));
    }
}
