#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PortfolioTask {
    ReconcilePositions,
    RefreshCashSnapshot,
    PrepareStatement,
    ValidateImport,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortfolioJob {
    pub id: String,
    pub portfolio_id: String,
    pub task: PortfolioTask,
    pub due_epoch: i64,
    pub priority: u8,
    pub active: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Schedule {
    pub selected: Vec<PortfolioJob>,
    pub deferred_due: usize,
    pub waiting: usize,
    pub inactive: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ScheduleError {
    EmptyId,
    InvalidLimit,
    InvalidTime,
    DuplicateId,
}

pub fn schedule(
    jobs: &[PortfolioJob],
    limit: usize,
    now_epoch: i64,
) -> Result<Schedule, ScheduleError> {
    if limit == 0 {
        return Err(ScheduleError::InvalidLimit);
    }
    if now_epoch < 0 {
        return Err(ScheduleError::InvalidTime);
    }
    let mut seen = std::collections::BTreeSet::new();
    let mut due = Vec::new();
    let mut waiting = 0;
    let mut inactive = 0;
    for job in jobs {
        if job.id.trim().is_empty() || job.portfolio_id.trim().is_empty() {
            return Err(ScheduleError::EmptyId);
        }
        if job.due_epoch < 0 {
            return Err(ScheduleError::InvalidTime);
        }
        if !seen.insert(job.id.as_str()) {
            return Err(ScheduleError::DuplicateId);
        }
        if !job.active {
            inactive += 1;
        } else if job.due_epoch > now_epoch {
            waiting += 1;
        } else {
            due.push(job);
        }
    }
    due.sort_by(|left, right| {
        left.due_epoch
            .cmp(&right.due_epoch)
            .then_with(|| right.priority.cmp(&left.priority))
            .then_with(|| left.id.cmp(&right.id))
    });
    let deferred_due = due.len().saturating_sub(limit);
    let selected = due.into_iter().take(limit).cloned().collect();
    Ok(Schedule {
        selected,
        deferred_due,
        waiting,
        inactive,
    })
}

#[cfg(test)]
mod tests {
    use super::{PortfolioJob, PortfolioTask, Schedule, ScheduleError, schedule};

    fn job(id: &str, due_epoch: i64, priority: u8, active: bool) -> PortfolioJob {
        PortfolioJob {
            id: id.into(),
            portfolio_id: "sample-portfolio".into(),
            task: PortfolioTask::ReconcilePositions,
            due_epoch,
            priority,
            active,
        }
    }

    #[test]
    fn schedules_due_portfolio_operations_with_stable_ties() {
        let result = schedule(
            &[
                job("later", 90, 9, true),
                job("z-tie", 80, 2, true),
                job("a-tie", 80, 2, true),
                job("priority", 80, 5, true),
                job("future", 120, 10, true),
                job("paused", 1, 10, false),
            ],
            2,
            100,
        )
        .expect("valid schedule");
        assert_eq!(
            result,
            Schedule {
                selected: vec![job("priority", 80, 5, true), job("a-tie", 80, 2, true)],
                deferred_due: 2,
                waiting: 1,
                inactive: 1,
            }
        );
    }

    #[test]
    fn rejects_invalid_time_limit_and_duplicate_ids() {
        assert_eq!(schedule(&[], 0, 0), Err(ScheduleError::InvalidLimit));
        assert_eq!(schedule(&[], 1, -1), Err(ScheduleError::InvalidTime));
        assert_eq!(
            schedule(&[job("same", 1, 1, true), job("same", 2, 1, true)], 1, 2),
            Err(ScheduleError::DuplicateId)
        );
        assert_eq!(
            schedule(&[job("bad", -1, 1, true)], 1, 2),
            Err(ScheduleError::InvalidTime)
        );
    }

    #[test]
    fn rejects_blank_portfolio_and_job_identifiers() {
        let mut invalid = job(" ", 1, 1, true);
        assert_eq!(
            schedule(&[invalid.clone()], 1, 2),
            Err(ScheduleError::EmptyId)
        );
        invalid.id = "valid".into();
        invalid.portfolio_id = "  ".into();
        assert_eq!(schedule(&[invalid], 1, 2), Err(ScheduleError::EmptyId));
    }
}
