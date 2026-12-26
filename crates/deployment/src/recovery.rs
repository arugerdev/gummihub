use std::fs;

use gummi_core::{Blocker, Observed, RelativePath};
use gummi_storage::{Leftover, Operation, Step};

use crate::{Deployment, PRESERVED, Result, checkpoint, files};

#[derive(Debug, PartialEq, Eq)]
pub enum Recovery {
    /// There was nothing to recover, or the previous state is back.
    Restored,
    /// Someone else changed these files after the interruption. They were not touched.
    Conflicts(Vec<RelativePath>),
}

enum Undo {
    /// The step never moved this file, or it was already undone.
    Nothing,
    Reverse {
        take_out: bool,
        put_back: bool,
    },
    Conflict,
}

impl Deployment {
    /// Returns the installation to how it was before an interrupted operation.
    /// With `keep_external`, files changed by others stay and the rest is restored.
    pub fn recover(
        &mut self,
        keep_external: bool,
        ready: &dyn Fn() -> std::result::Result<(), Blocker>,
    ) -> Result<Recovery> {
        ready()?;
        let outcome = match self.journal.pending()? {
            Some(operation) => self.roll_back(&operation, keep_external, ready)?,
            None => Recovery::Restored,
        };
        if outcome == Recovery::Restored {
            self.tidy();
        }
        Ok(outcome)
    }

    /// Safe to repeat: it looks at where each file is, not at what was done before.
    pub(crate) fn roll_back(
        &mut self,
        operation: &Operation,
        keep_external: bool,
        ready: &dyn Fn() -> std::result::Result<(), Blocker>,
    ) -> Result<Recovery> {
        let mut steps = Vec::new();
        let mut conflicts = Vec::new();
        for step in &operation.steps {
            let undo = self.examine(step)?;
            if matches!(undo, Undo::Conflict) {
                conflicts.push(step.path.clone());
            }
            steps.push((step, undo));
        }
        if !conflicts.is_empty() && !keep_external {
            return Ok(Recovery::Conflicts(conflicts));
        }
        // Reading every file can take long enough for the game to start.
        ready()?;

        let mut leftovers = Vec::new();
        for (index, (step, undo)) in steps.iter().enumerate().rev() {
            let done = match undo {
                Undo::Nothing => true,
                Undo::Reverse { take_out, put_back } => self.reverse(step, *take_out, *put_back)?,
                Undo::Conflict => false,
            };
            if done {
                continue;
            }
            if !keep_external {
                return Ok(Recovery::Conflicts(vec![step.path.clone()]));
            }
            leftovers.extend(step.undo.iter().map(|undo| Leftover {
                name: undo.clone(),
                preserve_as: Some(format!(
                    "{PRESERVED}\\{}-{index}-{}",
                    operation.id,
                    step.path.file_name()
                )),
            }));
        }
        checkpoint();
        self.journal.abandon(operation, &leftovers)?;
        self.tidy();
        Ok(Recovery::Restored)
    }

    /// False if someone changed the file after it was examined.
    fn reverse(&self, step: &Step, take_out: bool, put_back: bool) -> Result<bool> {
        let target = step.path.under(&self.root);
        if let (true, Some(source), Some(after)) = (take_out, &step.source, step.after) {
            checkpoint();
            if !files::move_if_unchanged(&target, &self.own(source), after)? {
                return Ok(false);
            }
        }
        if let (true, Some(undo)) = (put_back, &step.undo) {
            checkpoint();
            // The user may have deleted the folder after the interruption.
            if let Some(folder) = target.parent() {
                files::at(folder, fs::create_dir_all(folder))?;
            }
            files::move_new(&self.own(undo), &target)?;
        }
        Ok(true)
    }

    fn examine(&self, step: &Step) -> Result<Undo> {
        let present = |name: &Option<String>| match name {
            Some(name) => files::exists(&self.own(name)),
            None => Ok(false),
        };
        let left_source = step.source.is_some() && !present(&step.source)?;
        let set_aside = present(&step.undo)?;
        let on_disk = files::observe(&self.root, &step.path)?;
        let is_ours = left_source && step.after.map(Observed::File) == Some(on_disk);

        Ok(match (step.before, set_aside) {
            // The original was moved away, so the place holds our file, nothing, or a stranger.
            (Some(_), true) if is_ours || on_disk == Observed::Absent => Undo::Reverse {
                take_out: is_ours,
                put_back: true,
            },
            (Some(_), true) => Undo::Conflict,
            // The original never moved, unless our file is there and the backup is gone.
            (Some(_), false) if is_ours => Undo::Conflict,
            (Some(_), false) => Undo::Nothing,
            (None, _) if is_ours => Undo::Reverse {
                take_out: true,
                put_back: false,
            },
            (None, _) if left_source && on_disk != Observed::Absent => Undo::Conflict,
            (None, _) => Undo::Nothing,
        })
    }
}
