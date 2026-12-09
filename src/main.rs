use eco_finance_workload_scheduler::{PortfolioJob, PortfolioTask, schedule};

fn main() {
    let jobs = [
        PortfolioJob {
            id: "sample-reconcile-01".into(),
            portfolio_id: "sample-portfolio".into(),
            task: PortfolioTask::ReconcilePositions,
            due_epoch: 100,
            priority: 3,
            active: true,
        },
        PortfolioJob {
            id: "sample-statement-01".into(),
            portfolio_id: "sample-portfolio".into(),
            task: PortfolioTask::PrepareStatement,
            due_epoch: 110,
            priority: 2,
            active: true,
        },
    ];
    match schedule(&jobs, 2, 105) {
        Ok(selection) => println!(
            "Synthetic portfolio operations scheduled: {:?}; waiting={}",
            selection.selected, selection.waiting
        ),
        Err(error) => {
            eprintln!("selection failed: {error:?}");
            std::process::exit(1);
        }
    }
}
