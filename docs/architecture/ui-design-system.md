# Patron UI Design System

## Purpose

This document defines the UI direction for Patron v1.

Patron should feel like a calm, trustworthy local delivery harness.

The design reference is the Codex Desktop app:

- clean
- low-noise
- panel-based
- readable
- restrained with color
- operational without feeling like a busy dashboard

Patron should borrow that visual language while remaining clearly focused on software delivery workflow visibility.

## Product Role

Patron is not a generic chat client.

Patron is a local software delivery harness for one repository.

The UI must help the user answer four questions quickly:

1. What is Patron doing now?
2. What needs my attention?
3. What is the next action for this task?
4. Can I trust what just happened?

If a screen does not help answer one of those questions, it should be simplified or removed.

## Core UX Principles

### Calm By Default

Most of the interface should feel quiet.

- large whitespace
- soft surfaces
- low-contrast framing
- minimal visual noise

Patron should not look like a monitoring dashboard unless something truly needs attention.

### One Primary Action

Every selected task must expose one obvious next action.

- one primary button
- one sentence explaining why that action is next
- everything else secondary

### Details On Demand

Raw logs, artifacts, traces, diffs, and internal state should be available, but never be the first thing the user sees.

- collapsed by default
- expandable when needed
- surfaced automatically only for failures or blocked states

### Conversation And Execution Together

The orchestrator and the delivery workflow should live in the same environment.

The user should not feel like they are switching between:

- a chat app
- a board app
- a debug console

Instead, Patron should feel like one coherent operator console.

### Human Attention Must Pop

Only a few conditions deserve strong visual emphasis:

- blocked
- failed
- awaiting human action
- incomplete recovery

Normal in-progress work should not be loud.

### State Labels Should Be Human

The internal state machine may stay detailed.

The visible UI should prefer plain language.

For example:

- `ready_for_development` -> `Ready to build`
- `ready_for_review` -> `Ready for review`
- `awaiting_human` -> `Needs your review`
- `fix_required` -> `Needs a fix`

The user should not have to decode backend vocabulary.

## Visual Language

### Mood

The UI should feel:

- warm
- neutral
- focused
- trustworthy
- quiet

It should avoid:

- saturated dashboards
- purple-heavy AI styling
- dark mode bias
- alert-heavy enterprise admin feel

### Color System

Use a restrained neutral palette with one warm accent.

Suggested roles:

- `background`: warm off-white
- `surface`: slightly brighter panel white
- `surface-muted`: subtly tinted panel background
- `text-primary`: near-black warm neutral
- `text-muted`: soft brown-gray
- `border`: light warm line
- `accent`: warm rust/orange
- `success`: muted moss green
- `warning`: muted gold
- `danger`: muted brick red

Rules:

- accent is for action and emphasis
- red is only for real problems
- green is not for every success badge
- status color should support meaning, not replace it

### Typography

The type system should do most of the hierarchy work.

- large, strong page titles
- compact uppercase eyebrow labels
- readable body text
- generous line-height
- monospace only for logs, ids, paths, and diffs

Use typography to make the interface understandable without adding more boxes.

### Surfaces

Panels should be soft and rounded, with light borders and subtle shadows.

Rules:

- avoid heavy strokes
- avoid deep shadow stacks
- use shadows to separate layers, not decorate them
- use rounded corners consistently

## App Shell

### Primary Layout

Patron should use a three-panel shell for the main delivery experience.

1. Left panel: orchestrator
2. Center panel: delivery board or active workflow surface
3. Right panel: selected task context

This should be the default home experience.

### Top Tabs

Top-level tabs should be few and stable.

Recommended v1 tabs:

- `Delivery`
- `Runs`
- `Tasks`
- `Setup`

Avoid adding more top-level destinations unless they are clearly necessary.

### Left Panel: Orchestrator

Purpose:

- define work
- refine work
- continue intake sessions
- expose repo context quietly

Contents:

- orchestrator task-definition console
- recent draft sessions
- small queue summary
- repository context

This panel should feel like a calm PM console, not a giant chatbot.

### Center Panel: Delivery

Purpose:

- show workflow state
- show active task movement
- allow task selection

Contents:

- workflow summary strip
- simplified kanban board
- minimal lane counts

The center panel is the operational heart of the app.

### Right Panel: Selected Task

Purpose:

- explain what the selected task means
- show the next action
- summarize latest result
- expose evidence when needed

Contents:

- task title
- human-readable status
- one-line explanation
- primary next-action button
- latest activity
- evidence summary
- live runner output

The right panel should answer “what do I do with this task?”

## Simplified Board Model

The board should not expose every internal state directly.

Recommended visible buckets:

- `Todo`
- `In Progress`
- `In QA`
- `Blocked`
- `Ready for You`

Suggested mapping:

- `draft`
- `ready_for_planning`
- `ready_for_development`
  -> `Todo`

- `planning`
- `developing`
- `reviewing`
- `ready_for_review`
  -> `In Progress`

- `ready_for_qa`
- `qa_running`
- `ready_for_pr`
  -> `In QA`

- `blocked`
- `fix_required`
- `failed`
  -> `Blocked`

- `awaiting_human`
- `pr_prepared`
- `done`
  -> `Ready for You`

The exact mapping can evolve, but the user-facing board should stay simple.

## Page Contracts

### Delivery

The default page.

Must show:

- intake entry point
- current workflow
- selected task
- clear next step

Must not feel like:

- a metrics dashboard
- a giant activity wall
- a raw state inspector

### Tasks

The task index is the archive and explorer surface.

Must support:

- finding tasks by state
- scanning recent work
- opening full detail pages

This page can be more detailed than Delivery, but still should not lead with raw internals.

### Task Detail

This is the deep inspection surface.

Default tab should show:

- current handoff
- next step
- live runner output
- latest activity

Secondary tabs can show:

- QA evidence
- artifacts
- history

Task detail pages should prioritize explanation before raw evidence.

### Runs

This page is for execution visibility across tasks.

Must show:

- current runs
- recent completed runs
- error summaries

This is for operational traceability, not the main workflow entry point.

### Setup

This page is for repository and runtime readiness.

It should feel separate from delivery work and only surface when needed.

## Log And Evidence Presentation

Logs should never be rendered as giant undifferentiated blobs when structure is available.

Preferred rendering order:

1. summary
2. structured activity
3. important outputs
4. raw log fallback

For runner output:

- show metadata first
- show concise result summary second
- show consumed/generated files clearly
- collapse raw session noise

For QA evidence:

- screenshot first
- summary second
- trace/log links third

## Status Messaging

Every selected task should show:

- current status
- what Patron last did
- what happens next
- whether a human is needed

Recommended language style:

- “Planning is finished. Development is the next step.”
- “Patron is running QA now.”
- “Patron is blocked because QA evidence is incomplete.”
- “Patron finished its work. Your review is next.”

Avoid vague or purely mechanical phrases.

## Interaction Rules

### Buttons

- one primary button per task surface
- secondary actions visually demoted
- destructive or unusual actions require stronger framing

### Auto Updates

- never full-page reload on a timer
- update live sections in place
- preserve scroll and UI state
- show that Patron is active without locking the screen

### Drag And Drop

Drag and drop should only exist when it is clearly useful.

For v1:

- allow only lightweight ordering interactions
- do not let drag and drop become the primary control surface

### Empty States

Empty states should teach the user what to do next.

Examples:

- “No drafts yet. Start by describing one small task.”
- “No QA evidence yet. Run QA after review passes.”

## Content Hierarchy

Across the product, the hierarchy should be:

1. next action
2. current meaning
3. latest result
4. supporting detail
5. raw internals

If raw internals appear above action or meaning, the screen is wrong.

## Anti-Patterns

Do not ship UI that:

- shows multiple equally strong CTAs for the same task
- leads with raw logs
- exposes all internal states as first-class user concepts
- uses color alone to communicate meaning
- forces the user to guess whether a task is done
- reloads whole pages during active work
- makes the user read several panels to infer the next step

## V1 Implementation Priorities

### Must Have

- Codex-inspired visual tone
- three-panel delivery shell
- simplified board states
- one obvious next action for selected task
- human-readable task summaries
- structured runner log rendering
- non-blocking live updates

### Should Have

- stronger task selection states
- cleaner task detail tabs
- richer event feed styling
- clearer blocked and awaiting-human callouts

### Later

- animation polish
- advanced theming
- denser list customization
- personal layout preferences

## Decision Rule

When choosing between two UI approaches, prefer the one that:

- reduces ambiguity
- reduces noise
- makes the next action clearer
- makes Patron feel calmer
- better matches the Codex Desktop level of polish and restraint
