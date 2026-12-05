# Design contract — Pastel Scientific Bento
Preserve inherited tokens: light canvas #F7F5EF, panel #FFFFFF, text #263444, secondary #526071, primary #67569A, lavender #DCD6F7, sage #D8EBDD, blue #DCEAF7, peach #F5DFD3, border #C3C1C9; dark canvas #20242D, panel #292F39, text #F0F2F6, secondary #BAC4D1, primary #C4B5FD. Test actual contrast. Inter or Segoe UI; 24/32 title, 18/26 section, 14/21 body, 12/18 caption. 4/8/12/16/24/32 spacing, 8/12/16 radius, 120–180 ms motion with reduced-motion. No glass, gradients, decorative cards, AI jargon.

Shell: grouped collapsible 216–248px sidebar, project selector, single title, actions aligned right, optional resizable inspector; at 1024×768 collapse panes. 12-column bento overview, 16px gap, 24px padding; data screens use tables/plots, not bento everywhere. Group navigation: Data (datasets/samples), Analyze (sequence/variants/omics), Research (genotype, comparative, evolution, breeding, regulatory), Workflows (jobs/reports), Assistant/settings. Preserve existing routes and shortcuts.

| Screen | Layout | Primary action | Evidence/state |
|---|---|---|---|
| Dataset Hub | table + details | Import dataset | checksum, source, license, missing cache |
| Sequence | QC chart grid + file table | Run QC/alignment | denominator, reference, progress |
| Variants | virtual table + inspector | Filter or run caller | assembly, quality, HGVS warnings |
| Genotype/phenotype | cohort table + plot/pedigree | Compare observed records | units, missingness, provenance |
| Single-cell | QC controls then embedding + gene panel | Run analysis | matrix dimensions, method, seed |
| Comparative | ortholog table + gene inspector | Import or search | source, thresholds, ambiguity |
| Evolution/network | full canvas + toolbar + inspector | Open tree/graph | legend, topology, edge semantics |
| Regulatory AI | experiment table + metric plots | Evaluate model | splits, uncertainty, model card |
| Workflow | DAG + run list | Run validated pipeline | actual progress, retry/cancel |

All screens: loading/empty/error/partial/unavailable/complete states, meaningful labels, visible focus, keyboard controls, accessible chart summaries, text+shape not color alone, no fake percentages. Figma if authorized; otherwise wireframes and actual component previews. Review screenshots 1024×768,1280×800,1920×1080 at 100/150% scaling. Test task completion, keyboard, contrast; no fabricated user research.
