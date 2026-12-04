# Design system — Pastel Scientific Bento
## Visual language
Quiet, professional, approachable. Bento overview uses 12-column desktop grid with 16px gap and 24px outer padding; core data pages use split panes/table, not decorative cards. Soft neumorphism limited to surface depth: light shadow 0 2px 8px rgba(38,52,68,.08), subtle inner shadow only on noncritical surfaces; boundaries and focus always visible.
## Tokens
Light: canvas #F7F5EF; panel #FFFFFF; lavender #DCD6F7; sage #D8EBDD; blue #DCEAF7; peach #F5DFD3; text #263444; secondary #526071; primary #67569A; border #C3C1C9; focus #514187. Dark: canvas #20242D; panel #292F39; text #F0F2F6; secondary #BAC4D1; primary #C4B5FD; muted surfaces #35334B/#2E4039/#303D4D. Test actual contrast rather than assuming token compliance. Use darker semantic text on pastel surfaces. Plot palette distinct, markers/line patterns and accessible legends; do not encode significance by color alone.
Typography: bundled Inter or system Segoe UI (license checked); title 24/32, section 18/26, body 14/21, caption 12/18; tabular numbers and monospace only for sequence/coordinates. Spacing 4/8/12/16/24/32; corners 8/12/16; icons Lucide 18–20 with text/tooltip. Buttons min 36–40px, visible focus, no icon-only destructive action. Motion 120–180ms; reduced-motion support. No glassmorphism, gradients, giant hero, fake badges or AI marketing copy.
## Screen specification
| Screen | Layout/action | States |
|---|---|---|
| Welcome | Open project / New project / Try demo; local model optional | Missing prerequisite, no recent projects |
| Overview | Bento: recent work, samples, quality summary, active jobs | Empty, loading, actual results only |
| Projects/Samples | Searchable table, import wizard, detail pane | Invalid files, duplicates, missing indexes |
| Quality control | Summary, per-base quality/GC/length charts, warnings with explanation | Partial failure, cancel, no data |
| Genome browser | Track list, coordinate toolbar, central tracks, detail pane | Missing reference/index, out of region |
| Variants | Virtualized paged table, filter sidebar, detail drawer | No matches, missing genotype, annotation conflict |
| Gene expression | Sample design, PCA/heatmap/volcano when valid | Insufficient replicates, invalid design |
| Workflows | Stepper, job history, expandable logs | Queued, interrupted, failed, completed |
| Reports | Preview, export, provenance details | Export error, incomplete analysis |
| Assistant | Dockable panel, current analysis context selector, citations | No Ollama, no model, no evidence, streaming, cancel |
| Settings | Storage, local models, appearance, privacy, diagnostics | Missing prerequisites, disk space warning |
## UX rules
Onboarding progressive, skip/revisit; use plain language e.g. “Choose files”, “Run analysis”, “Explain results”. Preserve genuine scientific terms with optional definitions. No fake progress percentages; indeterminate when unknown. Skeletons only when helpful; error explains recovery; confirmation for deletes. Tab order, semantic labels, screen-reader chart summaries, focus restoration, accessible dialogs. At 1024x768 collapse sidebar and detail pane; test 1280x800, 1920x1080 and 150% scaling. Review screenshots with Impeccable/UI UX Pro Max, actual contrast tests and keyboard walkthrough. Avoid technical jargon in primary UI; advanced logs remain available to researchers.
