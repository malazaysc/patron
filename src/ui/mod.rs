use std::collections::HashMap;

use crate::bootstrap::BootstrapStatus;
use crate::db::{
    ActivityEventRecord, HumanActionRecord, IntakeMessageRecord, IntakeSessionRecord,
    StageRunRecord, StateTransitionRecord, TaskRecord, WorkingArtifactRecord,
};

pub struct SetupView<'a> {
    pub bootstrap: &'a BootstrapStatus,
}

pub struct DashboardView<'a> {
    pub bootstrap: &'a BootstrapStatus,
    pub runtime_root: &'a std::path::Path,
    pub tasks: &'a [TaskRecord],
    pub active_runs: &'a [StageRunRecord],
    pub intake_sessions: &'a [IntakeSessionRecord],
    pub selected_task: Option<&'a TaskRecord>,
    pub selected_activity: &'a [ActivityEventRecord],
    pub selected_human_actions: &'a [HumanActionRecord],
    pub selected_live_log: Option<&'a str>,
    pub selected_review_report: Option<&'a str>,
    pub selected_qa_report: Option<&'a str>,
    pub selected_pr_summary: Option<&'a str>,
}

pub struct BoardView<'a> {
    pub tasks: &'a [TaskRecord],
    pub active_runs: &'a [StageRunRecord],
    pub activity: &'a [ActivityEventRecord],
}

pub struct TaskListView<'a> {
    pub tasks: &'a [TaskRecord],
    pub active_runs: &'a [StageRunRecord],
    pub activity: &'a [ActivityEventRecord],
}

pub struct RunsView<'a> {
    pub tasks: &'a [TaskRecord],
    pub active_runs: &'a [StageRunRecord],
    pub runs: &'a [StageRunRecord],
    pub activity: &'a [ActivityEventRecord],
}

pub struct IntakeIndexView<'a> {
    pub sessions: &'a [IntakeSessionRecord],
    pub activity: &'a [ActivityEventRecord],
}

pub struct IntakeDetailView<'a> {
    pub session: &'a IntakeSessionRecord,
    pub messages: &'a [IntakeMessageRecord],
    pub activity: &'a [ActivityEventRecord],
}

pub struct TaskDetailView<'a> {
    pub task: &'a TaskRecord,
    pub queued_stage: Option<&'a str>,
    pub active_runs: &'a [StageRunRecord],
    pub activity: &'a [ActivityEventRecord],
    pub transitions: &'a [StateTransitionRecord],
    pub stage_runs: &'a [StageRunRecord],
    pub live_log: Option<&'a str>,
    pub artifacts: &'a [WorkingArtifactRecord],
    pub human_actions: &'a [HumanActionRecord],
    pub qa_report: Option<&'a str>,
    pub qa_log: Option<&'a str>,
    pub review_report: Option<&'a str>,
    pub pr_summary: Option<&'a str>,
}

pub fn render_setup(view: SetupView<'_>) -> String {
    let init_command = if view.bootstrap.repo.is_git_repo {
        "patron init"
    } else {
        "patron init --git"
    };
    let setup_copy = if view.bootstrap.repo.is_git_repo {
        "Patron no longer creates runtime state implicitly on server start. Run the explicit init step, then reload the app."
    } else {
        "This directory is not a git repository yet. Patron can initialize git for you, but only when you run the explicit onboarding command."
    };
    let blockers = if view.bootstrap.blockers.is_empty() {
        "<li>No blocking issues detected.</li>".to_string()
    } else {
        view.bootstrap
            .blockers
            .iter()
            .map(|entry| format!("<li>{}</li>", html_escape(entry)))
            .collect::<Vec<_>>()
            .join("")
    };
    let warnings = if view.bootstrap.warnings.is_empty() {
        "<li>No warnings detected.</li>".to_string()
    } else {
        view.bootstrap
            .warnings
            .iter()
            .map(|entry| format!("<li>{}</li>", html_escape(entry)))
            .collect::<Vec<_>>()
            .join("")
    };
    let requirements = view
        .bootstrap
        .requirements
        .iter()
        .map(|requirement| {
            format!(
                "<li><strong>{}</strong> <span class=\"status-badge status-{}\">{}</span><br><small>{}</small></li>",
                html_escape(requirement.name),
                if requirement.ok { "ready-for-development" } else { "blocked" },
                if requirement.ok { "ok" } else { "missing" },
                html_escape(&requirement.detail)
            )
        })
        .collect::<Vec<_>>()
        .join("");

    let body = format!(
        "<section class=\"hero\">\
           <div>\
             <p class=\"eyebrow\">Setup</p>\
             <h1>Initialize Patron for this repository.</h1>\
             <p class=\"lede\">{}</p>\
             <div class=\"hero-actions\">\
               <code>{}</code>\
               <a class=\"button secondary\" href=\"https://github.com/malazaysc/patron/blob/main/README.md\">Open Getting Started Guide</a>\
             </div>\
           </div>\
           <div class=\"hero-panel\">\
             <div class=\"metric\"><span class=\"metric-value\">{}</span><span class=\"metric-label\">Blockers</span></div>\
             <div class=\"metric\"><span class=\"metric-value\">{}</span><span class=\"metric-label\">Warnings</span></div>\
             <div class=\"metric\"><span class=\"metric-value\">{}</span><span class=\"metric-label\">Repo Ready</span></div>\
             <div class=\"metric\"><span class=\"metric-value\">{}</span><span class=\"metric-label\">Runtime Ready</span></div>\
           </div>\
         </section>\
         <section class=\"dashboard-grid\">\
           <div class=\"dashboard-main\">\
             <section class=\"panel\">\
               <div class=\"panel-header\"><div><p class=\"eyebrow\">Repository</p><h2>{}</h2></div></div>\
               <ul class=\"plain-list\">\
                 <li><strong>Repo root</strong><br><small><code>{}</code></small></li>\
                 <li><strong>Branch</strong><br><small><code>{}</code></small></li>\
                 <li><strong>Runtime root</strong><br><small><code>{}</code></small></li>\
               </ul>\
             </section>\
             <section class=\"panel\">\
               <div class=\"panel-header\"><div><p class=\"eyebrow\">Checks</p><h2>Requirements</h2></div></div>\
               <ul class=\"plain-list\">{}</ul>\
             </section>\
           </div>\
           <aside class=\"dashboard-side\">\
             <section class=\"panel attention-panel\">\
               <div class=\"panel-header\"><div><p class=\"eyebrow\">Action</p><h2>Blockers</h2></div></div>\
               <ul class=\"plain-list\">{}</ul>\
             </section>\
             <section class=\"panel\">\
               <div class=\"panel-header\"><div><p class=\"eyebrow\">Heads Up</p><h2>Warnings</h2></div></div>\
               <ul class=\"plain-list\">{}</ul>\
             </section>\
           </aside>\
         </section>",
        html_escape(setup_copy),
        html_escape(init_command),
        view.bootstrap.blockers.len(),
        view.bootstrap.warnings.len(),
        if view.bootstrap.repo.is_git_repo {
            "yes"
        } else {
            "no"
        },
        if view.bootstrap.initialized {
            "yes"
        } else {
            "no"
        },
        html_escape(&view.bootstrap.repo.repo_name),
        html_escape(&view.bootstrap.repo.repo_root.display().to_string()),
        html_escape(
            view.bootstrap
                .repo
                .git_branch
                .as_deref()
                .unwrap_or("unknown")
        ),
        html_escape(&view.bootstrap.runtime_root.display().to_string()),
        requirements,
        blockers,
        warnings
    );

    app_shell("setup", "Setup", &body, "")
}

pub fn render_dashboard(view: DashboardView<'_>) -> String {
    let body = format!(
        "{}\
         <section class=\"delivery-shell\">\
           <aside class=\"delivery-panel delivery-chat\">{}\
           </aside>\
           <section class=\"delivery-panel delivery-board\">{}{}\
           </section>\
           <aside class=\"delivery-panel delivery-detail\">{}\
           </aside>\
         </section>",
        render_delivery_tabs(),
        render_delivery_chat_panel(&view),
        render_delivery_board_header(&view),
        render_delivery_board(view.tasks, view.selected_task.map(|task| task.id.as_str())),
        render_delivery_detail_panel(&view)
    );

    app_shell(
        "dashboard",
        "Delivery",
        &body,
        &page_refresh_script(!view.active_runs.is_empty()),
    )
}

fn render_delivery_tabs() -> String {
    "<section class=\"delivery-tabs\">\
       <a class=\"delivery-tab active\" href=\"/\">Delivery</a>\
       <a class=\"delivery-tab\" href=\"/runs\">Runs</a>\
       <a class=\"delivery-tab\" href=\"/tasks\">All Tasks</a>\
       <a class=\"delivery-tab\" href=\"/setup\">Setup</a>\
     </section>"
        .to_string()
}

fn render_delivery_chat_panel(view: &DashboardView<'_>) -> String {
    let sessions = if view.intake_sessions.is_empty() {
        "<div class=\"empty-state compact\">No drafts yet. Start by describing one small piece of work.</div>"
            .to_string()
    } else {
        view.intake_sessions
            .iter()
            .take(4)
            .map(|session| {
                format!(
                    "<a class=\"mini-session-link\" href=\"/intake/{}\">\
                       <strong>{}</strong>\
                       <span>{}</span>\
                     </a>",
                    session.id,
                    html_escape(
                        session
                            .draft_title
                            .as_deref()
                            .unwrap_or(&session.initial_goal)
                    ),
                    html_escape(&human_label(&session.status))
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };

    let queue_summary = format!(
        "<div class=\"chat-summary-grid\">\
           <div class=\"summary-chip\"><strong>{}</strong><span>Needs you</span></div>\
           <div class=\"summary-chip\"><strong>{}</strong><span>In motion</span></div>\
           <div class=\"summary-chip\"><strong>{}</strong><span>Total tasks</span></div>\
         </div>",
        count_state(view.tasks, "awaiting_human") + count_state(view.tasks, "blocked"),
        view.tasks
            .iter()
            .filter(|task| matches!(
                task.state.as_str(),
                "planning" | "developing" | "reviewing" | "qa_running"
            ))
            .count(),
        view.tasks.len()
    );

    format!(
        "<section class=\"panel operator-panel\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Easy Mode</p><h2>Tell Patron What You Want</h2></div>\
             <a class=\"button ghost\" href=\"/intake\">Open full intake</a>\
           </div>\
           <p class=\"section-copy\">Start one small task. Patron will ask follow-up questions only if it needs more detail to create a safe draft.</p>\
           <form action=\"/intake\" method=\"post\" class=\"chat-composer compact-chat\">\
             <textarea id=\"quick-goal\" name=\"goal\" rows=\"8\" placeholder=\"Example: Add a contact detail page that shows notes and linked tasks.\"></textarea>\
             <div class=\"form-footer\">\
               <p>Keep tasks small and concrete.</p>\
               <button class=\"button primary\" type=\"submit\">Start Task Draft</button>\
             </div>\
           </form>\
           {}\
         </section>\
         <section class=\"panel\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Continue</p><h2>Recent Drafts</h2></div>\
           </div>\
           <div class=\"mini-session-list\">{}</div>\
         </section>\
         <section class=\"panel compact-panel\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Repo</p><h2>{}</h2></div>\
           </div>\
           <p class=\"section-copy\"><code>{}</code></p>\
         </section>",
        queue_summary,
        sessions,
        html_escape(&view.bootstrap.repo.repo_name),
        html_escape(&view.runtime_root.display().to_string())
    )
}

fn render_delivery_board_header(view: &DashboardView<'_>) -> String {
    format!(
        "<section class=\"panel delivery-board-header\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Workflow</p><h2>What Is Happening Now</h2></div>\
             <div class=\"hero-actions\">\
               <span class=\"toolbar-chip\">Needs you: {}</span>\
               <span class=\"toolbar-chip\">Active: {}</span>\
               <span class=\"toolbar-chip\">Finished by Patron: {}</span>\
             </div>\
           </div>\
           <p class=\"section-copy\">Click any card to inspect it on the right. Ignore raw logs and artifacts unless something looks wrong.</p>\
         </section>\
         {}",
        count_state(view.tasks, "awaiting_human") + count_state(view.tasks, "blocked"),
        view.tasks
            .iter()
            .filter(|task| matches!(
                task.state.as_str(),
                "planning" | "developing" | "reviewing" | "qa_running"
            ))
            .count(),
        count_state(view.tasks, "awaiting_human"),
        render_active_runs_strip(view.active_runs, view.tasks)
    )
}

fn render_delivery_board(tasks: &[TaskRecord], selected_task_id: Option<&str>) -> String {
    let lanes = delivery_lanes()
        .iter()
        .map(|(label, states)| {
            let cards = tasks
                .iter()
                .filter(|task| states.iter().any(|state| *state == task.state))
                .map(|task| {
                    render_delivery_task_card(task, selected_task_id == Some(task.id.as_str()))
                })
                .collect::<Vec<_>>()
                .join("");
            format!(
                "<section class=\"delivery-lane\">\
                   <div class=\"lane-head\">\
                     <div><p class=\"eyebrow\">{}</p><h3>{}</h3></div>\
                     <span class=\"count-pill\">{}</span>\
                   </div>\
                   <div class=\"delivery-card-stack\">{}\
                   </div>\
                 </section>",
                html_escape(label),
                html_escape(label),
                tasks
                    .iter()
                    .filter(|task| states.iter().any(|state| *state == task.state))
                    .count(),
                if cards.is_empty() {
                    "<div class=\"empty-state compact\">Nothing here.</div>".to_string()
                } else {
                    cards
                }
            )
        })
        .collect::<Vec<_>>()
        .join("");

    format!(
        "<div class=\"delivery-board-scroll\"><section class=\"delivery-board-grid\">{}</section></div>",
        lanes
    )
}

fn delivery_lanes() -> [(&'static str, &'static [&'static str]); 5] {
    [
        (
            "Todo",
            &["draft", "ready_for_planning", "ready_for_development"],
        ),
        (
            "In Progress",
            &["planning", "developing", "reviewing", "ready_for_review"],
        ),
        ("In QA", &["ready_for_qa", "qa_running", "ready_for_pr"]),
        (
            "Blocked",
            &["blocked", "fix_required", "failed", "cancelled"],
        ),
        ("Ready for You", &["awaiting_human", "pr_prepared", "done"]),
    ]
}

fn render_delivery_task_card(task: &TaskRecord, selected: bool) -> String {
    let bucket = delivery_bucket_label(&task.state);
    let next_step = next_step_copy(task).0;
    format!(
        "<a class=\"delivery-task-card{}\" href=\"/?task={}\">\
           <span class=\"status-badge status-{}\">{}</span>\
           <h3>{}</h3>\
           <p class=\"task-card-id\"><code>{}</code></p>\
           <p>{}</p>\
           <p class=\"task-card-next\"><strong>Next:</strong> {}</p>\
         </a>",
        if selected { " selected" } else { "" },
        task.id,
        css_state(&task.state),
        html_escape(bucket),
        html_escape(&task.title),
        task.id,
        html_escape(&task.goal),
        html_escape(next_step)
    )
}

fn delivery_bucket_label(state: &str) -> &'static str {
    match state {
        "awaiting_human" => "Ready for You",
        "blocked" | "fix_required" => "Blocked",
        "ready_for_qa" | "qa_running" => "In QA",
        "planning" | "developing" | "reviewing" => "In Progress",
        _ => "Todo",
    }
}

fn render_delivery_detail_panel(view: &DashboardView<'_>) -> String {
    let Some(task) = view.selected_task else {
        return "<section class=\"panel\">\
                  <div class=\"panel-header\"><div><p class=\"eyebrow\">Ticket Details</p><h2>Select a Task</h2></div></div>\
                  <p class=\"section-copy\">Pick any card in the middle board to see its exact status and the single next thing you should do.</p>\
                </section>"
            .to_string();
    };

    let action_html = task_action_buttons(task);
    let actions = if action_html.is_empty() {
        "<span class=\"muted\">No button to press right now. Read the status line below.</span>"
            .to_string()
    } else {
        action_html
    };
    let last_activity = view
        .selected_activity
        .first()
        .map(|event| {
            format!(
                "<p><strong>Last update:</strong> {}<br><small>{}</small></p>",
                html_escape(&event.headline),
                html_escape(&event.created_at)
            )
        })
        .unwrap_or_else(|| {
            "<p><strong>Last update:</strong> No activity recorded yet.</p>".to_string()
        });
    let summary = delivery_status_summary(task);
    let human_actions = if view.selected_human_actions.is_empty() {
        "<p class=\"section-copy\">No human handoff is currently recorded.</p>".to_string()
    } else {
        view.selected_human_actions
            .iter()
            .take(2)
            .map(|action| {
                format!(
                    "<p><strong>{}</strong><br><small>{}</small></p>",
                    html_escape(&action.action_type),
                    html_escape(&action.instructions)
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    let evidence = render_delivery_evidence_summary(view);
    let live_log = view
        .selected_live_log
        .map(render_runner_log)
        .unwrap_or_else(|| "<p class=\"empty-inline\">No live runner log yet.</p>".to_string());

    format!(
        "<section class=\"panel selected-ticket-panel\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Ticket Details</p><h2>{}</h2></div>\
             <a class=\"button ghost\" href=\"/tasks/{}\">Open full page</a>\
           </div>\
           <p class=\"task-meta\"><code>{}</code> <span class=\"status-badge status-{}\">{}</span></p>\
           <p class=\"delivery-status-summary\">{}</p>\
           <div class=\"action-stack next-step-actions\">{}</div>\
           {}\
         </section>\
         <section class=\"panel compact-panel\">\
           <div class=\"panel-header\"><div><p class=\"eyebrow\">What Patron Did</p><h2>Latest Activity</h2></div></div>\
           {}\
         </section>\
         <section class=\"panel compact-panel\">\
           <div class=\"panel-header\"><div><p class=\"eyebrow\">QA / Review</p><h2>Evidence</h2></div></div>\
           {}\
         </section>\
         <section class=\"panel compact-panel\">\
           <div class=\"panel-header\"><div><p class=\"eyebrow\">Human</p><h2>Your Role</h2></div></div>\
           {}\
         </section>\
         <section class=\"panel compact-panel\">\
           <div class=\"panel-header\"><div><p class=\"eyebrow\">Live Log</p><h2>Current Output</h2></div></div>\
           {}\
         </section>",
        html_escape(&task.title),
        task.id,
        task.id,
        css_state(&task.state),
        html_escape(&state_label(&task.state)),
        html_escape(summary),
        actions,
        render_blocked_reason(task),
        last_activity,
        evidence,
        human_actions,
        live_log
    )
}

fn delivery_status_summary(task: &TaskRecord) -> &'static str {
    match task.state.as_str() {
        "draft" | "ready_for_planning" => "This task is waiting for planning. Start there first.",
        "planning" => "Patron is writing the task package right now.",
        "ready_for_development" => "Planning is done. The next step is to start development.",
        "developing" => "Patron is actively working on the code for this task.",
        "ready_for_review" => "Development is done. Review is the next gate.",
        "reviewing" => "Patron is reviewing the current implementation output.",
        "ready_for_qa" => "Review passed. QA is the next thing to run.",
        "qa_running" => "Patron is checking the application and collecting evidence.",
        "fix_required" => "Something failed review or QA. This task needs a fix loop.",
        "ready_for_pr" => "Automation is nearly done. Prepare the PR handoff next.",
        "awaiting_human" => "Patron finished its work. This task is waiting on you.",
        "blocked" => "Patron is blocked and cannot continue automatically.",
        "done" => "This task is complete.",
        _ => "Check the next action below.",
    }
}

fn state_label(state: &str) -> String {
    match state {
        "draft" | "ready_for_planning" => "Ready to plan".to_string(),
        "planning" => "Planning".to_string(),
        "ready_for_development" => "Ready to build".to_string(),
        "developing" => "Building".to_string(),
        "ready_for_review" => "Ready for review".to_string(),
        "reviewing" => "Reviewing".to_string(),
        "ready_for_qa" => "Ready for QA".to_string(),
        "qa_running" => "Running QA".to_string(),
        "fix_required" => "Needs a fix".to_string(),
        "ready_for_pr" => "Ready for PR handoff".to_string(),
        "pr_prepared" => "PR prepared".to_string(),
        "awaiting_human" => "Needs your review".to_string(),
        "blocked" => "Blocked".to_string(),
        "done" => "Done".to_string(),
        "failed" => "Failed".to_string(),
        "cancelled" => "Cancelled".to_string(),
        other => human_label(other),
    }
}

fn human_action_label(action_type: &str) -> String {
    match action_type {
        "review_pr" => "Review the PR handoff".to_string(),
        "approve_plan" => "Approve the plan".to_string(),
        other => human_label(other),
    }
}

fn render_delivery_evidence_summary(view: &DashboardView<'_>) -> String {
    let mut items = Vec::new();
    if view.selected_review_report.is_some() {
        items.push(format!(
            "<p><a href=\"/tasks/{}/artifacts/review_md\">Open review report</a></p>",
            view.selected_task
                .map(|task| task.id.as_str())
                .unwrap_or_default()
        ));
    }
    if view.selected_qa_report.is_some() {
        items.push(format!(
            "<p><a href=\"/tasks/{}/artifacts/qa_report_md\">Open QA report</a></p>",
            view.selected_task
                .map(|task| task.id.as_str())
                .unwrap_or_default()
        ));
    }
    if view.selected_pr_summary.is_some() {
        items.push(format!(
            "<p><a href=\"/tasks/{}/artifacts/pr_summary_md\">Open PR summary</a></p>",
            view.selected_task
                .map(|task| task.id.as_str())
                .unwrap_or_default()
        ));
    }
    if items.is_empty() {
        items.push(
            "<p class=\"section-copy\">No review, QA, or PR evidence has been produced yet.</p>"
                .to_string(),
        );
    }
    items.join("")
}

pub fn render_board(view: BoardView<'_>) -> String {
    let board = render_lane_board(view.tasks, true);
    let body = format!(
        "<section class=\"page-header\">\
            <div><p class=\"eyebrow\">Workflow</p><h1>Board</h1></div>\
            <p class=\"section-copy\">Drag cards to reorder within each lane. Workflow state changes remain explicit and button-driven so the orchestration stays deterministic.</p>\
         </section>\
         {}\
         <section class=\"board-toolbar\">\
            <div class=\"toolbar-chip\">Blocked: {}</div>\
            <div class=\"toolbar-chip\">Awaiting Human: {}</div>\
            <div class=\"toolbar-chip\">Ready For QA: {}</div>\
            <div class=\"toolbar-chip\">Ready For PR: {}</div>\
         </section>\
         {}\
         <section id=\"task-board\" class=\"board-page\">{}</section>",
        render_active_runs_strip(view.active_runs, view.tasks),
        count_state(view.tasks, "blocked"),
        count_state(view.tasks, "awaiting_human"),
        count_state(view.tasks, "ready_for_qa"),
        count_state(view.tasks, "ready_for_pr"),
        render_event_feed(view.activity, "Live Harness Feed", 8),
        board
    );

    app_shell(
        "board",
        "Board",
        &body,
        &format!(
            "{}{}",
            page_refresh_script(!view.active_runs.is_empty()),
            board_drag_script()
        ),
    )
}

pub fn render_tasks_index(view: TaskListView<'_>) -> String {
    let spotlight = filter_tasks(
        view.tasks,
        &[
            "blocked",
            "awaiting_human",
            "fix_required",
            "ready_for_pr",
            "ready_for_qa",
        ],
    );
    let backlog = filter_tasks(
        view.tasks,
        &[
            "draft",
            "ready_for_planning",
            "planning",
            "ready_for_development",
            "developing",
            "ready_for_review",
            "reviewing",
            "pr_prepared",
        ],
    );

    let body = format!(
        "<section class=\"page-header\">\
            <div><p class=\"eyebrow\">Tasks</p><h1>Task Explorer</h1></div>\
            <p class=\"section-copy\">Browse tasks by urgency and jump straight into the detail page when you need the full story.</p>\
         </section>\
         {}\
         <section class=\"panel list-panel\">\
           <div class=\"panel-header\"><div><h2>Needs Attention</h2></div><span class=\"count-pill\">{}</span></div>\
           <div class=\"task-grid\">{}</div>\
         </section>\
         {}\
         <section class=\"panel list-panel\">\
           <div class=\"panel-header\"><div><h2>Everything Else</h2></div><span class=\"count-pill\">{}</span></div>\
           <div class=\"task-grid\">{}</div>\
         </section>",
        render_active_runs_strip(view.active_runs, view.tasks),
        spotlight.len(),
        render_task_grid(&spotlight, true),
        render_event_feed(view.activity, "Recent Events", 8),
        backlog.len(),
        render_task_grid(&backlog, false)
    );

    app_shell(
        "tasks",
        "Tasks",
        &body,
        &page_refresh_script(!view.active_runs.is_empty()),
    )
}

pub fn render_runs(view: RunsView<'_>) -> String {
    let titles = task_title_map(view.tasks);
    let timeline = if view.runs.is_empty() {
        "<div class=\"empty-state\">No stage runs yet.</div>".to_string()
    } else {
        view.runs
            .iter()
            .map(|run| {
                let title = titles
                    .get(&run.task_id)
                    .cloned()
                    .unwrap_or_else(|| run.task_id.clone());
                format!(
                    "<article class=\"run-card status-{}\">\
                       <div class=\"run-card-head\">\
                         <div>\
                           <p class=\"eyebrow\">{}</p>\
                           <h3><a href=\"/tasks/{}\">{}</a></h3>\
                         </div>\
                         <span class=\"status-badge status-{}\">{}</span>\
                       </div>\
                       <p><code>{}</code> • attempt {}</p>\
                       <p>Started {}{}</p>\
                       {}\
                     </article>",
                    css_state(&run.status),
                    html_escape(&run.stage),
                    run.task_id,
                    html_escape(&title),
                    css_state(&run.status),
                    html_escape(&run.status),
                    html_escape(&run.id),
                    run.attempt_number,
                    html_escape(&run.started_at),
                    run.finished_at
                        .as_deref()
                        .map(|finished| format!(" • finished {}", html_escape(finished)))
                        .unwrap_or_default(),
                    run.error_summary
                        .as_deref()
                        .map(|summary| format!(
                            "<p class=\"error-copy\">{}</p>",
                            html_escape(summary)
                        ))
                        .unwrap_or_default()
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };

    let body = format!(
        "<section class=\"page-header\">\
            <div><p class=\"eyebrow\">Execution</p><h1>Runs</h1></div>\
            <p class=\"section-copy\">A global feed of runner activity across planning, development, review, QA, recovery, and PR preparation.</p>\
         </section>\
         {}\
         {}\
         <section class=\"run-grid\">{}</section>",
        render_active_runs_strip(view.active_runs, view.tasks),
        render_event_feed(view.activity, "Recent Events", 8),
        timeline
    );

    app_shell(
        "runs",
        "Runs",
        &body,
        &page_refresh_script(!view.active_runs.is_empty()),
    )
}

pub fn render_intake_index(view: IntakeIndexView<'_>) -> String {
    let sessions = if view.sessions.is_empty() {
        "<div class=\"empty-state\">No intake sessions yet. Start with a delivery goal and let the orchestrator shape it into a real task draft.</div>".to_string()
    } else {
        view.sessions
            .iter()
            .map(render_intake_session_card)
            .collect::<Vec<_>>()
            .join("")
    };
    let body = format!(
        "<section class=\"page-header\">\
            <div><p class=\"eyebrow\">Orchestrator</p><h1>Task-Definition Console</h1></div>\
            <p class=\"section-copy\">Define work conversationally, let Patron ask for missing constraints, and approve a structured draft before it enters the task pipeline.</p>\
         </section>\
         <section class=\"panel intake-console\">\
           <div class=\"panel-header\">\
             <div><h2>Start a new task definition</h2></div>\
             <p class=\"section-copy\">Describe the outcome. Patron will ask follow-up questions only when the intake is too vague to become a trustworthy task draft.</p>\
           </div>\
           <form action=\"/intake\" method=\"post\" class=\"chat-composer\">\
             <label for=\"intake-goal\">Goal</label>\
             <textarea id=\"intake-goal\" name=\"goal\" rows=\"6\" placeholder=\"Describe the desired outcome, key constraints, and any important QA expectations.\"></textarea>\
             <div class=\"form-footer\">\
               <p>This is an intake conversation for the harness, not a free-form chatbot.</p>\
               <button class=\"button primary\" type=\"submit\">Start Orchestrator Intake</button>\
             </div>\
           </form>\
         </section>\
         <div class=\"dashboard-grid\">\
           <div class=\"dashboard-main\">\
             <section class=\"panel list-panel\">\
               <div class=\"panel-header\"><div><h2>Recent Intake Sessions</h2></div><span class=\"count-pill\">{}</span></div>\
               <div class=\"task-grid\">{}</div>\
             </section>\
           </div>\
           <aside class=\"dashboard-side\">{}\
           </aside>\
         </div>",
        view.sessions.len(),
        sessions,
        render_event_feed(view.activity, "Harness Activity", 12)
    );

    app_shell("intake", "Intake", &body, "")
}

pub fn render_intake_detail(view: IntakeDetailView<'_>) -> String {
    let messages = if view.messages.is_empty() {
        "<div class=\"empty-state\">No intake messages yet.</div>".to_string()
    } else {
        view.messages
            .iter()
            .map(render_chat_message)
            .collect::<Vec<_>>()
            .join("")
    };
    let draft_panel = render_intake_draft_panel(view.session);
    let reply_form = if view.session.status == "task_created" {
        "<div class=\"panel success-panel\"><p class=\"section-copy\">This intake session has already been approved into a task. Continue from the task page.</p></div>".to_string()
    } else {
        format!(
            "<section class=\"panel\">\
               <div class=\"panel-header\"><div><h2>{}</h2></div></div>\
               <form action=\"/intake/{}/reply\" method=\"post\" class=\"chat-composer\">\
                 <label for=\"intake-reply\">Reply</label>\
                 <textarea id=\"intake-reply\" name=\"message\" rows=\"5\" placeholder=\"Answer the orchestrator or refine the draft with more context.\"></textarea>\
                 <div class=\"form-footer\">\
                   <p>Patron will either ask one more focused question or refresh the draft.</p>\
                   <button class=\"button secondary\" type=\"submit\">Send Reply</button>\
                 </div>\
               </form>\
             </section>",
            if view.session.status == "draft_ready" {
                "Refine the draft"
            } else {
                "Continue the intake"
            },
            view.session.id
        )
    };
    let body = format!(
        "<section class=\"page-header detail-header\">\
            <div>\
              <p class=\"eyebrow\">Orchestrator Intake</p>\
              <h1>{}</h1>\
              <p class=\"task-meta\"><code>{}</code> <span class=\"status-badge status-{}\">{}</span></p>\
              <p class=\"section-copy\">Goal: {}</p>\
            </div>\
            <aside class=\"detail-actions\">\
              <div class=\"meta-stack\">\
                <span class=\"meta-label\">Created</span><code>{}</code>\
              </div>\
              <a class=\"button secondary\" href=\"/intake\">Back to Intake Queue</a>\
            </aside>\
         </section>\
         <div class=\"dashboard-grid\">\
           <div class=\"dashboard-main\">\
             <section class=\"panel conversation-panel\">\
               <div class=\"panel-header\"><div><h2>Conversation</h2></div></div>\
               <div class=\"chat-thread\">{}</div>\
             </section>\
             {}\
             {}\
           </div>\
           <aside class=\"dashboard-side\">{}\
           </aside>\
         </div>",
        html_escape(
            view.session
                .draft_title
                .as_deref()
                .unwrap_or("Task Definition")
        ),
        view.session.id,
        css_state(&view.session.status),
        human_label(&view.session.status),
        html_escape(&view.session.initial_goal),
        html_escape(&view.session.created_at),
        messages,
        reply_form,
        draft_panel,
        render_event_feed(view.activity, "Harness Activity", 12)
    );

    app_shell("intake", "Intake Detail", &body, "")
}

pub fn render_task_detail(view: TaskDetailView<'_>) -> String {
    let action_html = task_action_buttons(view.task);
    let actions = if action_html.is_empty() {
        "<span class=\"muted\">No immediate automated action is available from this state.</span>"
            .to_string()
    } else {
        action_html
    };
    let mission_card =
        render_task_mission_card(view.task, &actions, view.queued_stage, view.active_runs);
    let tab_nav = [
        ("overview", "Overview"),
        ("evidence", "QA Evidence"),
        ("artifacts", "Artifacts"),
        ("history", "History"),
    ]
    .iter()
    .map(|(id, label)| {
        format!(
            "<button class=\"tab-trigger{}\" type=\"button\" data-tab-target=\"{}\">{}</button>",
            if *id == "overview" { " active" } else { "" },
            id,
            label
        )
    })
    .collect::<Vec<_>>()
    .join("");

    let transitions = render_transitions(view.transitions);
    let stage_runs = render_stage_runs(view.stage_runs);
    let artifacts = render_artifact_links(view.task.id.as_str(), view.artifacts);
    let activity = render_event_feed(view.activity, "Task Activity", 10);
    let live_log = view.live_log.map(render_runner_log).unwrap_or_else(|| {
        "<p class=\"empty-inline\">No live runner log is available yet.</p>".to_string()
    });
    let qa_report = view.qa_report.map(render_preformatted).unwrap_or_else(|| {
        "<p class=\"empty-inline\">No QA report has been generated yet.</p>".to_string()
    });
    let qa_log = view.qa_log.map(render_preformatted).unwrap_or_else(|| {
        "<p class=\"empty-inline\">No QA log has been recorded yet.</p>".to_string()
    });
    let review_report = view
        .review_report
        .map(render_preformatted)
        .unwrap_or_else(|| {
            "<p class=\"empty-inline\">No review report has been generated yet.</p>".to_string()
        });
    let pr_summary = view.pr_summary.map(render_preformatted).unwrap_or_else(|| {
        "<p class=\"empty-inline\">No PR summary has been prepared yet.</p>".to_string()
    });
    let qa_screenshot = view
        .artifacts
        .iter()
        .find(|artifact| artifact.role == "qa_screenshot")
        .map(|_| {
            format!(
                "<img src=\"/tasks/{}/artifacts/qa_screenshot\" alt=\"QA screenshot for {}\" class=\"evidence-image\">",
                view.task.id,
                html_escape(&view.task.id)
            )
        })
        .unwrap_or_else(|| "<p class=\"empty-inline\">No QA screenshot has been captured yet.</p>".to_string());

    let body = format!(
        "<section class=\"page-header detail-header\">\
            <div>\
              <p class=\"eyebrow\">Task Detail</p>\
              <h1>{}</h1>\
              <p class=\"task-meta\"><code>{}</code> <span class=\"status-badge status-{}\">{}</span>{}</p>\
              <p class=\"section-copy\">{}</p>\
            </div>\
            <aside class=\"detail-actions\">\
              <div class=\"meta-stack\">\
                <span class=\"meta-label\">Workspace</span><code>{}</code>\
              </div>\
              <div class=\"meta-stack\">\
                <span class=\"meta-label\">Status</span><strong>{}</strong>\
              </div>\
              <div class=\"action-stack\"><a class=\"button ghost\" href=\"/?task={}\">Back to Delivery</a></div>\
            </aside>\
         </section>\
         {}\
         <section class=\"tab-bar\">{}</section>\
         <section class=\"tab-panel active\" data-tab-panel=\"overview\">\
           <div class=\"detail-grid\">\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>What This Means</h2></div></div>\
               <ul class=\"plain-list\">{}</ul>\
             </div>\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>Live Runner Log</h2></div></div>\
               {}\
             </div>\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>Latest Result</h2></div></div>\
               {}{}\
             </div>\
           </div>\
         </section>\
         <section class=\"tab-panel\" data-tab-panel=\"evidence\">\
           <div class=\"detail-grid\">\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>QA Report</h2></div></div>\
               {}\
             </div>\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>QA Screenshot</h2></div></div>\
               <p><a href=\"/tasks/{}/artifacts/qa_screenshot\">Open raw screenshot</a> • <a href=\"/tasks/{}/artifacts/qa_har\">Open HAR</a> • <a href=\"/tasks/{}/artifacts/qa_log\">Open QA log</a></p>\
               {}\
             </div>\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>QA Log</h2></div></div>\
               {}\
             </div>\
           </div>\
         </section>\
         <section class=\"tab-panel\" data-tab-panel=\"artifacts\">\
           <div class=\"panel\">\
             <div class=\"panel-header\"><div><h2>Artifacts</h2></div></div>\
             <ul class=\"artifact-list\">{}</ul>\
           </div>\
         </section>\
         <section class=\"tab-panel\" data-tab-panel=\"history\">\
           <div class=\"detail-grid\">\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>State History</h2></div></div>\
               <ul class=\"plain-list\">{}</ul>\
             </div>\
             <div class=\"panel\">\
               <div class=\"panel-header\"><div><h2>Stage Runs</h2></div></div>\
               <ul class=\"plain-list\">{}</ul>\
             </div>\
           </div>\
         </section>\
         {}",
        html_escape(&view.task.title),
        view.task.id,
        css_state(&view.task.state),
        state_label(&view.task.state),
        view.task
            .current_stage
            .as_deref()
            .map(|stage| format!(
                " <span class=\"stage-pill\">step={}</span>",
                html_escape(&stage_label(stage))
            ))
            .unwrap_or_default(),
        html_escape(&view.task.goal),
        html_escape(&view.task.workspace_path),
        html_escape(&state_label(&view.task.state)),
        view.task.id,
        mission_card,
        tab_nav,
        render_task_status_list(view.task, view.human_actions),
        live_log,
        render_named_output_block("Review", &review_report)
            .unwrap_or_else(|| "<p class=\"empty-inline\">No review output yet.</p>".to_string()),
        render_named_output_block("PR Summary", &pr_summary).unwrap_or_default(),
        qa_report,
        view.task.id,
        view.task.id,
        view.task.id,
        qa_screenshot,
        qa_log,
        artifacts,
        transitions,
        stage_runs,
        activity
    );

    app_shell(
        "tasks",
        &view.task.title,
        &body,
        &task_tabs_script(view.task, view.queued_stage),
    )
}

fn render_task_mission_card(
    task: &TaskRecord,
    actions: &str,
    queued_stage: Option<&str>,
    active_runs: &[StageRunRecord],
) -> String {
    let (title, copy) = next_step_copy(task);
    let automation = if queued_stage.is_some()
        || matches!(
            task.state.as_str(),
            "planning" | "developing" | "reviewing" | "qa_running"
        ) {
        "Patron is actively working on this task."
    } else {
        "Patron is idle and waiting for the next explicit step."
    };
    let queued_note = queued_stage
        .map(|stage| {
            format!(
                "<p class=\"section-copy\"><strong>Queued:</strong> {} was accepted and started in the background.</p>",
                html_escape(&stage_label(stage))
            )
        })
        .unwrap_or_default();
    let active_count = active_runs
        .iter()
        .filter(|run| run.task_id == task.id)
        .count();

    format!(
        "<section class=\"panel task-mission-card\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Mission Control</p><h2>{}</h2></div>\
             <div class=\"task-mission-chips\">\
               <span class=\"toolbar-chip\">status: {}</span>\
               <span class=\"toolbar-chip\">step: {}</span>\
               <span class=\"toolbar-chip\">active runs: {}</span>\
             </div>\
           </div>\
           <p class=\"task-mission-copy\">{}</p>\
           <p class=\"section-copy\">{}</p>\
           {}\
           <div class=\"action-stack next-step-actions\">{}</div>\
         </section>",
        html_escape(title),
        html_escape(&state_label(&task.state)),
        html_escape(
            &task
                .current_stage
                .as_deref()
                .map(stage_label)
                .unwrap_or_else(|| "not running".to_string())
        ),
        active_count,
        html_escape(copy),
        html_escape(automation),
        queued_note,
        actions
    )
}

fn render_task_status_list(task: &TaskRecord, human_actions: &[HumanActionRecord]) -> String {
    let mut items = Vec::new();
    items.push(format!(
        "<li><strong>Status</strong><br><small>{}</small></li>",
        html_escape(delivery_status_summary(task))
    ));
    items.push(format!(
        "<li><strong>Current step</strong><br><small>{}</small></li>",
        html_escape(&state_label(&task.state))
    ));
    if let Some(reason) = render_blocked_reason_inline(task) {
        items.push(reason);
    }
    if human_actions.is_empty() {
        items.push(
            "<li><strong>Human handoff</strong><br><small>Patron does not need anything from you right now beyond the next step shown above.</small></li>"
                .to_string(),
        );
    } else {
        items.extend(human_actions.iter().map(|action| {
            format!(
                "<li><strong>{}</strong><br><small>{}</small></li>",
                html_escape(&human_action_label(&action.action_type)),
                html_escape(&action.instructions)
            )
        }));
    }
    items.join("")
}

fn render_named_output_block(title: &str, rendered: &str) -> Option<String> {
    if rendered.contains("No review report has been generated yet.")
        || rendered.contains("No PR summary has been prepared yet.")
    {
        None
    } else {
        Some(format!(
            "<div class=\"named-output-block\"><p class=\"meta-label\">{}</p>{}</div>",
            html_escape(title),
            rendered
        ))
    }
}

fn stage_label(stage: &str) -> String {
    match stage {
        "planning" => "planning".to_string(),
        "development" => "development".to_string(),
        "review" => "review".to_string(),
        "qa" => "qa".to_string(),
        "fix" => "fix loop".to_string(),
        "prepare_pr" => "pr handoff".to_string(),
        other => human_label(other),
    }
}

fn render_intake_session_card(session: &IntakeSessionRecord) -> String {
    format!(
        "<article class=\"task-card task-card-link status-{}\">\
           <div class=\"task-card-head\">\
             <div><p class=\"eyebrow\">{}</p><h3><a href=\"/intake/{}\">{}</a></h3></div>\
             <span class=\"status-badge status-{}\">{}</span>\
           </div>\
           <p>{}</p>\
         </article>",
        css_state(&session.status),
        html_escape(&session.id),
        session.id,
        html_escape(session.draft_title.as_deref().unwrap_or("Untitled intake")),
        css_state(&session.status),
        human_label(&session.status),
        html_escape(&session.initial_goal)
    )
}

fn render_chat_message(message: &IntakeMessageRecord) -> String {
    format!(
        "<article class=\"chat-bubble chat-{}\">\
           <div class=\"chat-meta\">\
             <strong>{}</strong>\
             <span>{}</span>\
           </div>\
           <div class=\"chat-body\">{}</div>\
         </article>",
        css_state(&message.author_kind),
        html_escape(&message.author_kind),
        html_escape(&message.created_at),
        render_markdownish(&message.body)
    )
}

fn render_intake_draft_panel(session: &IntakeSessionRecord) -> String {
    let Some(draft) = session.draft_markdown.as_deref() else {
        return "<section class=\"panel\"><div class=\"panel-header\"><div><h2>Draft</h2></div></div><p class=\"empty-inline\">Patron is still gathering enough detail to produce a structured draft.</p></section>".to_string();
    };
    let approve = if session.status == "draft_ready" {
        format!(
            "<form action=\"/intake/{}/approve\" method=\"post\" class=\"inline-form\">\
               <button class=\"button primary\" type=\"submit\">Approve and Create Task</button>\
             </form>",
            session.id
        )
    } else {
        session
            .task_id
            .as_deref()
            .map(|task_id| {
                format!(
                    "<a class=\"button primary\" href=\"/tasks/{}\">Open Created Task</a>",
                    task_id
                )
            })
            .unwrap_or_default()
    };
    format!(
        "<section class=\"panel\">\
           <div class=\"panel-header\">\
             <div><h2>Draft Task Package</h2></div>\
             {}\
           </div>\
           {}\
         </section>",
        approve,
        render_preformatted(draft)
    )
}

fn render_event_feed(events: &[ActivityEventRecord], title: &str, limit: usize) -> String {
    let items = if events.is_empty() {
        "<li>No activity recorded yet.</li>".to_string()
    } else {
        events
            .iter()
            .take(limit)
            .map(|event| {
                let target = event
                    .task_id
                    .as_deref()
                    .map(|task_id| format!(" <a href=\"/tasks/{task_id}\">open task</a>"))
                    .unwrap_or_default();
                format!(
                    "<li><strong>{}</strong><br><small>{} • {}{}{}</small></li>",
                    html_escape(&event.headline),
                    html_escape(&event.scope_kind),
                    html_escape(&event.created_at),
                    event
                        .detail
                        .as_deref()
                        .map(|detail| format!(" • {}", html_escape(detail)))
                        .unwrap_or_default(),
                    target
                )
            })
            .collect::<Vec<_>>()
            .join("")
    };
    format!(
        "<section class=\"panel\">\
           <div class=\"panel-header\"><div><p class=\"eyebrow\">Live Feed</p><h2>{}</h2></div></div>\
           <ul class=\"plain-list activity-feed\">{}</ul>\
         </section>",
        html_escape(title),
        items
    )
}

fn next_step_copy(task: &TaskRecord) -> (&'static str, &'static str) {
    match task.state.as_str() {
        "draft" | "ready_for_planning" => (
            "Run planning to turn this goal into a structured task package",
            "This is the normal first action after creating a task. Planning generates task.md, plan.md, and qa-steps.md so the rest of the pipeline has real inputs.",
        ),
        "planning" => (
            "Planning is in progress",
            "Wait for the planning stage to finish. When it completes, development becomes the next available action.",
        ),
        "ready_for_development" => (
            "Run development from the planning artifacts",
            "Development should consume the planning package rather than rely on loose context. When it completes, review becomes available.",
        ),
        "developing" => (
            "Development is in progress",
            "Wait for development to finish. The next step will be review.",
        ),
        "ready_for_review" => (
            "Run review to decide whether this task is ready for QA",
            "Review checks the current task package and routes the task either forward to QA or back into a fix loop.",
        ),
        "reviewing" => (
            "Review is in progress",
            "Wait for the review stage to finish. It will either unlock QA or send the task back for fixes.",
        ),
        "ready_for_qa" => (
            "Run QA to verify behavior and capture evidence",
            "QA executes the planned scenarios and records screenshots, traces, and logs before the task moves toward PR handoff.",
        ),
        "qa_running" => (
            "QA is in progress",
            "Wait for QA to finish. This stage decides whether the task is ready for PR prep or needs a fix loop.",
        ),
        "fix_required" => (
            "Run the fix loop and return to development",
            "A prior stage found issues. The fix loop records that context and sends the task back into development.",
        ),
        "ready_for_pr" => (
            "Prepare the PR handoff",
            "This packages the current task outputs into a PR-ready summary for human review.",
        ),
        "awaiting_human" => (
            "Human review is required",
            "Automation has reached an approval boundary. Review the handoff and decide whether to merge, change, or continue manually.",
        ),
        "blocked" => (
            "Resolve the blocker before continuing",
            "This task is paused because Patron could not safely continue on its own.",
        ),
        _ => (
            "Inspect the task details to decide the next action",
            "This task is not in a common automated handoff state, so inspect its artifacts and history before continuing.",
        ),
    }
}

fn app_shell(active: &str, title: &str, body: &str, page_script: &str) -> String {
    let shell_class = if active == "dashboard" {
        "app-shell delivery-app-shell"
    } else {
        "app-shell"
    };
    let workspace_class = if active == "dashboard" {
        "workspace delivery-workspace"
    } else {
        "workspace"
    };
    let page_class = if active == "dashboard" {
        "page delivery-page"
    } else {
        "page"
    };
    let topbar_actions = if active == "dashboard" {
        String::new()
    } else {
        "<div class=\"topbar-actions\">\
           <a class=\"button ghost\" href=\"/sample-app\">Sample App</a>\
           <a class=\"button ghost\" href=\"/board\">Board</a>\
           <a class=\"button ghost\" href=\"/runs\">Runs</a>\
         </div>"
            .to_string()
    };
    format!(
        "<!doctype html>\
         <html lang=\"en\">\
         <head>\
           <meta charset=\"utf-8\">\
           <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\
           <title>{}</title>\
           <style>{}</style>\
         </head>\
         <body>\
           <div class=\"{}\">\
             <aside class=\"sidebar\">\
               <a class=\"brand\" href=\"/\">Patron</a>\
               <p class=\"brand-copy\">Local-first delivery autopilot for one repository, one board, one understandable workflow.</p>\
               <nav class=\"nav\">\
                 {}\
               </nav>\
             </aside>\
             <div class=\"{}\">\
               <header class=\"topbar\">\
                 <div>\
                   <p class=\"eyebrow\">Patron</p>\
                   <h1>{}</h1>\
                 </div>\
                 {}\
               </header>\
               <main class=\"{}\" data-live-key=\"page-main\">{}\
               </main>\
             </div>\
           </div>\
           <script>{}</script>\
           <script>{}</script>\
         </body>\
         </html>",
        html_escape(title),
        base_styles(),
        shell_class,
        nav_links(active),
        workspace_class,
        html_escape(title),
        topbar_actions,
        page_class,
        body,
        scroll_preserving_refresh_script(),
        page_script
    )
}

fn base_styles() -> &'static str {
    r#"
    :root {
      --bg: #f4ecdf;
      --paper: #fff8ef;
      --panel: #fffdf8;
      --ink: #1f1a14;
      --muted: #6e6255;
      --line: #d8cbb9;
      --line-strong: #a99478;
      --accent: #b14d2d;
      --accent-soft: #f4d9cd;
      --gold: #d8b24d;
      --green: #4e7f57;
      --green-soft: #dbead9;
      --red: #9a3f2b;
      --red-soft: #f8d8d1;
      --shadow: 0 16px 42px rgba(88, 61, 24, 0.08);
    }
    * { box-sizing: border-box; }
    body {
      margin: 0;
      font-family: "Avenir Next", "Segoe UI", sans-serif;
      background:
        radial-gradient(circle at top left, rgba(216,178,77,0.18), transparent 28%),
        linear-gradient(180deg, #f9f2e8 0%, var(--bg) 55%);
      color: var(--ink);
    }
    a { color: inherit; }
    .app-shell {
      min-height: 100vh;
      display: grid;
      grid-template-columns: 280px minmax(0, 1fr);
    }
    .delivery-app-shell {
      grid-template-columns: 1fr;
    }
    .delivery-app-shell .sidebar {
      display: none;
    }
    .sidebar {
      border-right: 1px solid var(--line);
      background: linear-gradient(180deg, rgba(255,250,242,0.96), rgba(250,240,225,0.92));
      padding: 28px 22px;
      position: sticky;
      top: 0;
      height: 100vh;
    }
    .brand {
      display: inline-block;
      font-size: 1.7rem;
      font-weight: 800;
      text-decoration: none;
      letter-spacing: -0.04em;
      margin-bottom: 8px;
    }
    .brand-copy {
      color: var(--muted);
      line-height: 1.5;
      margin: 0 0 24px 0;
    }
    .nav {
      display: grid;
      gap: 8px;
    }
    .nav-link {
      display: flex;
      align-items: center;
      justify-content: space-between;
      text-decoration: none;
      background: transparent;
      border: 1px solid transparent;
      border-radius: 14px;
      padding: 12px 14px;
      color: var(--muted);
      font-weight: 600;
    }
    .nav-link:hover,
    .nav-link.active {
      background: var(--panel);
      border-color: var(--line);
      color: var(--ink);
      box-shadow: var(--shadow);
    }
    .workspace {
      min-width: 0;
      padding: 20px 24px 40px;
    }
    .delivery-workspace {
      padding: 14px 18px 28px;
    }
    .topbar {
      display: flex;
      align-items: end;
      justify-content: space-between;
      gap: 24px;
      margin-bottom: 24px;
    }
    .topbar h1,
    .page-header h1,
    .hero h1 {
      margin: 0;
      font-size: clamp(1.8rem, 2.5vw, 3rem);
      line-height: 1.02;
      letter-spacing: -0.04em;
    }
    .eyebrow {
      margin: 0 0 8px 0;
      font-size: 0.78rem;
      text-transform: uppercase;
      letter-spacing: 0.18em;
      color: var(--accent);
      font-weight: 700;
    }
    .page { display: grid; gap: 20px; }
    .page-header,
    .hero,
    .panel,
    .run-card {
      background: rgba(255, 251, 245, 0.92);
      border: 1px solid var(--line);
      border-radius: 22px;
      box-shadow: var(--shadow);
    }
    .page-header {
      padding: 24px;
      display: flex;
      align-items: end;
      justify-content: space-between;
      gap: 24px;
    }
    .hero {
      padding: 28px;
      display: grid;
      grid-template-columns: minmax(0, 1.6fr) minmax(280px, 0.9fr);
      gap: 22px;
      overflow: hidden;
      position: relative;
    }
    .hero::after {
      content: "";
      position: absolute;
      inset: auto -60px -100px auto;
      width: 280px;
      height: 280px;
      border-radius: 999px;
      background: radial-gradient(circle, rgba(177,77,45,0.24), transparent 65%);
      pointer-events: none;
    }
    .hero-panel {
      display: grid;
      grid-template-columns: repeat(2, minmax(0, 1fr));
      gap: 12px;
    }
    .metric {
      background: linear-gradient(180deg, rgba(255,255,255,0.82), rgba(248,238,223,0.96));
      border: 1px solid var(--line);
      border-radius: 18px;
      padding: 16px;
      min-height: 120px;
      display: flex;
      flex-direction: column;
      justify-content: end;
    }
    .metric.alert { border-color: rgba(154,63,43,0.32); background: linear-gradient(180deg, rgba(255,248,244,0.92), rgba(248,216,209,0.92)); }
    .metric-value {
      font-size: 2rem;
      font-weight: 800;
      letter-spacing: -0.05em;
    }
    .metric-label {
      color: var(--muted);
      margin-top: 8px;
    }
    .hero-actions,
    .topbar-actions,
    .form-footer,
    .board-toolbar {
      display: flex;
      flex-wrap: wrap;
      gap: 10px;
      align-items: center;
    }
    .button,
    button {
      appearance: none;
      border: 0;
      border-radius: 999px;
      padding: 12px 16px;
      font-weight: 700;
      text-decoration: none;
      cursor: pointer;
      background: var(--ink);
      color: white;
    }
    .button.primary { background: var(--accent); }
    .button.secondary { background: white; color: var(--ink); border: 1px solid var(--line-strong); }
    .button.ghost { background: transparent; color: var(--ink); border: 1px solid var(--line); }
    .panel {
      padding: 20px;
      display: grid;
      gap: 16px;
    }
    .panel-header {
      display: flex;
      align-items: start;
      justify-content: space-between;
      gap: 18px;
    }
    .panel-header h2,
    .panel-header h3 {
      margin: 0;
      font-size: 1.2rem;
      letter-spacing: -0.03em;
    }
    .section-copy,
    .lede,
    .muted,
    .empty-inline,
    .empty-state,
    .brand-copy {
      color: var(--muted);
    }
    .dashboard-grid,
    .detail-grid {
      display: grid;
      grid-template-columns: minmax(0, 1.5fr) minmax(320px, 0.9fr);
      gap: 20px;
    }
    .dashboard-main,
    .dashboard-side,
    .attention-grid,
    .task-grid,
    .run-grid {
      display: grid;
      gap: 20px;
    }
    .attention-grid { grid-template-columns: repeat(2, minmax(0, 1fr)); }
    .intake-form { display: grid; gap: 12px; }
    textarea {
      width: 100%;
      border: 1px solid var(--line);
      border-radius: 18px;
      background: white;
      padding: 16px;
      font: inherit;
      min-height: 180px;
      resize: vertical;
    }
    .form-footer { justify-content: space-between; color: var(--muted); }
    .board-page {
      overflow-x: auto;
      padding-bottom: 8px;
    }
    .lane-board {
      display: grid;
      grid-template-columns: repeat(8, minmax(260px, 1fr));
      gap: 16px;
      min-width: 1240px;
    }
    .lane {
      background: linear-gradient(180deg, rgba(255,251,245,0.96), rgba(250,240,227,0.96));
      border: 1px solid var(--line);
      border-radius: 20px;
      padding: 14px;
      display: grid;
      gap: 14px;
      min-height: 340px;
      box-shadow: var(--shadow);
    }
    .lane.alert { border-color: rgba(154,63,43,0.34); background: linear-gradient(180deg, rgba(255,246,244,0.98), rgba(253,232,227,0.98)); }
    .lane.waiting { border-color: rgba(216,178,77,0.5); background: linear-gradient(180deg, rgba(255,249,232,0.98), rgba(249,238,193,0.92)); }
    .lane-head {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 8px;
    }
    .lane-head h3 { margin: 0; font-size: 1rem; }
    .count-pill,
    .toolbar-chip,
    .status-badge,
    .stage-pill {
      display: inline-flex;
      align-items: center;
      gap: 6px;
      border-radius: 999px;
      padding: 5px 10px;
      font-size: 0.82rem;
      font-weight: 700;
      border: 1px solid transparent;
    }
    .toolbar-chip { background: var(--paper); border-color: var(--line); }
    .status-badge,
    .stage-pill { background: #f0e6d6; border-color: var(--line); }
    .status-ready-for-pr,
    .status-ready-for-qa,
    .status-ready-for-review,
    .status-ready-for-development { background: var(--green-soft); color: #27552d; border-color: rgba(78,127,87,0.28); }
    .status-fix-required,
    .status-blocked { background: var(--red-soft); color: var(--red); border-color: rgba(154,63,43,0.3); }
    .status-awaiting-human,
    .status-pr-prepared { background: #f6e8b8; color: #6e570f; border-color: rgba(184,144,26,0.3); }
    .status-qa-running,
    .status-reviewing,
    .status-developing,
    .status-planning { background: #e9ddfb; color: #5a3a8d; border-color: rgba(112,77,176,0.22); }
    .lane-cards {
      display: grid;
      gap: 12px;
      min-height: 120px;
      padding: 4px;
      border-radius: 18px;
      transition: background 140ms ease, border-color 140ms ease, box-shadow 140ms ease;
    }
    .lane-cards.drop-active {
      background: rgba(188, 95, 52, 0.08);
      box-shadow: inset 0 0 0 1px rgba(188, 95, 52, 0.18);
    }
    .task-card {
      background: white;
      border: 1px solid #eadfcd;
      border-radius: 18px;
      padding: 14px;
      display: grid;
      gap: 10px;
      box-shadow: 0 10px 20px rgba(97, 75, 37, 0.06);
    }
    .task-card.compact { gap: 8px; }
    .task-card.draggable { cursor: grab; }
    .task-card.dragging { opacity: 0.4; transform: rotate(1deg); }
    .task-card.drag-source { box-shadow: 0 18px 28px rgba(123, 69, 36, 0.18); }
    .task-card h3,
    .task-card h4 { margin: 0; font-size: 1rem; letter-spacing: -0.02em; }
    .card-meta { display: flex; flex-wrap: wrap; gap: 8px; }
    .card-title-row {
      display: flex;
      align-items: start;
      justify-content: space-between;
      gap: 12px;
    }
    .drag-handle {
      border: 1px dashed #d9c5a7;
      border-radius: 999px;
      color: var(--muted);
      display: inline-flex;
      align-items: center;
      gap: 6px;
      flex: 0 0 auto;
      font-size: 0.75rem;
      font-weight: 700;
      letter-spacing: 0.08em;
      padding: 5px 9px;
      text-transform: uppercase;
      user-select: none;
    }
    .task-card p { margin: 0; line-height: 1.45; }
    .task-card small,
    .plain-list small { color: var(--muted); }
    .task-card form,
    .action-stack { display: flex; flex-wrap: wrap; gap: 8px; }
    .task-card form button,
    .action-stack button { padding: 9px 12px; font-size: 0.9rem; }
    .list-panel,
    .attention-panel { gap: 14px; }
    .task-grid { grid-template-columns: repeat(auto-fit, minmax(280px, 1fr)); }
    .detail-header {
      grid-template-columns: minmax(0, 1.4fr) minmax(280px, 0.7fr);
      align-items: start;
    }
    .detail-actions { display: grid; gap: 16px; }
    .meta-stack { display: grid; gap: 6px; }
    .meta-label { color: var(--muted); font-size: 0.8rem; text-transform: uppercase; letter-spacing: 0.14em; }
    .task-meta { display: flex; flex-wrap: wrap; gap: 8px; align-items: center; }
    .task-mission-card {
      gap: 14px;
      background: linear-gradient(180deg, rgba(255,252,247,0.98), rgba(249,239,226,0.96));
    }
    .task-mission-copy {
      margin: 0;
      font-size: 1.08rem;
      line-height: 1.55;
      font-weight: 600;
    }
    .task-mission-chips {
      display: flex;
      flex-wrap: wrap;
      gap: 10px;
      align-items: center;
    }
    .tab-bar {
      display: flex;
      flex-wrap: wrap;
      gap: 10px;
      padding: 4px 0;
    }
    .tab-trigger {
      background: transparent;
      color: var(--muted);
      border: 1px solid var(--line);
    }
    .tab-trigger.active { background: var(--ink); color: white; border-color: var(--ink); }
    .tab-panel { display: none; }
    .tab-panel.active { display: block; }
    .plain-list,
    .artifact-list { list-style: none; margin: 0; padding: 0; display: grid; gap: 12px; }
    .plain-list li,
    .artifact-list li { padding-bottom: 12px; border-bottom: 1px solid #efe3d0; }
    .plain-list li:last-child,
    .artifact-list li:last-child { border-bottom: 0; padding-bottom: 0; }
    .run-grid { grid-template-columns: repeat(auto-fit, minmax(300px, 1fr)); }
    .run-card { padding: 18px; display: grid; gap: 12px; }
    .run-card-head {
      display: flex;
      align-items: start;
      justify-content: space-between;
      gap: 12px;
    }
    .run-card h3 { margin: 0; font-size: 1rem; }
    .error-copy { color: var(--red); font-weight: 600; }
    .evidence-image {
      width: 100%;
      border: 1px solid var(--line);
      border-radius: 18px;
      background: white;
    }
    code,
    pre {
      font-family: "SFMono-Regular", "Menlo", monospace;
    }
    pre {
      margin: 0;
      background: #fff;
      border: 1px solid #eadfcd;
      border-radius: 18px;
      padding: 16px;
      white-space: pre-wrap;
      overflow-x: auto;
      overflow-wrap: anywhere;
    }
    .runner-log {
      display: grid;
      gap: 14px;
    }
    .runner-meta-grid {
      display: grid;
      grid-template-columns: repeat(auto-fit, minmax(140px, 1fr));
      gap: 10px;
    }
    .runner-meta-item {
      border: 1px solid var(--line);
      border-radius: 16px;
      padding: 12px;
      background: rgba(255,255,255,0.7);
      display: grid;
      gap: 6px;
    }
    .runner-meta-item span {
      color: var(--muted);
      font-size: 0.78rem;
      text-transform: uppercase;
      letter-spacing: 0.12em;
    }
    .runner-meta-item strong {
      font-size: 0.95rem;
      overflow-wrap: anywhere;
    }
    .runner-log-section {
      display: grid;
      gap: 12px;
    }
    .runner-log-section h3 {
      margin: 0;
      font-size: 1rem;
      letter-spacing: -0.02em;
    }
    .runner-rich-copy {
      display: grid;
      gap: 10px;
      line-height: 1.55;
    }
    .runner-rich-copy p {
      margin: 0;
    }
    .runner-activity-list {
      list-style: none;
      margin: 0;
      padding: 0;
      display: grid;
      gap: 10px;
    }
    .runner-activity-list li {
      display: grid;
      gap: 6px;
      border: 1px solid var(--line);
      border-radius: 14px;
      padding: 12px;
      background: rgba(255,255,255,0.7);
    }
    .runner-activity-list code,
    .runner-activity-list span:last-child {
      overflow-wrap: anywhere;
    }
    .runner-verb {
      font-size: 0.78rem;
      text-transform: uppercase;
      letter-spacing: 0.12em;
      color: var(--muted);
      font-weight: 700;
    }
    .runner-verb.generated {
      color: var(--green);
    }
    .runner-verb.consumed {
      color: var(--accent);
    }
    .runner-verb.changed {
      color: #5a3a8d;
    }
    .runner-log-details {
      border: 1px solid var(--line);
      border-radius: 16px;
      background: rgba(255,255,255,0.62);
      overflow: hidden;
    }
    .runner-log-details summary {
      cursor: pointer;
      list-style: none;
      padding: 12px 14px;
      font-weight: 700;
    }
    .runner-log-details summary::-webkit-details-marker {
      display: none;
    }
    .runner-log-pre {
      border: 0;
      border-top: 1px solid #eadfcd;
      border-radius: 0;
      background: transparent;
      max-height: 420px;
      overflow: auto;
    }
    .empty-state {
      padding: 24px;
      border: 1px dashed var(--line-strong);
      border-radius: 18px;
      background: rgba(255,255,255,0.58);
    }
    .chat-thread { display: grid; gap: 14px; }
    .chat-bubble {
      display: grid;
      gap: 10px;
      padding: 16px 18px;
      border-radius: 18px;
      border: 1px solid var(--line);
      background: rgba(255, 255, 255, 0.75);
    }
    .chat-user {
      background: linear-gradient(180deg, #fff4e8, #fffdf8);
      border-color: #e2c8a7;
    }
    .chat-orchestrator,
    .chat-system {
      background: linear-gradient(180deg, #f5f1ff, #fffdf8);
      border-color: #d4caef;
    }
    .chat-meta {
      display: flex;
      align-items: center;
      justify-content: space-between;
      gap: 12px;
      color: var(--muted);
      font-size: 0.88rem;
    }
    .chat-body p { margin: 0; line-height: 1.55; }
    .chat-body { display: grid; gap: 10px; }
    .chat-composer { display: grid; gap: 12px; }
    .chat-composer textarea {
      width: 100%;
      min-height: 140px;
      border-radius: 18px;
      border: 1px solid var(--line);
      padding: 16px;
      font: inherit;
      background: rgba(255,255,255,0.8);
      resize: vertical;
    }
    .intake-launcher,
    .intake-console,
    .conversation-panel { display: grid; gap: 16px; }
    .mini-session {
      padding: 16px 18px;
      border: 1px solid var(--line);
      border-radius: 18px;
      background: rgba(255,255,255,0.64);
    }
    .mini-session h3 { margin: 0; font-size: 1rem; }
    .delivery-tabs {
      display: flex;
      flex-wrap: wrap;
      gap: 10px;
      margin-bottom: 0;
    }
    .delivery-tab {
      text-decoration: none;
      border-radius: 999px;
      padding: 10px 14px;
      border: 1px solid var(--line);
      background: rgba(255,255,255,0.65);
      color: var(--muted);
      font-weight: 700;
    }
    .delivery-tab.active {
      background: var(--ink);
      color: white;
      border-color: var(--ink);
    }
    .delivery-shell {
      display: grid;
      grid-template-columns: 320px minmax(0, 1fr) 360px;
      gap: 18px;
      align-items: start;
    }
    .delivery-panel {
      min-width: 0;
      display: grid;
      gap: 18px;
    }
    .delivery-chat,
    .delivery-detail {
      position: sticky;
      top: 14px;
    }
    .delivery-board {
      min-width: 0;
      overflow: hidden;
    }
    .delivery-board-scroll {
      overflow-x: auto;
      padding-bottom: 6px;
    }
    .delivery-board-grid {
      display: grid;
      grid-template-columns: repeat(5, minmax(220px, 220px));
      gap: 14px;
      align-items: start;
      width: max-content;
      min-width: 100%;
    }
    .delivery-lane {
      background: linear-gradient(180deg, rgba(255,251,245,0.96), rgba(250,240,227,0.96));
      border: 1px solid var(--line);
      border-radius: 22px;
      padding: 14px;
      display: grid;
      gap: 14px;
      min-height: 480px;
      box-shadow: var(--shadow);
    }
    .delivery-card-stack {
      display: grid;
      gap: 12px;
      align-content: start;
    }
    .delivery-task-card {
      text-decoration: none;
      background: white;
      border: 1px solid #eadfcd;
      border-radius: 18px;
      padding: 14px;
      display: grid;
      gap: 10px;
      box-shadow: 0 10px 20px rgba(97, 75, 37, 0.06);
    }
    .delivery-task-card.selected {
      border-color: var(--accent);
      box-shadow: 0 18px 28px rgba(177,77,45,0.16);
    }
    .delivery-task-card h3 {
      margin: 0;
      font-size: 0.98rem;
      line-height: 1.25;
      letter-spacing: -0.02em;
    }
    .delivery-task-card p {
      margin: 0;
      line-height: 1.4;
    }
    .task-card-id,
    .task-card-next {
      color: var(--muted);
      font-size: 0.88rem;
    }
    .operator-panel textarea {
      min-height: 220px;
    }
    .compact-panel { gap: 12px; }
    .chat-summary-grid {
      display: grid;
      grid-template-columns: repeat(3, minmax(0, 1fr));
      gap: 10px;
    }
    .summary-chip {
      border: 1px solid var(--line);
      border-radius: 16px;
      padding: 12px;
      background: linear-gradient(180deg, rgba(255,255,255,0.82), rgba(248,238,223,0.96));
      display: grid;
      gap: 4px;
    }
    .summary-chip strong {
      font-size: 1.3rem;
      letter-spacing: -0.03em;
    }
    .summary-chip span {
      color: var(--muted);
      font-size: 0.88rem;
    }
    .mini-session-list {
      display: grid;
      gap: 10px;
    }
    .mini-session-link {
      text-decoration: none;
      border: 1px solid var(--line);
      border-radius: 16px;
      padding: 12px 14px;
      background: rgba(255,255,255,0.72);
      display: grid;
      gap: 6px;
    }
    .mini-session-link span {
      color: var(--muted);
      font-size: 0.88rem;
    }
    .delivery-status-summary {
      font-size: 1rem;
      line-height: 1.5;
    }
    .selected-ticket-panel .action-stack {
      display: grid;
      gap: 10px;
    }
    .selected-ticket-panel .action-stack form,
    .selected-ticket-panel .action-stack a,
    .selected-ticket-panel .action-stack button {
      width: 100%;
    }
    .selected-ticket-panel .action-stack form {
      display: block;
    }
    .selected-ticket-panel .action-stack button {
      width: 100%;
      justify-content: center;
    }
    .selected-ticket-panel .panel-header {
      align-items: start;
    }
    .activity-feed li { line-height: 1.5; }
    .inline-form { margin: 0; }
    @media (max-width: 1400px) {
      .delivery-shell {
        grid-template-columns: 300px minmax(0, 1fr);
      }
      .delivery-detail {
        position: static;
        grid-column: 1 / -1;
      }
    }
    @media (max-width: 1080px) {
      .app-shell { grid-template-columns: 1fr; }
      .sidebar {
        position: static;
        height: auto;
        border-right: 0;
        border-bottom: 1px solid var(--line);
      }
      .dashboard-grid,
      .detail-grid,
      .delivery-shell,
      .hero,
      .page-header,
      .detail-header {
        grid-template-columns: 1fr;
      }
      .workspace { padding: 18px; }
      .delivery-board-grid {
        grid-template-columns: repeat(2, minmax(220px, 1fr));
        width: 100%;
        min-width: 0;
      }
      .lane-board { min-width: 0; grid-template-columns: repeat(auto-fit, minmax(260px, 1fr)); }
      .attention-grid { grid-template-columns: 1fr; }
    }
    @media (max-width: 720px) {
      .delivery-board-grid,
      .chat-summary-grid {
        grid-template-columns: 1fr;
      }
    }
    "#
}

fn nav_links(active: &str) -> String {
    let items = [
        ("setup", "/setup", "Setup"),
        ("dashboard", "/", "Dashboard"),
        ("intake", "/intake", "Intake"),
        ("board", "/board", "Board"),
        ("tasks", "/tasks", "Tasks"),
        ("runs", "/runs", "Runs"),
    ];

    items
        .iter()
        .map(|(id, href, label)| {
            format!(
                "<a class=\"nav-link{}\" href=\"{}\"><span>{}</span><span aria-hidden=\"true\">→</span></a>",
                if *id == active { " active" } else { "" },
                href,
                label
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn render_lane_board(tasks: &[TaskRecord], reorderable: bool) -> String {
    lane_states()
        .iter()
        .map(|(state, label, class_name)| {
            let cards = tasks
                .iter()
                .filter(|task| task.state == *state)
                .map(|task| render_board_task_card(task, reorderable))
                .collect::<Vec<_>>()
                .join("");
            format!(
                "<section class=\"lane {}\" data-lane=\"{}\">\
                   <div class=\"lane-head\">\
                     <div><p class=\"eyebrow\">{}</p><h3>{}</h3></div>\
                     <span class=\"count-pill\">{}</span>\
                   </div>\
                   <div class=\"lane-cards\" data-sort-lane=\"{}\">{}\
                   </div>\
                 </section>",
                class_name,
                state,
                state.to_uppercase().replace('_', " "),
                label,
                tasks.iter().filter(|task| task.state == *state).count(),
                state,
                if cards.is_empty() {
                    "<div class=\"empty-state\">No tasks here.</div>".to_string()
                } else {
                    cards
                }
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn lane_states() -> [(&'static str, &'static str, &'static str); 8] {
    [
        ("draft", "Draft Intake", ""),
        ("ready_for_development", "Ready For Development", ""),
        ("ready_for_review", "Ready For Review", ""),
        ("ready_for_qa", "Ready For QA", ""),
        ("fix_required", "Fix Required", "alert"),
        ("ready_for_pr", "Ready For PR", ""),
        ("awaiting_human", "Awaiting Human", "waiting"),
        ("blocked", "Blocked", "alert"),
    ]
}

fn render_board_task_card(task: &TaskRecord, draggable: bool) -> String {
    let action_html = task_action_buttons(task);
    let stage = task
        .current_stage
        .as_deref()
        .map(|stage| {
            format!(
                "<span class=\"stage-pill\">stage={}</span>",
                html_escape(stage)
            )
        })
        .unwrap_or_default();
    let blocked_reason = task
        .blocked_reason_text
        .as_deref()
        .map(|reason| format!("<p><small>{}</small></p>", html_escape(reason)))
        .unwrap_or_default();
    format!(
        "<article id=\"task-{}\" class=\"task-card compact{}\" {}>\
           <div class=\"card-meta\">\
             <span class=\"status-badge status-{}\">{}</span>{}\
           </div>\
           <div class=\"card-title-row\">\
             <div>\
               <h3><a href=\"/tasks/{}\">{}</a></h3>\
               <p><code>{}</code></p>\
             </div>\
             {}\
           </div>\
           <p>{}</p>\
           {}\
           {}\
         </article>",
        task.id,
        if draggable { " draggable" } else { "" },
        if draggable { "draggable=\"true\"" } else { "" },
        css_state(&task.state),
        human_label(&task.state),
        stage,
        task.id,
        html_escape(&task.title),
        task.id,
        if draggable {
            "<span class=\"drag-handle\" aria-hidden=\"true\">Reorder</span>"
        } else {
            ""
        },
        html_escape(&task.goal),
        blocked_reason,
        action_html
    )
}

fn render_task_grid(tasks: &[&TaskRecord], emphasize: bool) -> String {
    if tasks.is_empty() {
        return "<div class=\"empty-state\">No tasks to show in this section.</div>".to_string();
    }

    tasks
        .iter()
        .map(|task| {
            let action_html = task_action_buttons(task);
            format!(
                "<article class=\"task-card{}\">\
                   <div class=\"card-meta\">\
                     <span class=\"status-badge status-{}\">{}</span>\
                     {}\
                   </div>\
                   <div><h3><a href=\"/tasks/{}\">{}</a></h3><p><code>{}</code></p></div>\
                   <p>{}</p>\
                   {}\
                   {}\
                 </article>",
                if emphasize { "" } else { " compact" },
                css_state(&task.state),
                human_label(&task.state),
                task.current_stage
                    .as_deref()
                    .map(|stage| format!(
                        "<span class=\"stage-pill\">stage={}</span>",
                        html_escape(stage)
                    ))
                    .unwrap_or_default(),
                task.id,
                html_escape(&task.title),
                task.id,
                html_escape(&task.goal),
                task.blocked_reason_text
                    .as_deref()
                    .map(|reason| format!("<p><small>{}</small></p>", html_escape(reason)))
                    .unwrap_or_default(),
                action_html
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn render_active_runs_strip(runs: &[StageRunRecord], tasks: &[TaskRecord]) -> String {
    if runs.is_empty() {
        return String::new();
    }

    let titles = task_title_map(tasks);
    let items = runs
        .iter()
        .take(6)
        .map(|run| {
            let title = titles
                .get(&run.task_id)
                .cloned()
                .unwrap_or_else(|| run.task_id.clone());
            format!(
                "<li><strong>{}</strong> on <a href=\"/tasks/{}\">{}</a><br><small><code>{}</code> • attempt {}</small></li>",
                html_escape(&human_label(&run.stage)),
                run.task_id,
                html_escape(&title),
                html_escape(&run.id),
                run.attempt_number
            )
        })
        .collect::<Vec<_>>()
        .join("");

    format!(
        "<section class=\"panel active-work-panel\">\
           <div class=\"panel-header\">\
             <div><p class=\"eyebrow\">Active Work</p><h2>Patron Is Working</h2></div>\
             <span class=\"status-badge status-planning\">{} running</span>\
           </div>\
           <p class=\"section-copy\">You can keep using the UI while these stages run. The live panels on this screen will update in place.</p>\
           <ul class=\"plain-list\">{}</ul>\
         </section>",
        runs.len(),
        items
    )
}

fn page_refresh_script(should_refresh: bool) -> String {
    format!(
        r#"
      (() => {{
        if ({}) {{
          window.__patronStartLiveRefresh(["page-main"], 2200);
        }}
      }})();
    "#,
        if should_refresh { "true" } else { "false" }
    )
}

fn render_transitions(transitions: &[StateTransitionRecord]) -> String {
    if transitions.is_empty() {
        return "<li>No state transitions recorded yet.</li>".to_string();
    }

    transitions
        .iter()
        .map(|transition| {
            format!(
                "<li><code>{}</code>: {} → <strong>{}</strong> via {}{}<br><small>{}</small>{}</li>",
                html_escape(&transition.created_at),
                transition.from_state.as_deref().unwrap_or("none"),
                html_escape(&transition.to_state),
                html_escape(&transition.actor_kind),
                transition
                    .stage_run_id
                    .as_deref()
                    .map(|run_id| format!(" run=<code>{}</code>", html_escape(run_id)))
                    .unwrap_or_default(),
                html_escape(&transition.reason_text),
                transition
                    .reason_code
                    .as_deref()
                    .map(|reason| format!("<br><small>reason_code: <code>{}</code></small>", html_escape(reason)))
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn render_stage_runs(runs: &[StageRunRecord]) -> String {
    if runs.is_empty() {
        return "<li>No stage runs recorded yet.</li>".to_string();
    }

    runs.iter()
        .map(|run| {
            format!(
                "<li><strong>{}</strong> attempt {} [{}] <span class=\"status-badge status-{}\">{}</span><br><small>started {}{}</small>{}</li>",
                html_escape(&run.id),
                run.attempt_number,
                html_escape(&run.stage),
                css_state(&run.status),
                html_escape(&run.status),
                html_escape(&run.started_at),
                run.finished_at
                    .as_deref()
                    .map(|finished| format!(" • finished {}", html_escape(finished)))
                    .unwrap_or_default(),
                run.error_summary
                    .as_deref()
                    .map(|summary| format!("<br><small>{}</small>", html_escape(summary)))
                    .unwrap_or_default()
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn render_artifact_links(task_id: &str, artifacts: &[WorkingArtifactRecord]) -> String {
    if artifacts.is_empty() {
        return "<li>No artifacts recorded yet.</li>".to_string();
    }

    artifacts
        .iter()
        .map(|artifact| {
            let label = if artifact.media_type == "inode/directory" {
                html_escape(&artifact.role)
            } else {
                format!(
                    "<a href=\"/tasks/{}/artifacts/{}\">{}</a>",
                    task_id,
                    html_escape(&artifact.role),
                    html_escape(&artifact.role)
                )
            };
            format!(
                "<li>{} <code>{}</code>{}<br><small>{}</small></li>",
                label,
                html_escape(&artifact.media_type),
                if artifact.required_for_stage {
                    " <strong>(required)</strong>"
                } else {
                    ""
                },
                html_escape(&artifact.relative_path)
            )
        })
        .collect::<Vec<_>>()
        .join("")
}

fn board_drag_script() -> String {
    r#"
      (() => {
        const init = () => {
          const storageKey = "patron-board-order-v1";
          const lanes = [...document.querySelectorAll("[data-sort-lane]")];
          const boardState = JSON.parse(localStorage.getItem(storageKey) || "{}");
          let dragged = null;
          let sourceLane = null;
          let activeLane = null;

          const persist = () => {
            const snapshot = {};
            lanes.forEach((lane) => {
              snapshot[lane.dataset.sortLane] = [...lane.querySelectorAll(".task-card")]
                .map((card) => card.id);
            });
            localStorage.setItem(storageKey, JSON.stringify(snapshot));
          };

          const applySavedOrder = () => {
            lanes.forEach((lane) => {
              const saved = boardState[lane.dataset.sortLane];
              if (!Array.isArray(saved)) return;
              saved.forEach((cardId) => {
                const card = lane.querySelector(`#${CSS.escape(cardId)}`);
                if (card) lane.appendChild(card);
              });
            });
          };

          const setActiveLane = (lane) => {
            if (activeLane && activeLane !== lane) {
              activeLane.classList.remove("drop-active");
            }
            activeLane = lane;
            if (activeLane) {
              activeLane.classList.add("drop-active");
            }
          };

          const clearActiveLane = () => {
            if (activeLane) {
              activeLane.classList.remove("drop-active");
            }
            activeLane = null;
          };

          const closestCard = (lane, y) => {
            const cards = [...lane.querySelectorAll(".task-card:not(.dragging)")];
            return cards.reduce((closest, card) => {
              const box = card.getBoundingClientRect();
              const offset = y - box.top - box.height / 2;
              if (offset < 0 && offset > closest.offset) {
                return { offset, element: card };
              }
              return closest;
            }, { offset: Number.NEGATIVE_INFINITY, element: null }).element;
          };

          applySavedOrder();

          lanes.forEach((lane) => {
            if (lane.dataset.dragBound === "true") return;
            lane.dataset.dragBound = "true";

            lane.querySelectorAll(".task-card.draggable").forEach((card) => {
              card.addEventListener("dragstart", (event) => {
                dragged = card;
                sourceLane = lane.dataset.sortLane;
                if (event.dataTransfer) {
                  event.dataTransfer.effectAllowed = "move";
                  event.dataTransfer.setData("text/plain", card.id);
                }
                card.classList.add("dragging");
                card.classList.add("drag-source");
              });
              card.addEventListener("dragend", () => {
                if (dragged) {
                  dragged.classList.remove("dragging");
                  dragged.classList.remove("drag-source");
                  persist();
                }
                clearActiveLane();
                dragged = null;
                sourceLane = null;
              });
            });

            lane.addEventListener("dragenter", (event) => {
              if (!dragged || sourceLane !== lane.dataset.sortLane) return;
              event.preventDefault();
              setActiveLane(lane);
            });

            lane.addEventListener("dragover", (event) => {
              if (!dragged || sourceLane !== lane.dataset.sortLane) return;
              event.preventDefault();
              setActiveLane(lane);
              const afterElement = closestCard(lane, event.clientY);
              if (!afterElement) {
                lane.appendChild(dragged);
              } else {
                lane.insertBefore(dragged, afterElement);
              }
            });

            lane.addEventListener("dragleave", (event) => {
              if (!activeLane || event.currentTarget !== activeLane) return;
              const next = event.relatedTarget;
              if (next && lane.contains(next)) return;
              clearActiveLane();
            });

            lane.addEventListener("drop", (event) => {
              if (!dragged || sourceLane !== lane.dataset.sortLane) return;
              event.preventDefault();
              const afterElement = closestCard(lane, event.clientY);
              if (!afterElement) {
                lane.appendChild(dragged);
              } else {
                lane.insertBefore(dragged, afterElement);
              }
              persist();
              clearActiveLane();
            });
          });
        };

        init();
        window.addEventListener("patron:live-refresh", init);
      })();
    "#
    .to_string()
}

fn task_tabs_script(task: &TaskRecord, queued_stage: Option<&str>) -> String {
    let should_refresh = queued_stage.is_some()
        || matches!(
            task.state.as_str(),
            "planning" | "developing" | "reviewing" | "qa_running"
        );
    format!(
        r#"
      (() => {{
        const storageKey = `patron-task-tab:${{window.location.pathname}}`;
        const init = () => {{
          const triggers = [...document.querySelectorAll("[data-tab-target]")];
          const panels = [...document.querySelectorAll("[data-tab-panel]")];
          const activate = (target) => {{
            window.sessionStorage.setItem(storageKey, target);
            triggers.forEach((trigger) => {{
              trigger.classList.toggle("active", trigger.dataset.tabTarget === target);
            }});
            panels.forEach((panel) => {{
              panel.classList.toggle("active", panel.dataset.tabPanel === target);
            }});
          }};
          const saved = window.sessionStorage.getItem(storageKey) || "overview";
          triggers.forEach((trigger) => {{
            if (trigger.dataset.tabBound === "true") return;
            trigger.dataset.tabBound = "true";
            trigger.addEventListener("click", () => activate(trigger.dataset.tabTarget));
          }});
          activate(saved);
        }};
        init();
        window.addEventListener("patron:live-refresh", init);
        if ({}) {{
          window.__patronStartLiveRefresh(["page-main"], 2200);
        }}
      }})();
    "#,
        if should_refresh { "true" } else { "false" }
    )
}

fn scroll_preserving_refresh_script() -> &'static str {
    r#"
      (() => {
        let liveRefreshTimer = null;

        window.__patronStartLiveRefresh = (keys, delayMs = 2200) => {
          if (liveRefreshTimer) {
            window.clearTimeout(liveRefreshTimer);
          }
          const refresh = async () => {
            try {
              const response = await window.fetch(window.location.href, {
                headers: { "X-Patron-Live": "true" }
              });
              const html = await response.text();
              const nextDocument = new window.DOMParser().parseFromString(html, "text/html");
              keys.forEach((key) => {
                const currentNode = document.querySelector(`[data-live-key="${key}"]`);
                const nextNode = nextDocument.querySelector(`[data-live-key="${key}"]`);
                if (currentNode && nextNode) {
                  currentNode.replaceWith(nextNode);
                }
              });
              window.dispatchEvent(new window.CustomEvent("patron:live-refresh"));
            } catch (_error) {
            } finally {
              liveRefreshTimer = window.setTimeout(refresh, delayMs);
            }
          };
          liveRefreshTimer = window.setTimeout(refresh, delayMs);
        };
      })();
    "#
}

fn task_action_buttons(task: &TaskRecord) -> String {
    match task.state.as_str() {
        "draft" | "ready_for_planning" => format!(
            "<form action=\"/tasks/{}/plan\" method=\"post\" data-busy-label=\"Running Planning...\" data-busy-copy=\"Patron is generating task.md, plan.md, and qa-steps.md for this task.\"><button type=\"submit\">Run Planning Now</button></form>",
            task.id
        ),
        "ready_for_development" => format!(
            "<form action=\"/tasks/{}/develop\" method=\"post\" data-busy-label=\"Starting Development...\" data-busy-copy=\"Patron is entering the development stage for this task.\"><button type=\"submit\">Start Development</button></form>",
            task.id
        ),
        "ready_for_review" => format!(
            "<form action=\"/tasks/{}/review\" method=\"post\" data-busy-label=\"Running Review...\" data-busy-copy=\"Patron is reviewing the current task package and deciding the next route.\"><button type=\"submit\">Run Review</button></form>",
            task.id
        ),
        "ready_for_qa" => format!(
            "<form action=\"/tasks/{}/qa\" method=\"post\" data-busy-label=\"Running QA...\" data-busy-copy=\"Patron is executing QA scenarios and capturing evidence for this task.\"><button type=\"submit\">Run QA Checks</button></form>",
            task.id
        ),
        "ready_for_pr" => format!(
            "<form action=\"/tasks/{}/prepare-pr\" method=\"post\" data-busy-label=\"Preparing PR Handoff...\" data-busy-copy=\"Patron is generating the PR summary and human handoff package.\"><button type=\"submit\">Prepare PR Handoff</button></form>",
            task.id
        ),
        "fix_required" => format!(
            "<form action=\"/tasks/{}/fix\" method=\"post\" data-busy-label=\"Starting Fix Loop...\" data-busy-copy=\"Patron is recording the failure context and routing this task back into development.\"><button type=\"submit\">Start Fix Loop</button></form>",
            task.id
        ),
        _ => String::new(),
    }
}

fn human_label(state: &str) -> String {
    state
        .split('_')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => format!("{}{}", first.to_uppercase(), chars.as_str()),
                None => String::new(),
            }
        })
        .collect::<Vec<_>>()
        .join(" ")
}

fn css_state(state: &str) -> String {
    state.replace('_', "-")
}

fn html_escape(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

fn count_state(tasks: &[TaskRecord], state: &str) -> usize {
    tasks.iter().filter(|task| task.state == state).count()
}

fn filter_tasks<'a>(tasks: &'a [TaskRecord], states: &[&str]) -> Vec<&'a TaskRecord> {
    tasks
        .iter()
        .filter(|task| states.iter().any(|state| *state == task.state))
        .collect()
}

fn task_title_map(tasks: &[TaskRecord]) -> HashMap<String, String> {
    tasks
        .iter()
        .map(|task| (task.id.clone(), task.title.clone()))
        .collect()
}

fn render_preformatted(value: &str) -> String {
    format!("<pre>{}</pre>", html_escape(value))
}

fn render_runner_log(value: &str) -> String {
    if !value.contains("run_id:") {
        return render_runner_log_tail(value);
    }

    let mut lines = value.lines().peekable();
    let mut metadata = Vec::new();

    while let Some(line) = lines.peek().copied() {
        if line.trim().is_empty() {
            lines.next();
            break;
        }
        if let Some((key, raw_value)) = line.split_once(':') {
            metadata.push((key.trim().to_string(), raw_value.trim().to_string()));
        }
        lines.next();
    }

    let remainder = lines.collect::<Vec<_>>().join("\n");
    let (stdout, stderr, trailing) = parse_runner_sections(&remainder);
    let metadata_html = if metadata.is_empty() {
        String::new()
    } else {
        format!(
            "<div class=\"runner-meta-grid\">{}</div>",
            metadata
                .iter()
                .map(|(key, value)| format!(
                    "<div class=\"runner-meta-item\"><span>{}</span><strong>{}</strong></div>",
                    html_escape(key),
                    html_escape(value)
                ))
                .collect::<Vec<_>>()
                .join("")
        )
    };

    let trailing_html = render_runner_activity(&trailing);
    let stdout_html = if stdout.trim().is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"runner-log-section\">\
               <h3>Codex Summary</h3>\
               <div class=\"runner-rich-copy\">{}</div>\
             </section>",
            render_markdownish(&stdout)
        )
    };
    let stderr_html = if stderr.trim().is_empty() {
        String::new()
    } else {
        format!(
            "<details class=\"runner-log-details\">\
               <summary>Raw Codex session output</summary>\
               <pre class=\"runner-log-pre\">{}</pre>\
             </details>",
            html_escape(stderr.trim())
        )
    };

    format!(
        "<div class=\"runner-log\">{}{}{}{}\
         <details class=\"runner-log-details\">\
           <summary>Raw runner log</summary>\
           <pre class=\"runner-log-pre\">{}</pre>\
         </details>\
         </div>",
        metadata_html,
        stdout_html,
        trailing_html,
        stderr_html,
        html_escape(value)
    )
}

fn render_runner_log_tail(value: &str) -> String {
    let lines = value.lines().map(str::to_string).collect::<Vec<_>>();
    let activity_start = lines
        .iter()
        .position(|line| is_runner_activity_line(line))
        .unwrap_or(lines.len());
    let snippet = lines[..activity_start].join("\n").trim().to_string();
    let activity_lines = lines[activity_start..].to_vec();
    let snippet_html = if snippet.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"runner-log-section\">\
               <h3>Recent output snippet</h3>\
               <pre class=\"runner-log-pre\">{}</pre>\
             </section>",
            html_escape(&snippet)
        )
    };

    format!(
        "<div class=\"runner-log\">{}{}\
         <details class=\"runner-log-details\">\
           <summary>Raw runner tail</summary>\
           <pre class=\"runner-log-pre\">{}</pre>\
         </details>\
         </div>",
        snippet_html,
        render_runner_activity(&activity_lines),
        html_escape(value)
    )
}

fn parse_runner_sections(value: &str) -> (String, String, Vec<String>) {
    let Some((before_stdout, after_stdout_marker)) = value.split_once("--- codex stdout ---")
    else {
        return (
            String::new(),
            String::new(),
            collect_runner_activity_lines(value),
        );
    };

    let mut leading_metadata = before_stdout
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(ToString::to_string)
        .collect::<Vec<_>>();

    let (stdout_block, after_stderr_marker) =
        if let Some((stdout, stderr)) = after_stdout_marker.split_once("--- codex stderr ---") {
            (stdout.trim().to_string(), stderr)
        } else {
            (after_stdout_marker.trim().to_string(), "")
        };

    let mut stderr_lines = Vec::new();
    let mut trailing = Vec::new();
    let mut capture_trailing = false;

    for line in after_stderr_marker.lines() {
        if !capture_trailing && is_runner_activity_line(line) {
            capture_trailing = true;
        }
        if capture_trailing {
            trailing.push(line.to_string());
        } else {
            stderr_lines.push(line.to_string());
        }
    }

    if trailing.is_empty() {
        trailing = collect_runner_activity_lines(value);
    }

    leading_metadata.extend(trailing.iter().cloned());
    let stderr = stderr_lines.join("\n").trim().to_string();
    let stdout = stdout_block;

    let filtered_trailing = leading_metadata
        .into_iter()
        .filter(|line| is_runner_activity_line(line))
        .collect::<Vec<_>>();

    (stdout, stderr, filtered_trailing)
}

fn collect_runner_activity_lines(value: &str) -> Vec<String> {
    value
        .lines()
        .filter(|line| is_runner_activity_line(line))
        .map(|line| line.to_string())
        .collect()
}

fn is_runner_activity_line(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed == "tokens used"
        || trimmed.starts_with("consumed ")
        || trimmed.starts_with("generated ")
        || trimmed.starts_with("changed files ")
        || trimmed.starts_with("repo artifacts ")
        || trimmed
            .chars()
            .all(|char| char.is_ascii_digit() || char == ',')
}

fn render_runner_activity(lines: &[String]) -> String {
    if lines.is_empty() {
        return String::new();
    }

    let mut items = Vec::new();
    let mut tokens_used = None;
    let mut index = 0;

    while index < lines.len() {
        let line = lines[index].trim();
        if line == "tokens used"
            && let Some(value) = lines.get(index + 1)
        {
            tokens_used = Some(value.trim().to_string());
            index += 2;
            continue;
        }

        let item = if let Some(path) = line.strip_prefix("consumed ") {
            format!(
                "<li><span class=\"runner-verb consumed\">Consumed</span><code>{}</code></li>",
                html_escape(path)
            )
        } else if let Some(path) = line.strip_prefix("generated ") {
            format!(
                "<li><span class=\"runner-verb generated\">Generated</span><code>{}</code></li>",
                html_escape(path)
            )
        } else if let Some(files) = line.strip_prefix("changed files ") {
            format!(
                "<li><span class=\"runner-verb changed\">Changed files</span><span>{}</span></li>",
                html_escape(files)
            )
        } else if let Some(paths) = line.strip_prefix("repo artifacts ") {
            format!(
                "<li><span class=\"runner-verb generated\">Repo artifacts</span><span>{}</span></li>",
                html_escape(paths)
            )
        } else {
            index += 1;
            continue;
        };

        items.push(item);
        index += 1;
    }

    format!(
        "<section class=\"runner-log-section\">\
           <div class=\"panel-header\">\
             <div><h3>Runner activity</h3></div>\
             {}\
           </div>\
           <ul class=\"runner-activity-list\">{}</ul>\
         </section>",
        tokens_used
            .as_deref()
            .map(|value| format!(
                "<span class=\"toolbar-chip\">tokens used: {}</span>",
                html_escape(value)
            ))
            .unwrap_or_default(),
        items.join("")
    )
}

fn render_markdownish(value: &str) -> String {
    value
        .split("\n\n")
        .map(|block| format!("<p>{}</p>", html_escape(block).replace('\n', "<br>")))
        .collect::<Vec<_>>()
        .join("")
}

fn render_blocked_reason(task: &TaskRecord) -> String {
    match (
        task.blocked_reason_code.as_deref(),
        task.blocked_reason_text.as_deref(),
    ) {
        (Some(code), Some(text)) => format!(
            "<p><strong>Blocked reason</strong>: <code>{}</code> {}</p>",
            html_escape(code),
            html_escape(text)
        ),
        _ => String::new(),
    }
}

fn render_blocked_reason_inline(task: &TaskRecord) -> Option<String> {
    match (
        task.blocked_reason_code.as_deref(),
        task.blocked_reason_text.as_deref(),
    ) {
        (Some(code), Some(text)) => Some(format!(
            "<li><strong>Blocked reason</strong><br><small><code>{}</code> {}</small></li>",
            html_escape(code),
            html_escape(text)
        )),
        _ => None,
    }
}
