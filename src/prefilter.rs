use aho_corasick::{AhoCorasick, BuildError};
use itertools::Itertools;

use crate::{source_hier::SourceFileID, StatementsInFile};

/// Identifies a single log statement: the file it is in and its index in that file's log statements
pub(crate) type StatementID = (SourceFileID, usize);

#[derive(Debug)]
pub(crate) struct AhoPrefilter {
    ac: AhoCorasick,
    ids: Vec<StatementID>,
    always_check: Vec<StatementID>,
}

impl AhoPrefilter {
    pub(crate) fn new<'a>(
        files: impl Iterator<Item = &'a StatementsInFile>,
    ) -> Result<Self, BuildError> {
        let mut longest = Vec::new();
        let mut ids = Vec::new();
        let mut always_check = Vec::new();
        for file in files {
            for (idx, stmt) in file.log_statements.iter().enumerate() {
                let id = (file.id, idx);
                // XXX: might have to widen to include other cases
                if stmt.literals.is_empty() || stmt.literals.iter().any(|s| s.contains('\\')) {
                    always_check.push(id);
                    continue;
                }

                let longest_literal = stmt.literals.iter().max_by_key(|s| s.len());
                if let Some(literal) = longest_literal {
                    longest.push(literal);
                    ids.push(id);
                }
            }
        }

        let ac = AhoCorasick::new(longest)?;

        Ok(AhoPrefilter {
            ac,
            ids,
            always_check,
        })
    }

    pub(crate) fn candidates<'a>(
        &'a self,
        body: &'a str,
    ) -> impl Iterator<Item = StatementID> + 'a {
        let matches = self.ac.find_overlapping_iter(body);
        matches
            .into_iter()
            .map(move |m| self.ids[m.pattern().as_usize()])
            .chain(self.always_check.iter().copied())
            .unique()
    }
}
