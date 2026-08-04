# Google Stitch Prompt — Solstice Calendar & Task Planner

Copy everything below the line into Stitch as your generation prompt.

---

Design a desktop web app UI called **Solstice** — an offline-first calendar and task planner that unifies external calendar accounts (Google/Outlook/CalDAV) with task sources (manual entry, Obsidian, Notion) in one timeline, plus lightweight release-date markers (movies/TV, music). Visual style: minimalist, typography-driven, Notion-meets-Akiflow. Light theme, clean whitespace, subtle borders instead of heavy shadows, no gradients or skeuomorphism.

**Typography:** Three-font system. "Playfair Display" (serif, semi-bold/bold, tight letter-spacing) for large display headings only — the day/date title and panel titles. "Inter" for all body text, labels, buttons, and inputs. "Fira Code" (monospace) for small UI metadata: timestamps, badges, all-caps section labels, keyboard shortcuts — always uppercase with slightly widened letter-spacing when used as a label.

**Color palette:** Background white (#ffffff), panel surface light gray (#f8f8f8), warm surface (#f6f5f4), hover state (#f0eff0). Primary text near-black (#1a1a1a), secondary text warm gray (#615d59), tertiary/meta text light gray (#a39e98). Borders are low-opacity black (4-16% depending on emphasis), never solid gray. Accent/interactive color is blue (#4a6cf7) with a light tint (#eef2ff) for active/selected backgrounds. Semantic colors: green (#10b981) for success/completed, amber (#f59e0b) for due-soon warnings, red (#ef4444) for danger/current-time indicator. Four tag colors for project categories: Work = blue, Design = purple (#8b5cf6), Personal = green, Deep Work = amber. Corner radii are small and consistent (4-10px), pill-shaped for badges/counts.

**Overall layout — three-panel desktop shell:**

A slim top navigation bar (~52px) spanning the full width: app wordmark/logo on the left next to a segmented view-switcher control with three tabs — "Day", "Week", "Inbox Focus" (pill-style, active tab has a white background and subtle shadow against the gray track). On the right: a search input with a search icon and a "⌘K" keyboard-shortcut chip, and a solid blue "New Task" primary button with a plus icon.

Below the top bar, three panels sit side by side:

1. **Left sidebar (240px, fixed, collapses below 900px width):** A small month calendar widget with prev/next nav arrows, day-of-week initials, and a grid of day cells — today is highlighted with a filled accent circle, days with events get a small dot indicator. Below it, a vertical nav list with icons: "Unified Inbox" (with a numeric count badge), "Today Timeline", "Completed" — the active item has a white pill background. Below that, a "Projects & Tags" section listing colored-dot tags (Work, Design, Personal, Deep Work) each with a count badge. At the bottom, pinned to the sidebar's base, a "Time Blocked Today" stats card showing a fraction (e.g. "4.5h / 6h") and a thin horizontal progress bar filled in accent blue.

2. **Middle inbox panel (320px, fixed):** A header with the panel title "Inbox" in the serif display font, an unscheduled-item count, and a quick-add text input below it ("Add task to inbox…") with a plus icon. Below that, three small filter tabs: "ALL", "DUE SOON", "HIGH PRIORITY" (mono-font, underline on active). Then a vertically scrolling list of draggable task cards. Each card: a checkbox (custom-styled square, fills solid green with a checkmark when completed, title gets strikethrough), a drag-handle icon, the task title, and a metadata row below with a small colored tag badge (matching the tag color), a due-date chip (turns amber/bold if due soon), and a duration chip in monospace (e.g. "60m"). Cards have a subtle border that darkens on hover with a soft shadow lift; a dragging state shows a dashed border and reduced opacity.

3. **Right canvas panel (flexible width, the main focus area):** A header row with a large serif date title (e.g. "Saturday, July 25") and a monospace subtitle showing timezone and scheduled-block count, plus prev/today/next navigation buttons on the right. Below it, the main content switches between two view modes:
   - **Day Timeline view:** a left time-axis column (6 AM–11 PM, monospace hour labels) next to a scrollable grid with faint horizontal hour lines and even fainter half-hour lines. A red horizontal line with a small circular dot marks the current time. Time blocks are absolutely-positioned rounded cards on the grid, each with a colored left border matching its tag, a title, a time range in monospace, and a bottom edge resize handle. A dashed-outline accent-tinted drop zone appears when dragging a task from the inbox onto a time slot, with a "+ Drop task here to schedule" label.
   - **Week view:** a 7-column grid (plus the time axis column), each day with a header showing the day name/date, today's column highlighted with a light accent tint, same hour-line grid styling as the day view.

**Task detail modal:** A centered overlay dialog (dark translucent backdrop, blurred) containing a rounded white card. Header: small caps-style label "EDIT TASK DETAILS" and a close (×) icon button. Body: a large borderless title input with only a bottom border that highlights blue on focus; two 2-column form rows — (Project/Tag dropdown + Duration dropdown), then (Start Time dropdown, with an "Unscheduled (Inbox)" option, + Priority dropdown); a notes textarea below. Footer: a red "Delete Task" text button on the left, "Cancel" (secondary/outlined) and "Save Changes" (primary blue) buttons on the right.

**Toast notification:** A small dark pill anchored bottom-right with a checkmark icon and short confirmation text (e.g. "Task scheduled on timeline"), sliding up on appearance.

**Screens to generate:**
1. Day Timeline view — main state, sidebar + inbox + canvas all populated with sample tasks/time blocks as described above.
2. Week view — same shell, canvas panel showing the 7-day grid.
3. Task detail modal open, overlaying the Day Timeline view.
4. A responsive/narrow layout where the sidebar collapses and the inbox panel narrows (per the collapse behavior above).

Keep the overall feel calm, editorial, and information-dense but uncluttered — closer to a well-typeset document than a typical SaaS dashboard.
