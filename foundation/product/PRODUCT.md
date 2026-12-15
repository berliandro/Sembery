# Sembery: Product Context

## What it is
Sembery is a native desktop application for partial least squares structural equation modeling (PLS-SEM), built in Rust as a 1:1 SmartPLS 4 reimplementation. It bundles an estimation engine, a command-line tool and a desktop GUI that share one project format and one results format.

## Who uses it and where
Researchers, lecturers and students in management, marketing and the social sciences who run survey-based path models on a laptop or office workstation in daylight. They alternate between exploring data, drawing a model on screen, running an analysis and reading coefficient tables for a paper or lecture. The desktop app is the "operate" surface: precision, low visual noise and quick recognition matter more than spectacle.

## Core jobs
1. Open a project (or import CSV, Excel or SPSS data) and check the dataset.
2. Draw or edit a path model: constructs, indicators, reflective/formative modes and structural paths.
3. Run the PLS algorithm and the full SmartPLS analysis family: bootstrap, blindfolding, PLSpredict, CVPAT, IPMA, MGA, MICOM, PLSc, moderation, mediation, NCA, CTA-PLS, FIMIX-PLS, PLS-POS, PROCESS, Gaussian copula, weighted PLS, OrdPLS, GSCA and CB-SEM/CFA variants.
4. Read results as clear tables, compare specifications, and export a report to HTML, Markdown, CSV, Word or Excel.

## Voice and principles
- Plain, exact statistical language. Controls say what they do ("Run PLS", "Add path", "Export report").
- Errors name the problem and the recovery ("Select two constructs", "Choose a weight column").
- No hidden magic: every analysis is available from the GUI as well as the CLI, with the same parameters.
- Honest labels: estimated quantities are named as SmartPLS names them.

## Platform and assumptions
- Windows-first desktop (eframe / egui, glow renderer), keyboard and mouse.
- Light theme is primary (daylight office use); a dark theme is provided for low-light sessions.
- Project files stay plain JSON next to the data; results are saved as JSON files beside the project so the CLI and GUI stay interchangeable.
- Assumption (from the brief): "modern minimalist like Google" means Material 3 / Material You: tonal color roles, rounded shapes, clear typographic hierarchy, generous spacing and restrained elevation.
