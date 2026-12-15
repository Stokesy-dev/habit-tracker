# little by little.

[Open the tracker](https://stokesy-dev.github.io/habit-tracker/)

Check a box when you finish a target. Tap its name for personal stats. Select a day in Activity to edit that checklist. The title returns to today. Settings saves text fields on blur. Archive removes a habit from today onward. At least one habit stays scheduled.

## iPhone and Mac

1. Open the site in Safari. Choose **Create account**, confirm the email, then sign in.
2. On iPhone tap **Share → Add to Home Screen → Add**. Select **Open as Web App** if offered.
3. Open the installed app online once. Sign in with the same account on both devices. Installation can create a separate session.

## Local development

Use stable Rust and a recent Trunk. For an independent installation, configure your own project below before running the app. Without overrides this repository uses the public connection details for the deployed tracker.

```sh
rustup default stable
rustup target add wasm32-unknown-unknown
rustup component add rustfmt clippy
cargo install --locked trunk
cp .env.example .env
# Fill in the two public values, then export them
set -a
. ./.env
set +a
cargo fmt --check
cargo clippy --target wasm32-unknown-unknown
cargo test
trunk serve --open
```

On Apple Silicon, if cc points to Claude Code, export CARGO_TARGET_AARCH64_APPLE_DARWIN_LINKER=/usr/bin/clang before Cargo. Restart Trunk and touch src/sync.rs after changing build variables. Local development loads the pinned Supabase client from jsDelivr. Pages bundles it into the release.

## Supabase and deployment

1. In an empty Supabase project, run supabase/migrations/001_tracker.sql once in SQL Editor. This creates two tables, their ownership policies, the read/write functions and Realtime subscriptions through the publication. Keep email/password enabled. In Authentication → URL Configuration set Site URL to the final Pages URL including the trailing slash.
2. Use the project HTTPS URL and **publishable** key from Connect. Never put database passwords or service keys in the app. For another project, replace the defaults in src/sync.rs or override SUPABASE_URL and SUPABASE_PUBLISHABLE_KEY in GitHub Settings → Secrets and variables → Actions → Variables.
3. Set Settings → Pages → Source to GitHub Actions. Push main or run Pages manually. For a renamed repository, change the workflow public URL and the Supabase redirect. The manifest, worker, and links are relative to the site root directory.
4. Run supabase/test.sql in SQL Editor as the database owner on a development project. It rolls back test users and records. Anonymous reads, duplicate completions and cross-account reads/writes are checked.

## How it works

- src/core.rs uses integer day numbers since 1970 UTC shifted by 19,800 seconds for Kolkata. Stats accumulates successes in date order. A failed day resets the counter only after midnight. The default goal compares completed × 6 with scheduled × 5, avoiding rounded percentages. Week starts Monday. Week and month count completed targets divided by scheduled targets through today.
- src/model.rs uses a BTreeMap so a range ending at the chosen day finds its latest schedule. Each dated JSON snapshot includes ordered habits, targets, IDs and the threshold preference. Same-day settings edits replace the day's plan. Earlier plans stay intact. A BTreeSet deduplicates checked date/ID pairs.
- src/main.rs uses Leptos signals. Reading a signal inside a reactive closure makes that view update when the value changes. The theme is device-local.
- src/sync.rs queues explicit checked or unchecked values per account before updating the UI. Rust calls the Supabase RPCs through bridge.js, which handles SDK sessions, Realtime and lifecycle events. PostgreSQL serializes writes per account. Last committed value wins for the same checkbox or same-day settings snapshot. Independent checkboxes merge. Avoid simultaneous settings edits or multiple offline tabs in one browser.
- The worker caches static assets only. After a successful sync a local snapshot supports offline use while a session remains available. Tap the status to retry. Keep the app data until **Synced** appears. Reopening, reconnecting, Realtime events and a minute refresh reconcile state. Clearing browser storage discards unsent changes. Sign out after syncing on shared devices.

## Two-device acceptance test

Use a test account on two browsers. Check one box on A and another on B. Both should show 2/6. Uncheck on B and refresh A. Confirm 1/6. Disconnect A, check a different box and verify Offline. Reconnect and confirm both agree after sync. A second account must have an empty checklist. Rust tests simulate snapshot reconciliation. Physical devices require this separate check.
