# Changelog

## 2026-11-30

### 0.1.53

- feat(install): prepared and verified the browser preview during online installation, reused compatible runtimes, and added `ev --setup-browser` for repairs and offline installations returning online.
- fix(browser): made the mouse wheel scroll the loaded document without moving the workspace caret or activating a link.
- fix(composer): kept long command and file searches visible while typing, restored grapheme-safe command deletion and Backspace-to-return, and made pasted file filters and newlines continue from the current draft without stale selections.
- fix(forms): aligned the intake preview and Eevee selection with the guarded return action, removed duplicate mode labels, and returned directly to the invoking surface after enabling Auto without changing a pending request's form.
- feat(browser): added an on-demand Chromium drawer for inspecting a local web app or reading linked documents without sending the page to a model, borrowing a signed-in profile or replacing the current draft.
- fix(auth): distinguished a received browser callback from a completed sign-in, surfaced system browser launch failures without ending the attempt, and reported whether the credential was saved or kept for the current session.

## 2026-11-10

### 0.1.52

- chore(release): published v0.1.52 from exact sourceda139ce after native42759985772/all six jobs and immutable promotion42761976207; verified eight public assets, downloaded Linux response/permission journeys and genuine0.1.51→0.1.52 data/Unicode-caret-preserving update without changing previous releases.
- fix(test): waited for the follow-up marker inside the rendered transcript viewport before inspection instead of treating durable request settlement as visible completion.
- chore(release): advanced the package to 0.1.52 with SQL20, complete SDK bridge13, TM2 and formation2; required replacing SDK main, policy and dependencies together.
- feat(release): bundled native web search/page reading, Codex dynamic web tools, reviewed Claude SDK web tools and ACP web reviews under the existing Automatic/Ask policy and private-address protections.
- feat(release): bundled the simpler Help/home/header/composer, smaller portrait, settled one-key approvals with truthful hints and mouse-wheel scrolling across overlays, reviews, pickers and the home response.

- fix(ui): made the mouse wheel scroll every overlay, review and picker (as three Up/Down presses per notch) instead of only the response viewport, and let it scroll the home response from anywhere on screen.
- fix(permissions): let auto-presented permission reviews scroll before Enter, so a long review can be read to the end and its one-key allow becomes available.
- fix(ui): renamed the footer scroll position from "Detail line N" to "Line N".
- fix(permissions): showed the `a`/`n` hint on auto-presented reviews only while those keys actually answer, falling back to the Enter review hint during the 800 ms settle, after other typing or before the summary was shown, and repainted the hint the moment the keys unlock.
- fix(permissions): kept scrolling and `d` from disabling one-key answers on permission reviews, matching command reviews, so reading a long review no longer forces the Enter path.

## 2026-11-09

- feat(permissions): accepted `a`/`n` directly on a settled auto-presented permission or command review (800 ms on screen, no other key since, summary shown), replacing the Enter → choose → confirm sequence while keeping typing-in-progress from ever counting as consent.
- feat(ui): shortened permission reviews: the title names the request, the queue position appears only with several waiting reviews, the duplicate owner line and the premature "Selected: Deny" line are gone.
- feat(tools): offered host web search/page reading on the Codex CLI route as dynamic tools with the same review and executor.
- feat(claude): enabled the Claude SDK's built-in WebFetch and first-party WebSearch behind the host Automatic/Ask review with readable web reviews, refusing local/private/credentialed WebFetch URLs before review; raised the sidecar bridge to revision 13.
- feat(acp): labelled ACP agents' own fetch permissions as web reviews and told agents that web use follows host review.
- fix(permissions): let web reviews follow saved Automatic in Plan/Review on every route, since they cause no local effect.
- feat(tools): added host-executed `eevee_web_search` and `eevee_web_fetch` for native routes, gated by the saved Automatic/Ask policy with an exact `eevee-web` review, keyless DuckDuckGo or `BRAVE_API_KEY` Brave search, readable HTML-to-text paging and correctable network failures.
- fix(security): refused private, loopback, link-local and unique-local addresses for web requests at DNS resolution and after redirects unless `EV_WEB_ALLOW_LOCAL=1` is set, and refused URLs or queries carrying credentials.
- test(tools): covered web tool schemas, validation, address policy, HTML conversion, paging, binary refusal, search parsing, bot checks and the native permission loop on every protocol; added an ignored live network check.
- feat(ui): rewrote Help as a three-step START HERE plus everyday keys/commands, game terms and a two-line safety summary.
- feat(ui): turned the home invitation into aligned `/connect`, `/resume`, `@` and `/help` rows and moved Ctrl+S Draft into the footer while typing.
- feat(ui): let the partner card alone name the lead at roomy widths (nickname row plus `Species · Type` row) and replaced the header identity with `Evolution: Auto|Pinned` and `default model`.
- feat(ui): shortened everyday command descriptions and provider/formation notices, dropping "nothing sent"/"no work" reassurances.
- feat(ui): hid the routine `Profile: on · N B` row, unreported-token meter text, empty move lists and verified artwork provenance unless `/verbose` or a problem needs them; renamed the idle activity to `Ready` and muted the follow line.
- feat(ui): shrank the companion portrait slightly (22×10 → 20×9 cells).
- feat(ui): removed duplicated chrome so each fact appears once: dropped the bracketed capability chip that repeated the policy label, the composer's border and idle key hints that repeated the footer, and the command picker's in-panel key row (its keys, including Ctrl+K All, moved to the footer).
- feat(ui): simplified the Request title to `Request` plus an attachment count only when files are attached; the draft owner is named there only when the party has more than one partner.
- feat(ui): shortened the empty home invitation to the starting commands and the Ctrl+S draft key, and shortened the behavior-profile row to `Profile: on · N B`.
- fix(ui): stopped showing a same-form `Auto Eevee → Eevee: no plan yet` row and a misleading fresh-context notice on a first request; hid the successful transport summary behind `/verbose` and removed the repeated PgUp/Dn hint from the follow line.
- fix(ui): blanked the partner card's `No criteria yet` placeholder and muted its idle command hint.

## 2026-11-06

### 0.1.51

- chore(release): publishedv0.1.51 from exact source75d48e6 after native42154277173/all six jobs and immutable promotion42156433444; verified all eight public assets, both PowerShell engines' real PATH/caller/rollback behavior, downloaded macOS usage/output and genuine0.1.50→0.1.51 data/Unicode-caret-preserving update without changing previous releases.
- chore(release): advanced the package to0.1.51 with SQL20, complete SDK bridge12, TM2 and formation2 unchanged.
- feat(usage): replaced clipped token rows with readable request/task/launch summaries showing input/output, cached/reasoning subsets and estimated USD together; made complete price/source/date and route details scrollable at compact sizes without moving drafts or carets.
- fix(usage): retained `est.` on home monetary summaries, exposed `/usage` in spare compact header space and kept unreported, partial, plan, external-agent and local costs distinct from zero-priced API work.
- fix(pricing): displayed tiny positive USD estimates as a positive upper bound instead of rounding them into an apparently free request, while retaining unknown-cost remainders.
- fix(pricing): stopped unlisted model versions from inheriting an older similarly named built-in rate; retained explicit user-defined prefix overrides and dated snapshots of known aliases.
- feat(ui): styled response headings, lists, quotes, emphasis and inline code through the cached transcript while retaining literal content, source syntax, Unicode wrapping and paused anchors.
- feat(ui): separated bounded literal program prints from tool status with an output rail and visible clipping, without treating command logs as Markdown or changing execution evidence.
- fix(ui): resumed latest-output following on an admitted Enter/Send, including follow-ups from a paused transcript; retained paused reading through passive updates, blocked requests and inspection.
- fix(windows): registered successful installations in the current user's persistent PATH and the invoking ScriptBlock process, preserved raw unrelated entries and value kinds, avoided duplicate destinations and rolled back publication when registration failed.
- test(windows): extended disposable-host installer acceptance with fresh-process command discovery, repeat-update and rejected-update PATH preservation, registry-denied rollback and explicit user-PATH mutation consent.
- fix(ci): restored the original registry DACL after each Windows denied-write installer probe instead of replaying an unmodified security object that left the fixture's own deny rule active.
- fix(windows): preserved quoted legacy PATH aliases while adding one searchable unquoted destination, fixing fresh PowerShell discovery after an otherwise successful update and retaining idempotent effective-path registration.
- chore(branding): audited source, manifests, settings, documentation and filenames for reference-specific branding and retained an independent implementation without reference dependencies or identifiers.

- feat(devin)!: replaced the Devin CLI/ACP connection with native Connect/protobuf model discovery, router assignment, streaming chat and the existing host coding/tool/conversation engine; removed CLI auth/status and child-token injection.
- feat(auth): added owner-bound Devin browser OAuth with PKCE/state, loopback or hidden pasted callbacks, private app-owned saved credentials and explicit session-only storage; retained masked API/session keys and explicit environment sources without CLI-store imports or automatic refresh.
- fix(devin): preserved exact visible model identities, separate reasoning variants, legacy enterprise-key authentication, private in-run signatures, reported usage and completed public follow-up roles without guessing models or replaying effects.
- fix(devin): refused unreviewed server-directed destinations, malformed/truncated tool arguments, oversized/compressed frames and unsuccessful terminal trailers before granting host effects; retained cancellation without task replay.
- test(devin): exercised actual both-size TUI metadata/auth/router requests, real file creation and Python execution, follow-up history, trailer failure and cancellation; verified Devin and shared OpenAI OAuth hidden-input/callback/cancel recovery without live-account claims.

## 2026-11-04

### 0.1.50

- chore(release): publishedv0.1.50 from exact source7c3163f after native41829455289/all six jobs and immutable promotion41832144350; verified all eight public assets, downloaded Windows/Linux coding/login/mode/tool behavior and genuine0.1.49→0.1.50 update/data/credential/Unicode-caret/Ask/uninstall/reinstall preservation without changing previous releases.

- feat(permissions)!: made ordinary agent file changes, builds, tests, programs, requested downloads, connected tools and bounded read-only helpers automatic by default across partners; retained explicit rules, read-only modes, exact scope validation and cancellation/unknown-effect stops.
- feat(permissions): saved Automatic or Ask through the existing global preference writer so `/auto-approve` and `/auto-approve-off` survived new tasks, partner changes and restarts; replaced ephemeral task/session grants and removed `/auto-approve-session`.
- fix(permissions): kept failed initial preference restoration from enabling Automatic, preserved newer explicit choices over delayed loads/acknowledgments and parked saves, and retained separate questions, connection/login/trust setup and selected-local-commit reviews.
- fix(permissions): disabled automatic decisions when existing rules could not be loaded, exposed the error without replacing the file, and kept legitimate bounded read-only helper/tool decisions automatic without granting Plan/Review writes or commands.
- fix(mcp): attributed default automatic calls to the actual execution policy and rechecked their automatic effect lease at dispatch, rather than recording a manual user review or bypassing the unknown/pending-effects floor.
- fix(execution): retained the actual pre-start runtime, dispatch or OS refusal in durable command evidence and agent results instead of replacing it with a generic invalidated-approval message; kept no-start and no-replay semantics.
- fix(windows): launched frozen local executables through an identity-equivalent Win32 spelling so installed legacy runtimes could initialize, while rejecting path-normalization substitution and retaining suspended owned-tree admission.
- feat(ui): displayed Automatic or Ask prominently at compact and wide sizes, with explicit read-only modes taking precedence and visible unsaved-preference diagnostics.
- fix(ui): expired evolution receipts three seconds after first rendering and repainted idle completed responses without a dismissal key, including static/reduced-motion notices, without changing form selection or frozen role instructions.
- fix(ui): distinguished synthetic response-gap anchors so compact retained-response paging advanced to the real end instead of cycling back to an earlier settled request.
- test(agents): exercised default automatic coding through real compiler failure/repair/build/program execution and corrected HTTP download, preserved manual denial/cancellation coverage under explicit Ask, and added durable mode and connected-tool/helper acceptance.
- chore(release): advanced the package to0.1.50 while retaining SQL20, complete SDK bridge12, TM2 and formation2; made the explicit approval field part of strict durable-reader admission.

### 0.1.49

- chore(release): advanced the package to0.1.49 with SQL20, complete SDK bridge12, TM2 and formation2 unchanged.
- fix(auth): admitted safely protected SYSTEM/Administrators-owned Windows home anchors so successful native logins could persist across all native providers, while retaining current-user-only ownership for app credential directories/files, no-follow identity checks and refusal of untrusted write grants.
- fix(auth): recognized Windows OWNER RIGHTS grants as permissions of the already-admitted actual owner, not an extra credential reader or a valid owner SID; accepted standard private folders without rewriting ACLs while keeping foreign/broad grants refused.
- fix(auth): separated Windows home admission failures from credential/source failures and removed misleading ChatGPT-only re-login advice; kept explicit session-only choice and never changed user/provider ACLs or silently selected another credential source.
- test(auth): extended native account replacement and five-provider persistent/session/restart regressions to Windows with default token ownership and known private home ACLs; added actual connection-UI save/replacement/session/restart acceptance and refusal of a writable home before credential storage.

### 0.1.48

- chore(release): advanced the package to0.1.48 while retaining SQL20, TM2 and formation2.
- fix(agents): kept actionable native coding requests alive after definite compiler/program failures and correctable zero-effect tool-input refusals; preserved original correlated arguments, bounded continuations, denied-permission stops and unknown-effect fail-stop without inventing identical-command rerun obligations.
- fix(tools): excluded non-executed invalid inputs from progress fingerprints, so a recoverable schema mistake no longer terminated the request with a serialization failure or became a false user denial.
- feat(agents): directed code creation, editing, builds, program execution and requested downloads through each route's existing reviewed tools, with actual exit/byte/digest checks and no implicit fetched-code execution or separate effect executor.
- fix(mcp): completed bounded paginated discovery, rejected duplicate/cyclic/partial catalogs and overlong composed names, and retained executable schemas exactly instead of rewriting keys, enums and defaults during display sanitization.
- fix(sdk): required every operation-specific tool exactly once, raised the coding allowance from16 to128 turns, retained the USD5 estimated stop threshold, and reported authoritative turn/budget exhaustion as Incomplete rather than a generic failure without resubmitting work.
- fix(sdk)!: advanced the complete SDK bridge to12 so an older sidecar could not pass inspection while still enforcing the obsolete16-turn limit or incomplete tool roster; old/mixed source-policy bundles were refused before model submission with an explicit replacement instruction.
- feat(ui): exposed route/operation-specific tool and download availability through `/tools`, including read-only restrictions and selected MCP eligibility; kept readable tool calls, actual exits and bounded output inline at every width with explicit failed/stopped/unknown states.
- fix(ui): projected shared Codex/SDK/ACP command callbacks into the same readable lifecycle without duplicating native rows, and settled missing-result tool projections as stopped-request/unknown instead of leaving them running or inferring success.
- fix(evolution): limited automatic in-flight appearance changes to one per owned logical request, retained Send-time role selection and progress updates, rejected stale-claim activity, and kept the display-only latch bounded to live lead/parked claims.
- fix(prompts): clarified that only the current frozen behavior profile applied, earlier session profiles were historical rather than cumulative instructions, and working-style specialties never overrode the requested task or host tool policy.
- test(agents): extended real native/controlled coding journeys through compiler failure, reviewed repair, execution, HTTP404 correction and exact binary-resource download; added complete paginated MCP and production SDK limit/roster coverage without live credentials.
- test(ci): aligned native HTTP/artifact fixture hang guards to30 seconds after parallel Windows durable acknowledgments exceeded the old5-second store/8-second next-round limits; preserved every effect, atomic-budget, ownership and outcome assertion without changing product deadlines.

## 2026-11-03

### 0.1.47

- chore(release): advanced the package to 0.1.47; SQL schema 20, SDK bridge 11, TM2 and formation 2 were unchanged, and stores of an older SQL schema were now refused instead of migrated.
- docs(readme): rewrote the README without release-specific sections, captions or pinned version numbers; release history moved entirely to this changelog, and data, backup, sidecar and Windows troubleshooting guidance was consolidated.
- test(runtime): widened the journal quota test's storage-event hang guard from 5 s to 30 s after one Windows CI fsync exceeded it during 257 sequential writes.
- feat(storage)!: removed every pre-release SQL schema migration (0→20), the schema-specific inspection branches and the `<data dir>-backups/` pre-migration copy; an empty store was created directly at schema 20 (DDL verified identical to the former migrated result, including partner #1), and any older store was refused before a write with its bytes unchanged and a pointer to `--export-data`, which still read historical task layouts.
- test(storage): deleted 24 migration-only tests and helpers, kept the current-schema parts of three mixed tests, rebuilt the hot-journal crash fixture around a current-schema write, and added a refusal-plus-export regression for older stores.
- fix(storage): generated every non-blocking storage queue method from one shared `Worker::offer`, so a full queue retained a context request instead of panicking on `unreachable!`, and removed the 16 hand-copied variants and their three copy tests.
- perf(tests): stopped retry-sequence fixtures waiting 8 s for unrequested responses, slept 1/50 of the real retry backoff in tests, lowered the test-only native tool-call budget from 128 to 32 and ran the three ACP file-callback routes concurrently; suite wall time fell from 32.8 s to 25.8 s and summed test time from 437 s to 372 s.
- fix(providers): classified native provider failures (stream error envelopes, failed/incomplete responses, non-success finish/stop/block reasons and bounded non-success HTTP bodies) from typed codes only across Responses/Codex, Chat Completions, Messages and Gemini, so the reason named the cause (overloaded, rate limit, quota/billing, context limit, output limit, content policy, invalid request, authentication, permission, not found, server error, timeout) with the provider's short code and a concrete next step instead of a bare "inference error"; provider prose and bodies stayed omitted and retry eligibility was unchanged.
- fix(providers): stopped labelling a provider-reported terminal failure as "remote completion/cancellation is not confirmed"; only unattributed reader failures kept the unknown-outcome wording.

### 0.1.46

- docs(release): published v0.1.46 from9a85a56 using native41581839732 attempt1 and publication41584897503 without rebuilding; verified latest identity, eight public assets/seven checksums/five native layouts, earlier-release preservation and actual public Linux upgrade/resume/uninstall with draft/caret/data intact.
- fix(ci): injected OAuth callback page-write failure after socket deadline setup, so macOS socket configuration could not prevent callback validation or discard the received authorization code.
- fix(storage): assigned a fresh task revision when tool activity changed the automatic form, preserving the evolved snapshot across older save acknowledgements instead of refusing it as stale or conflicting.
- test(runtime): migrated native todo roles and explicit Plan/Review acceptance, verified live activity appearance separately from durable state, and observed only newline-complete progress log records without hiding malformed committed records.
- perf(ci): ran shared session/interaction/continuation smoke once concurrently instead of on all five targets, kept OS-specific release/security checks, and moved expanded protocol/contract regression to one weekly/manual Linux row.
- perf(tests): omitted test debug symbols and removed redundant CPU-architecture unit-suite repetitions, prose/default/copy/wiring tests and duplicate profile aliases without changing release optimization or replacing real boundary regressions with ignores.
- chore(release): advanced the package to 0.1.46, retaining SQL20, SDK bridge11, TM2 and formation2 and preserving earlier release tags and assets.
- feat(providers): required a structured role on every Eevee `todo` step (schema without null, refusals returned to the model) and offered the same todo tool to Codex as a client-executed dynamic tool.
- feat(evolution): evolved the running request from its own tool activity (write → Flareon, command → Jolteon) whenever the plan's focus step named no role, so untagged plans and planless requests still evolved.
- feat(evolution)!: started every Send from the adopted plan's focus-step role regardless of wording and removed the last request-text tables (read-only phrases, continuation phrases and the whole intent classifier).
- feat(forms)!: stopped narrowing tools from request wording; only explicit Plan/Review mode is read-only, so consecutive ordinary requests kept one provider conversation, and leaving Plan mode carried the completed plan as public context.
- feat(moves)!: replaced word-list similarity (Korean particles, English articles, verb lists, intent classifier) with language-agnostic slot shapes and character edit distance; dismissing a proposal also dismissed every observed wording.
- fix(ui): reworded evolution reasons to describe the observed work instead of claiming "you asked".
- feat(evolution)!: made automatic evolution follow the model's role-tagged plan on every route and while the request runs; the request text no longer picked a form, and mid-run evolution changed appearance only while the running request kept its owner, tools and approvals.
- feat(providers): sent the same role-tag plan contract (`progress_policy`) to Codex, Claude Agent SDK and ACP routes and normalized supplied `[role]` step tags into structured phases without assuming live-model compliance.
- fix(auth): sent the OpenAI browser sign-in redirect as the registered `http://localhost:<port>/auth/callback` spelling instead of a numeric loopback address, and served the callback on both IPv4 and IPv6 loopback.
- fix(auth): kept OpenAI device authorization alive through 429 slow-down (+5 s interval, capped at 60 s) and up to three consecutive transient network/5xx polling failures, reusing the one issued device code; setup and other statuses still stopped without retry.
- feat(moves): listed every active library move in the move menu after the quick slots, with a row-scrolling two-column grid, so a form was no longer limited to four usable moves.
- feat(moves): let every form learn repeated request moves, including Eevee, Vaporeon, Jolteon, Umbreon and Leafeon, and fell back to the form's own last submitted instruction when its signature task/pin/run source was unavailable.
- feat(forms): gave each form a distinct default working style, answer shape, tool habit and avoid-list in its visible behavior profile.

## 2026-11-02

### 0.1.45

- docs(release): published v0.1.45 from b27cbd9 using native41421707024 attempt1 and publication41425630610; verified eight public assets, complete24/34 Linux installation, both-size changed runtime and actual Windows public repair without replacing older bytes or weakening protection.
- fix(evolution): kept a later imperative build/fix instruction when an earlier occurrence of the same verb only described a method, while retaining quoted-source, negation and explicit readonly/manual boundaries.
- fix(ui): bounded successful completion metadata to one compact row so a received answer stayed visible beside pinned-form and learning notices, while preserving wider failure causes, recovery actions and full verbose details.
- test(moves): selected exact quick slots or full-library records, observed live editor closure for idle learning and exposed complete candidate scope before explicit confirmation without weakening editor, storage or effect-review guards.
- chore(release): advanced the package version to 0.1.45 without changing SQL20, SDK bridge11, TM2 or formation2.
- fix(ci): bounded Defender protection-readiness synchronization after configuration and intelligence update, retained all required protections and single-attempt update/scans, and recorded initial/final state instead of conflating startup with a payload detection.
- fix(auth): retained typed native sign-in stage/status/remedy above scrolling diagnostics, preserved HTTP errors without consuming private bodies, cleared stale issuer details on newer failures and rejected foreign or mismatched login continuations.
- fix(ui): grouped identical connection policies without losing actions or distinct evidence/restrictions, and removed unsupported workspace-policy assumptions from generic account recovery.
- fix(auth): showed local save/idle waiting before login, revoked unavailable review consent and restored only neutral controls when ready instead of leaving an apparently armed but blocked Connect action.
- test(auth): covered native HTTP/privacy/owner-generation precedence and minimum-size readiness, and read complete bounded callback headers instead of assuming atomic TCP delivery or a platform-specific default login method.
- feat(auth): styled Eevee-owned OAuth callbacks with self-contained light/dark workbench pages and original geometric artwork, separated received/denied/invalid guidance and retained strict privacy headers without claiming premature connection success.
- fix(windows): repaired a missing owned executable from fully verified surviving installation metadata, separated metadata and executable publication/rollback, and retained create-only repair plus strict reviewed-operation and uninstall refusal.
- test(windows): covered missing-executable checksum/metadata/owner refusals and exact repair, verified native PS5.1/PS7 caller continuation and installed interactive quit, and exercised public online .41–.44 upgrades without changing security settings or published bytes.

## 2026-11-01

### 0.1.44

- docs(release): published v0.1.44 from f9ecae4 using native41288800890 attempt1 and publication41292028764; verified all eight public assets/seven checksums/five native layouts, protected Windows execution, exact-package24/34 installation/terminal acceptance and actual publicly installed interaction without replacing earlier releases.
- fix(release): extracted explicit version notes from dated changelog sections and stopped at the next heading instead of failing publication or including earlier release history.
- fix(storage): continued one selected-task or new-task action after the old draft/caret save was acknowledged, retained current data on failure and retired queued navigation on quit instead of requiring repeated commands.
- fix(ui): refreshed partner-release readiness from live committed state without reopening the review, retained actual roster-write errors and required explicit release consent after storage settled.
- fix(ci): created the fresh native evidence root before Windows installer child evidence, preserving strict stale-directory refusal and every required native step.
- test(runtime): removed retired normal-exit review interactions from installed terminal, execution and cooperation journeys while preserving real discard, loss, permission, effect, journal and restart checks.
- test(ux): passed final source execution, multi-owner cooperation, quiet-save/exit/failure, bilingual evolution, original-pixel resize and real contention/cancel recovery; removed obsolete account/Todo prose pins while retaining all six no-dispatch journeys and actual wire-boundary proof.
- fix(windows): prevented installer errors from terminating a calling PowerShell host, isolated invocation state from caller script variables and preserved catchable failures, caller settings and atomic installation ownership.
- fix(runtime): replaced repeated quit/cancellation reviews with direct stop and idempotent safe exit, waited only for actual work and required writes, prevented read-only memory hydration and stale terminal generations from trapping exit, and blocked authentication handoff during shutdown.
- fix(storage): coalesced draft writes after 1.5 seconds idle with a 10-second continuous-edit cap, deferred caret/view-only persistence and retained exact latest metadata on explicit Send/save/quit without weakening stale-ack protection.
- fix(agent): separated valid incomplete responses and bounded pauses from genuine failures, kept public answers usable for explicit follow-up and surfaced actual safe tool/error causes before generic diagnostics without replaying effects.
- fix(ui): showed one compact typed reason/action summary per logical request, separated scroll pause from execution, retained source boxes and original Eevee artwork, preserved verbose producer attribution and moved picker details to Alt+D.
- fix(ui): kept late evolution receipts behind current incomplete, stopped, failed and unknown results without consuming the retained transition, preserving the actual cause and useful output at compact sizes.
- fix(terminal): printed post-restoration shutdown warnings on a fresh primary-screen line instead of overwriting the caller's current line.
- fix(runtime): recovered queued and known-unsent follow-ups without truncation, retained overflow for explicit recovery and used one neutral storage/loss choice instead of silently discarding drafts.
- test(windows): reproduced original caller termination on PS5.1/PS7 and passed fixed native41277346967 install/update/rejected-checksum/caller-state/interactive-quit/uninstall paths without security-policy or antivirus bypass.
- test(ux): reproduced repeated task writes during continuous typing on the frozen request baseline at both supported sizes and added actual terminal quiet-save/caret/restart/stop/quit/failure acceptance.
- test(ui): passed all ten direct-exit/save/restart/failure journeys, both continuous-response viewport journeys, both full evolution/intent backtests and five original-pixel graphics modes; retained the initial overlay failure and its RED/GREEN regression.
- test(windows): passed default interactive installer animation and caller continuation/state on PS5.1/PS7 in protected native41282660432 without bypassing validation or protection.
- chore(release): advanced the package version to 0.1.44.
- feat(agent): continued native current-request unfinished todo work within one owned logical request, retained actual turns/results and bounded completion reminders without replaying completed effects.
- fix(agent): kept blocked, denied, cancelled, waiting, failed and no-progress obligations distinct from completion, preserved reachable independent work and propagated qualified outcomes through cooperation and delegation.
- fix(agent): excluded observation-cache telemetry from useful-progress fingerprints while preserving substantive source evidence and the exact model-visible tool results.
- fix(agent): bound completion obligations to successful todo mutations in the current request instead of inherited task adoption or old views, preserving ordinary fresh-request answers.
- ci(windows): added ordinary PowerShell-parent ConPTY and private classic-console startup, pinned-sprite, native-input, explicit-exit and full restoration qualification alongside the existing protected package scans.
- test(agent): reproduced published0.1.43 stopping before a second approved file and added actual terminal/filesystem continuation and stopping-boundary acceptance.
- test(agent): synchronized the fast no-progress ownership sample with its actual in-flight round and used semantic socket cancellation instead of waiting for a live spinner to become idle.

### Prior verification and publication

- docs(verification): passed exact-source native41225157352 at0380686 across all five targets, all50 completion journeys and twelve PowerShell cases with protected current-intelligence Windows scans; completed16 local progress journeys through preserved14+2 composition and held publication pending the affected-device startup diagnosis.
- docs(windows): retained the affected-device startup incident as unresolved after unchanged public bytes passed controlled PowerShell checks and documented executable/version/error/exit diagnostics without protection bypasses.
- docs(release): published v0.1.43 from `1d94a2f` after native41210647678 attempt1 and release41212749583, verified all eight public asset digests/seven checksum rows/five exact qualified native archives and preserved every older tag and release.
- docs(verification): passed downloaded-host response/color/file-stream/file-consent/evolution/graphics journeys, the10-case intent backtest, real Ghostty source/review/resize/exit captures and one complete24-group installation lifecycle with all34 installed terminal scenarios; retained the separate device-antivirus and terminal-font limits.

## 2026-10-31

- ci(macos): moved ARM64 qualification and recurring terminal regression to pinned supported macOS15 runners, preserved the native architecture and all acceptance steps, and removed the retiring macOS14 runner dependency.
- fix(ci): refreshed Defender intelligence with its supported native updater, required and retained its exit code/log, and resolved the active scanner again after platform changes without retries, protection waivers or relaxed scan acceptance.
- fix(ui): prioritized actual source over a closing edge in one-row viewports, preserved byte landmarks when decorative rows disappeared and removed unrenderable one-row native thumbnails from the factual work strip without changing the original partner portrait.
- fix(evolution): described unclassified requests as general work instead of falsely claiming code-change intent while retaining existing appearance, effective capability and explicit policy.
- feat(ui): enclosed actual growing file snapshots in filename/lifecycle source boxes with numbered highlighted code, resize-safe byte anchors and real live edges while leaving ordinary answers open and preserving exact approval boundaries.
- feat(ui): simplified popup outlines, separated command names from descriptions, widened local confirmation/file-review sheets, kept unoccluded partner portraits visible during docked file review and placed command decisions after their immutable scope without changing approval authority.
- fix(graphics): renewed Kitty pixel residency after full-terminal clears, retransmitted cached pixels before same-geometry placements on resize and retained confirmed cell metrics during bounded refresh instead of flashing a low-resolution fallback.
- fix(evolution): kept explanatory repair requests read-only across ordinary, diagnosed and filename-based routing while retaining separately requested conditional repairs and explicit policy/negation/quoted-source boundaries.
- fix(ui): retained spacer anchors during one-line transcript traversal so scrolling crossed response boundaries, and aligned cached syntax ranges to grapheme clusters so colors did not drop combining marks.
- feat(ui): highlighted supported fenced code and file-preview syntax with cached semantic ranges, emphasized error/warning labels in responses and local command output, and preserved original text, CJK offsets, monochrome emphasis and approval authority.
- fix(ui): removed the response box and interior padding, widened ordinary transcripts beside a borderless compact partner card and preserved the original 22×10 Eevee portrait, full-width composer and framed effect approvals.
- fix(verification): removed obsolete response-frame parsing and a stale default item-ordinal assertion while retaining response ownership, scrolling, CJK reflow and source-gutter checks.
- chore(release): advanced the package version to 0.1.43.
- fix(ci): required current-intelligence Defender scans of the exact Windows executable and archive before offline installation and package upload, enabled real-time/behavior/downloaded-file/PUA/archive/cloud protections only on disposable runners, refused detections/errors/changed inputs and retained scan hashes and engine/signature evidence.
- docs(windows): distinguished antivirus execution blocks from execution-policy/unknown-publisher warnings, documented safe protection-history diagnostics and retained the unresolved device-specific detection instead of claiming unsigned packages or a clean CI scan proved safety.
- docs(release): published v0.1.42 from `51730ec` after exact-source native41188757779 attempt1 and release41190449121, verified all eight public assets/seven checksum rows/five qualified native packages and preserved earlier releases.
- docs(verification): passed downloaded session/provider/OAuth/graphics journeys, completed interrupted installation acceptance through retained27 plus seven missing terminal cases and explicit uninstall/reinstall checks, and recorded actual core CI reductions separately from three-OS artifact-backed deep regressions.
- ci(smoke): separated five-platform push/PR core qualification from daily/manual protocol/tool/contract regressions, retained compact/wide file and session boundaries, and reused exact qualified native packages without rebuilding expanded jobs.
- feat(sessions)!: started ordinary `ev` launches with blank local work, added explicit `--continue`/`--resume [ID]` selection, changed `/new` and `/resume` into non-sending local navigation, waited for the exact old draft save before fresh work and refused silent missing/foreign/archived target substitution.
- fix(approvals)!: ended in-memory task/session approval on fresh work and saved-task switches while retaining session consent across request-state resets in the same local work.
- fix(ui): painted the complete TUI canvas and cleared overlay margins black, kept both text palettes readable and matched indexed/cell/Sixel sprite composition without changing terminal default colors or Kitty source alpha.
- fix(auth): honored callback-free account-login recommendations on WSL/SSH, drained bounded hidden redirect input promptly, added clear/paste recovery and retained safe stage/status diagnostics instead of hiding newer connection/save errors behind stale authentication outcomes.
- fix(sessions): kept fresh task creation bound to an existing party member after the first partner was released, and migrated retained-work terminal journeys to explicit continuation.
- fix(verification): migrated custom receipt, screenshot, MCP, motion, local-move, repository and warm-start acceptance launchers to explicit continuation, and used bounded semantic waits for controlled in-flight artifact review without weakening idle-console or no-replay guards.
- chore(release): advanced the package version to 0.1.42.

## 2026-10-30

- docs(release): published v0.1.41 from `ee36d8d` after native41041773990 attempt1 and release41046301959, verified all eight public assets and seven checksum rows against the five exact qualified package artifacts, and preserved earlier tags/releases.
- docs(verification): passed downloaded 0.1.41 Linux/WSL installation24/installed-terminal34, connection review2, review-hidden following2, terse todo6, automatic evolution2, live-file8 and five graphics modes on the exact public host bytes; retained local-build and native-CI evidence separately without live-provider claims.
- fix(ci): waited for the committed task save before re-proposing a cancelled source memory in native terminal acceptance, preserving Windows revision guards and the complete cancellation/adoption checks.
- chore(release): advanced the package version to 0.1.41.
- fix(forms): routed terse adopted todo labels through explicit request intent, then their phase and role words, kept negated and quoted labels out of fallback routing, and identified todo-driven evolution reasons.
- fix(ui): rendered refused native todo results as one readable `[!!] Todo init … refused` row with its reason instead of raw argument JSON, and dropped the first transcript segment's duplicate kind/owner/request header that repeated the response's own status rows.
- fix(streaming): resumed live following when output that arrived behind a review was never scrolled away from, so generated code no longer stops scrolling partway through file creation.
- fix(auth)!: saved connection credentials privately by default so logins survive restarts and `ev update`; session-only remains a Storage choice.
- fix(ui)!: stopped painting canvas and panel backgrounds; body text uses the terminal's foreground, borders/muted/accent colors remain, cell sprites leave transparent cells unpainted and Kitty sprites keep alpha.
- fix(sprites): used sampled alpha rather than fallback RGB equality for transparent quadrants, preserved opaque black/white pixels and odd-height padding, and verified decoded Kitty alpha without discarding it.
- docs(release): published v0.1.40 from `5917c1f` after native41022608110 and release41026266463 with all eight assets; the first tag attempt on `eeb22db` stopped before publishing because the version notes section was missing.
- fix(ui): drew the header and status rows on the canvas instead of a ragged surface band, framed the active transcript in the padded RESPONSE panel at roomy sizes, grouped consecutive same-request segments under one attribution with blank separators, moved item IDs behind `/verbose`, and sized the tool panel, party roster and empty task list to their content.
- fix(ui): hid the bare `none` record marker in the form picker, listed every form when the compact picker has room with a gap before the details, and removed a doubled space and unpadded titles from review and journey sheets.
- chore(release): advanced the package version to 0.1.40.
- docs(readme): reorganized the README around highlights, quick start, everyday controls and a nine-form table, folded advanced connection/automation/compatibility details into collapsible sections and corrected the auto-approve scope description.
- feat(ui): rendered provider tool calls as one-line `[..]`/`[ok]`/`[!!]` rows with name, path or exit code and a two-line output preview instead of raw JSON and `Command/Cwd/Status` dumps, and listed them in a side `TOOLS` panel below the partner card when the terminal has room; `/verbose` still shows every original observation inline.
- feat(approvals): added `/auto-approve-session`, a standing in-memory approval that survives task changes until `/auto-approve-off` or quitting Eevee, made Shift+A in a review use it, and labelled the header `AUTO-APPROVE · task` or `· session` so the scope is never ambiguous.
- fix(approvals): fitted command/permission reviews to their content, highlighted the exact command on its own row, merged directory and reason, and replaced protocol jargon with plain decision copy while keeping neutral Deny focus and Details.
- fix(forms): routed everyday requests (where/how questions, explanations, reported failures, slowness, security checks, PR/changes review, docs and commit messages, cleanup/performance, UI/popup/button/color/dependency changes) to the matching specialist, diagnosed reported failures before re-running them unless a run is explicitly requested, and kept "explain how to improve the UI" conversational.
- feat(forms): added a plain one-sentence description and example requests for every evolution in the picker, companion, evolution receipt and preview, and reworded evolution reasons around the user's request.

- docs(release): published v0.1.39 from `c60407e` after native40891725111 attempt1 and release40897387681, verified all eight public assets against the exact qualified packages and retained prior tags/releases without replacement.
- docs(verification): passed downloaded macOS arm64 installation24/installed-terminal34 and all18 changed UI journeys, including compact file scope, genuine within-line code updates, readable todo/raw inspection and automatic evolution, without paid/live provider calls or user installation changes.

## 2026-10-29

- fix(ui): replaced repeated structured todo argument cards with one readable request-owned progress projection, retained distinct refusals and original observations through verbose inspection, and removed raw item counters from ordinary response chrome.
- fix(forms): recognized English/Korean UI and tool improvements and compound inspection-plus-fix requests while preserving quoted-source, negation, manual appearance, adopted-step and explicit read-only policy boundaries.
- fix(streaming): flushed pending observed code through existing HTTP/WebSocket polling after short quiet bursts, bounded live snapshot cadence, and normalized only the already-redacted visible tail without artificial typing delays.
- fix(ui): docked file decisions immediately above the retained Request composer, separated muted code line numbers from the live edge, preserved independent review scrolling behind an existing transcript, and retained explicit choices, full Details inspection and contiguous scope exposure across resizing.
- docs(release): published v0.1.38 from `6794b50` after native40855031289 and release40859609274, verified all eight public assets against qualified packages and passed downloaded installation24/installed-terminal34 plus both-size contract journeys without replacing earlier releases.
- fix(verification): waited for the actual first inference POST before dismissing the nonmodal evolution notice in steering journeys, preventing fixture caret movement from invalidating Send's save barrier while retaining compact-response visibility checks.
- fix(verification): snapshotted nested item-sprite cache files by relative path during installation checks, preserving full cache byte/mtime comparisons instead of trying to hash the `items` directory as a file.
- fix(editor): closed the validated temporary file handle before removing it, allowing Windows external Request and form-profile edits to finish without weakening identity checks or recursively deleting editor-owned copies.
- fix(ci): compared every retained MCP uncertainty marker by file identity on Windows and waited for the initial committed storage state before opening connection setup, preserving all native qualification checks.
- fix(ci): compared the MCP smoke's uncertain-project marker by file identity so Windows verbatim paths match, ran the five contract drivers concurrently through `scripts/contract_smoke.py` with quiet-redraw key settling, and limited non-full targets to the compact 60×18 size.
- fix(usage): showed `usage unreported` instead of `≥0 tok` when no request has reported usage yet.
- docs(readme): added a 0.1.38 overview, rules/steering/usage highlights and safety notes, folded the compatibility notes and fixed missing spaces.
- fix(ci): made the approval-rule fixture use a platform-absolute executable path and accepted Windows `ConnectionAborted` as a retired WebSocket in the overflow test, so the Windows native job passes.
- feat(delegation): added reviewed lead-only concurrent read-only helpers through existing provider workers, bounded ordered results, executor-enforced source scope, linked prepared/submitted receipts, separate usage, work rows and parent-owned cancellation.
- feat(mcp): added separately reviewed project stdio registration/launch, explicit frozen unmanaged tool selection, reviewed or scoped-rule calls, bounded untrusted results, owned server-tree cancellation and persistent unknown-effect refusal of automatic grants.
- feat(profiles): added default-enabled visible neutral form behavior profiles, exact instruction-byte receipt accounting, reviewed external editing, project/current-form/one-Send controls, disabled recipe imports and explicit portable handoff selection without classifier or permission changes.
- feat(moves): grouped deterministic typed variants into reviewed parameterized moves, added explicit slot fill/substituted-text review, expanded the library to 32 with four assigned quick moves and retained literal TM1 imports alongside parameter-bearing TM2.
- fix(steering): bound choice keys and queued Sends to task/partner/generation, retained original whitespace/caret on return, preserved newer drafts and labelled boundary append without claiming unproven model delivery.
- fix(contracts): preserved selected-source receipt/reference/comparison decoding around profile policy, completed structured delegated result envelopes, froze reviewed parameter substitutions through ordinary move preparation and kept cancelled native helpers' transport uncertainty separate from local effects.
- fix(build): included the Fluent move/help resources required to generate the new library and parameter review message variants in clean native builds.
- chore(release): advanced the package version to 0.1.38 and added the contract capability journeys to all five native qualification rows.
- feat(providers): let Enter during the lead's native run steer it (appended at the next tool-result boundary and recorded as `Steer #N` in the receipt, or returned to the composer if never sent) or queue the next Send, which is prepared only after a completed run; added `/queue-cancel`.
- feat(approvals): added project approval rules: `/rule-allow` or `/rule-deny` on the lead's direct command (pinned executable, token-exact argv prefix, cwd prefix) or file create/edit (exact path or glob) answers later matching requests with an `Allowed/Denied by rule #N` notice, `/rules` lists, disables and revokes them, and deletes, renames, shells, selected commits, other partners and unknown effects always stay reviewed.
- feat(store): kept task-workflow fields from newer writers and wrote them back unchanged unless declared critical in `workflows.critical` (`/todo-eager off` marks `progress.eager_off`), and saved a `VACUUM INTO` copy of an older-schema database in `<data dir>-backups/` (newest three) before migrating it (skipped only while a hot journal awaits recovery).
- feat(usage): added a status-row meter of this launch's provider-reported tokens with a labelled local cost estimate (`Launch 48.2k tok · est. $0.31`, live `Req` count while running), a `/usage` panel with request/task/launch, per-partner and per-model breakdowns, `/usage-meter`, a non-blocking `/usage-budget` notice, user price rows in `<data dir>/usage.toml` reloaded by `/prices`, and real counters on the party board instead of a fixed "unknown".
- feat(providers): resent a native HTTP model round automatically, at most three times with the same body and a visible cancellable wait, only when the provider refused it before processing (connection refused, HTTP 429/503/529, `Retry-After` up to 60 s); added `--retry off|safe` (default safe) and listed every retry in the completion message.
- test(smoke): added a rate-limited-then-accepted journey to `native_connection_smoke.py` and stopped its flavor scan from matching the product name inside host tool declarations.

## 2026-10-28

- feat(game): added the bag, Potions, one-shot Berries, repetition-proposed moves, hash-pinned item sprites and static item notices.
- refactor(ui): separated layout, chrome and workspace rendering from `ui.rs`.
- chore(release): advanced the package version to 0.1.37.
- feat(ui): flashed newly received file lines with a writing-edge caret and live line count while files stream, hid response worker/transport origin lines outside `/verbose`, collapsed `default/default` in the header and cleaned storage labels.
- chore(release): advanced the package version to 0.1.36 instead of replacing the unpublished v0.1.35 tag.
- fix(journey): updated every route's `/journey` todo disclosure to automatic adoption in Auto and `/todo-adopt` when Pinned.
- feat(ui): separated footer key hints with ` | ` so the `/` Commands key never sits beside a separator, and added a lint test.
- feat(ui): listed only everyday commands for an empty palette query (Ctrl+K shows all), moved repeated disclaimers behind `/verbose`, named Auto/Pinned form mode with an `a` toggle in `/forms`, showed the todo focus line in compact layouts, opened the full provider list on a first-run Send, and added a game-terms map to help.
- fix(suggestions): stopped suggesting Jolteon for pre-existing dirty files until Eevee observes an actual source change or a run exists.
- feat(ui): marked an unconnected route in the header (`(not connected)`/`(setup)`), removed stray status spacing, gave `/todo` its own panel with mode-aware keys and a plain "No todo yet" state, listed everyday commands first in the palette, hid the advisory form strip in automatic mode, and added `/todo` and `/evolution-preview` to help.
- chore(release): advanced the package version to 0.1.35.
- feat(evolution)!: enabled the native phased-todo prelude by default so todo-driven evolution needs no setup; `/todo-eager off` now persists a task-level opt-out that earlier strict readers refuse.
- feat(evolution): adopted provider todo updates automatically in automatic form mode, steered the next Send's evolution from the current (active or next pending) todo step for ambiguous and unclassified requests, applied user-authored todo edits immediately, and showed the step and predicted form in the companion card.
- fix(evolution): stopped Korean descriptive verb forms (`구현됐나`, `뽑는 기능`, `추가된`) from requesting mutation, classified checks of existing features/implementations as Verification, and kept a repair of a diagnosed object (`Investigate the crash and fix it`) as an Implement-capable Diagnosis instead of read-only Plan.
- fix(providers): admitted an exactly accepted same-task handoff after request-only saves when every portable fact still matched, kept changed/foreign handoffs fail-closed with a `/handoff-clear` recovery hint, and excluded tool selections reviewed for another adapter/task/partner instead of blocking every later request after a switch.
- feat(ui): painted the selected `[choice]` in review/confirmation controls as a highlighted button, highlighted the focused provider question/permission option, and kept the focused answer option scrolled into view at 60×18.
- fix(providers): stopped provider switching from retaining synthetic stale task handoffs, preserved exact imported-document admission, and prevented blocked previews from producing secondary empty-JSON errors or retaining staged outgoing receipts.
- fix(auth): preserved saved-account grant/JWT expiry and private-source read diagnostics through recovery setup and Account Advanced settings without renewing, persisting or replaying credentials.
- feat(sdk)!: advanced the complete SDK bridge to11 for structured progress events and refused older mixed components before dispatch.
- fix(sdk): admitted taskless empty model inspection while retaining positive task ownership and frozen-root requirements for every actual prompt.
- fix(forms): excluded negated `without` tails from writing intent while preserving positive leading requests and later independent clauses.
- fix(codex): finalized complete plan-snapshot text through the existing redactor without marking progress complete or weakening ordinary message credential-tail protection.
- docs(readme): replaced the text-only reconstructed screenshot with a direct Ghostty window capture showing native Eevee pixels, and recorded separate third-party-artwork provenance and rights limits.
- fix(verification): removed the context-only send wrapper that forced idle settling inside inherited active-request paths, retaining exact protocol/response/lease settlement checks.
- fix(verification): waited for the rendered Request return after durable source attachment, preventing a stale-drawer Escape from opening draft discard without weakening confirmation guards.
- feat(providers): added explicit native transport selection and Run-owned Responses WebSocket continuations with frozen first-frame receipts, actual incremental tool results and no retry, fallback or cross-request private context.
- feat(ux): retained request-owned terminal outcomes and truthful public-context admission after later requests, and represented zero-output outcomes as explicitly local cards.
- fix(agents): classified real external process pipe loss, EOF and unexpected exit as transport diagnostics without exposing raw process text or replaying requests.
- fix(providers): admitted sparse ordered streamed output indices while retaining duplicate, lifecycle, response-identity and final-snapshot consistency checks.
- docs(release): published v0.1.33 from `3c2db8f` after Check/all-five-native qualification, verified all eight public assets/five exact qualified archives and passed24 downloaded installation groups including34 installed native terminal scenarios.
- docs(verification): passed20 actual WebSocket journeys,20 external-disconnect journeys and four native/Codex retained-outcome journeys at both terminal sizes, preserving exact receipts, original status/context, future drafts/carets and no-replay boundaries.
- fix(providers): applied ambient TLS-root refusal only to secure WebSocket destinations, preserving proxy/endpoint/secure-trust guards while admitting permitted cleartext loopback sockets under Linux runner TLS settings.
- fix(verification): used explicit active-input capture for held Windows conversation requests and released the fixture-owned HTTP gate after failure, preserving exact dispatch/partial/draft/caret/outcome predicates and idle defaults elsewhere.
- docs(verification): qualified the corrected0.1.34 candidate with1,841 Rust tests,20 TLS-environment WebSocket journeys,20 disconnect journeys, four retained-outcome cases,24 full native journeys,38 effort requests,16 progress rows and66 distinct route/model/geometry identities, retaining separate composed account limits.
- fix(verification): preserved bounded HTTP fixture byte positions across interrupted socket system calls, retaining exact round-limit refusal and effect assertions without replaying provider requests or changing production behavior.
- docs(release): published v0.1.34 from `4faced3` after same-attempt Check/all-five-native40579811277, with release40583845470/public425985427; verified all eight public digests/seven checksum rows/five qualified archive byte identities and15 package-member reference exclusions, then passed complete downloaded installation24/installed-native34/full-native24/WebSocket20/disconnect20 on exact public host SHA256 `b7735d710bd9b810d342b6349a188cb7046c3b9229c26bd605b725710e15eb2e`, updated released-state docs and removed owned verifier/worktree scaffolding without changing earlier release assets or user files.

## 2026-10-27

- feat(workflow): unified route/model request navigation through one declarative capability table and `/journey`, keeping unsupported steps visible without fabricating acknowledgment, usage or authority.
- feat(reasoning): added explicit request-local automatic effort resolution, preview/receipt reasons, strict typed persistence and prose-only highest-effort override while retaining fixed selections.
- feat(progress): normalized native/Codex/ACP/SDK step claims into bounded revisioned task progress, required explicit adoption and used only adopted active labels for ambiguous automatic-form follow-ups.
- fix(tools): gave native todo success/refusal replies the existing metadata-only outcome envelope so structured progress could continue into real source tools without weakening result validation.
- fix(models): retained unadvertised configured/custom IDs without injecting fake catalogue rows, so unknown model capabilities remained unknown through the common model/effort flow.
- chore(history): reconciled rewritten public tags and32 release targets, restored a verified backup, and verified all256 preserved public assets against their original SHA256 digests and checksum manifests.
- fix(git): passed cwd-relative plumbing paths to Git while retaining canonical filesystem identities, repairing Windows extended-length-path selected-commit preparation.
- fix(verification): synchronized active context-tool dispatch with actual protocol/response settlement rather than requiring an idle Connecting spinner, without increasing timeouts or skipping coverage.
- docs(license): named the project copyright holder in LICENSE and NOTICE.
- chore(history): rewrote local history and tags to remove external-reference traces and remapped recorded commit IDs.
- feat(context): added explicitly reviewed bounded PNG/JPEG attachments on qualified native Responses routes, exact original-byte transport, visible selected-image state, honest image accounting and quota-owned retention/removal/purge without replay.
- feat(git): added user-authored selected whole-file local commits through the existing neutral one-shot approval, exclusive project writer and owned runner, preserving unselected work and recording actual commit/ref/index or partial/unknown outcomes without treating commits as verification.
- fix(git): required stable Git2.x>=2.36 before repository/index inspection, reused contained native-handle reads, refused unsafe writable reflog aliases and left HEAD/ref transaction locks to Git while retaining exact final source/configuration/identity checks.
- fix(process): corrected clean Windows environment block termination so every frozen Unicode identity/configuration variable reached the child without inherited configuration.
- fix(approvals): fitted selected-commit controls to the actual padded compact viewport and invalidated hidden/resized image/commit exposure without disturbing unrelated source/optimizer work.
- docs(storage): recorded SQL20 screenshot migration, exact retained-image full-directory snapshot/restore and genuine public0.1.32 refusal without database mutation, while retaining unreleased source0.1.33 and separate live-model/native-platform limits.
- feat(search): added bounded cancellable project-private literal retrieval of retained task facts, approved notes, provider journals and run summaries, with archived filtering, truthful time/coverage and freshly validated original-evidence inspection.
- feat(party): added paged task/form contribution drill-down from partner summaries and route context, retaining immutable producer attribution across rename/release/purge and guarded cross-task navigation; removed unsupported route-visit production inference.
- feat(drafts): added bounded durable per-task/partner unsent Request parking, exact acknowledged composer clearing, neutral replacement/discard reviews and storage-only recovery without scheduling or replay.
- feat(editor): added separately reviewed external Request editing with literal executable/argv configuration, private identity-checked in-place temporary files, existing terminal lending and exact UTF-8/CRLF candidate import without sending.
- feat(navigation): added bounded durable named landmarks on existing provider-journal identities with rename/remove, Unicode-position jumps and unavailable-target handling rather than transcript reconstruction.
- fix(approvals): revoked parked-draft replacement/discard review when navigation or another surface obscured its scope, and prevented hidden rendering from accumulating consent.
- fix(drafts): allowed explicit text-only tray actions during owned provider work and restored retained Requests through exact text/caret review even when the composer was suspended.
- fix(editor): bound review after its own navigation save and reused native foreground process/job ownership so editor Ctrl+C could not terminate Eevee.
- fix(tasks): suspended the restored Request before presenting the post-archive task picker, preventing picker keys from submitting an unsent draft.
- fix(navigation): ignored repeated landmark-removal keys so a held key could not delete successive labels.
- docs(storage): recorded genuine0.1.32 refusal of the new parked-draft/landmark states without database mutation despite unchanged SQL19, and required complete data-directory backups rather than same-schema downgrade assumptions.
- chore(version): advanced unreleased source to0.1.33 without publishing a tag or release.

## 2026-10-26

- fix(files): restored case- and Unicode-normalization alias refusal on macOS and Windows for large write scopes by deriving comparison candidates from resolved directory identities and equal folded prefixes that are spelled differently, not only from equal or prefix paths.
- test(execution): made the approval command-summary test use a platform-absolute program path so it also holds on Windows.
- feat(ui): removed multilingual display support, Korean catalogs, `--language`, `EV_LANGUAGE` selection and runtime Fluent processing; compiled English messages directly while preserving Unicode input, source text and natural-language requests.
- fix(ux): made the empty home lead with request input instead of criteria/form setup, kept the auto-approve stop command visible at minimum width, and stopped unrelated command arguments from advertising partner selection.
- fix(navigation): prevented an empty provider search from opening actions for a hidden route through arrow or Tab navigation while retaining the unsent draft and caret.
- fix(approvals): returned neutral command-review decisions to the request instead of a stranded execution inspector and showed task-wide approval shortcuts only for eligible agent-owned command reviews.
- fix(navigation): restored the neutral cancel-and-wait review when changing the front local command owner's form, without bypassing provider ownership, parked commands, pending saves or unknown outcomes.
- fix(ux): reserved visible completed-response content before optional compact advisory rows, exposed artifact-review paging, and aligned file-limit disclosures with the existing 1024-file/4-MiB bounds.
- ci(verification): exposed bounded native Rust failure details through escaped check annotations while preserving the original failing exit status and all-platform qualification.
- refactor(verification): removed duplicate translation journeys from smoke drivers while retaining compact/wide Unicode-content, provider-protocol, consent and all-five-native release gates.
- feat(approvals): added `/auto-approve` / `/auto-approve-off` and Shift+A in an engaged file or command review to approve the lead partner's file changes and agent commands for the rest of the current task without per-item reviews; the header shows `AUTO-APPROVE`, each auto-approved item is announced, questions and other partners still ask, and task change or restart clears it.
- feat(files): raised controlled file limits from 32 files/64 KiB to 1024 files/4 MiB per file, native tool loops from 128 to 1024 calls (64 per round) and per-request bodies from 1 MiB to 8 MiB, and reviewed edits of existing files as the changed region with context instead of the full old and new contents.
- fix(files): revalidated unchanged frozen targets by file identity/size/time stamps and compared only possibly aliasing path pairs, so large write scopes no longer slow quadratically per operation.
- fix(forms): gave ordinary unclassified requests (for example `make a snake game in python`, `implement dark mode`, `다크모드 구현해줘`, `README에 설치 방법 써줘`) the Implement tool set like other coding agents instead of silently staying read-only, so the model can create and edit project files after exact approval; explicit Plan/Review, read-only wording and ongoing planning conversations still restrict it.
- fix(forms): treated elliptical follow-ups such as `fix it`, `do it`, `고쳐줘`, `수정해줘`, `그렇게 해줘` as implementation requests carrying the completed plan/diagnosis turn.
- feat(execution): showed only the exact command, source-coverage caveat and a readable expiry in command approvals by default; request/run IDs, executable hashes/identity, raw timestamps, quotas and enforcement prose moved behind `d`, which toggles without changing the neutral choice.
- fix(execution): wrapped long approval commands at word boundaries over up to four summary rows (using the choices row when it fits on one line and the optional editing/hint row) instead of clipping them to one row at 60 columns, while keeping every effect disclosure visible.
- feat(execution): opened agent-requested command approvals automatically for the current owner, like file reviews, instead of waiting for `/approvals`; arriving typing still cannot answer and Enter only engages the review.
- fix(execution): showed approved commands as a readable shell-quoted argv line (for example `cargo test`) without repeating the separately disclosed executable path, so narrow terminals keep the arguments visible.
- fix(i18n): localized the command approval queue position, directory, executable and editing-owner lines.
- fix(providers): advanced live file-generation previews at most once per ~33 ms frame whenever new bytes arrive, so unfinished lines keep moving instead of jumping only at newlines or 256-byte steps.
- fix(providers): requested `eager_input_streaming` for Anthropic Messages tools so file contents stream as they are generated instead of arriving in one buffered burst; the owned tool schema still validates the completed input.
- fix(providers): accepted OpenAI-compatible Chat Completions tool-call variants (omitted `index`/`type`, null or empty optional fields, repeated whole names, missing call IDs) so file creation, edits and build commands assemble the same exact calls across compatible services, while present non-function types and legacy `function_call` still refuse.
- fix(providers): echoed request-local `reasoning_content` and per-call `extra_content` (for example Gemini thought signatures) in Chat Completions tool continuations, as DeepSeek/Kimi thinking and Gemini OpenAI-compatible endpoints require; neither is retained in conversation history.
- fix(providers): accepted native Gemini finishing candidates without `parts` and argumentless `functionCall` objects instead of failing the whole response.

## 2026-10-25

- feat(moves): added MV09 exact semantic old/new review, source-bound party copying and explicit same-name replacement/relearning while preserving immutable usage attribution and independent taught copies.
- feat(held): added PK08 deliberate exact-reference renewal with post-navigation revision binding, transactional old-target CAS, control-safe retained-content disclosure and no automatic pinning or frozen-request changes.
- feat(party): added PT12 mapped-party move/held/route/draft/writer readiness with separate staging eligibility, truthful cached submission advice and scoped read-only inspection without discovery or portable local metadata.
- docs(storage): documented genuine0.1.31 refusal of the tested new same-name-history/stale-memory states despite unchanged SQL19 and portable shapes, preserving full-directory backup and conservative rollback requirements.
- fix(party): stopped settled terminal native outcome uncertainty from impersonating owned work in formation staging and mapped-owner readiness, while retaining frozen CLI/tool-effect/journal and local-execution safety gates.
- fix(party): made mapped move-inspector arrows scroll within the frozen owner instead of swallowing advertised navigation, retaining bounded paging and preventing partner retargeting.
- test(eevee): verified12 new Wave5 journeys, four legacy TM journeys, three six-partner boundaries and1,675 Rust tests with strict Clippy/release build, without expanding the default CI matrix.
- chore(build): preserved complete Wave5 success/failure evidence and the runnable final binary outside target, then removed4.1G of regenerated verification output and confirmed the preserved executable still ran.
- chore(build): archived verified v0.1.31 release/failure evidence and the genuine public binary outside target, then removed67G of accumulated generated output before authorized Wave5 work.
- docs(release): published v0.1.31 from `06ebff7` after same-attempt Check/all-five-native qualification and exact immutable-artifact promotion without replacing0.1.30 assets.
- docs(verification): verified all eight public assets, seven checksums, five qualified archive identities,24 installation groups,34 installed terminal scenarios/56 zero-output idle windows and11 actual coding/recovery/wave reports.
- docs(plan): authorized target cleanup after the completed release and complete Wave5 semantic move/TM review, deliberate held-reference renewal and formation-readiness implementation without automatic later publication or paid/live calls.
- fix(acp): sampled one monotonic time for terminal expiry/cancellation and replaced platform-origin-dependent backdating with deterministic forward-clock boundary coverage, retaining the15-minute lifetime and30-second unsettled-cancellation grace.
- fix(terminal): stopped invisible record-cache invalidation and unchanged record replies from repainting the idle home; reported actual pairing changes separately from restoration readiness and preserved visible habit, activity, held-item and inspector updates.
- docs(storage): distinguished compatible0.1.30 plan reading from incompatible0.1.29 strict-field refusal and conservative build-derived lifecycle rollback admission.

## 2026-10-24

- fix(release): included all six bilingual build-time feature catalogs omitted from the first committed candidate and required new exact-source native qualification instead of promoting its failed build.
- feat(search): added RX03 bounded Rust expression-pattern search with exact source digests, capture ranges, snapshot-bound paging and explicit incomplete results, without semantic binding or rewriting.
- fix(search): preserved every structural status in the shared native/controlled-Codex outcome envelope with truthful project-relative directory scope and explanatory messages, including invalid patterns, unsupported languages and incomplete metadata, without relaxing native admission or source/privacy/paging/cache bounds.
- perf(tools): added TC04 request-private Read/Structural observation reuse with fresh source/policy fingerprints and honest cost labels; left List uncached and retained Git process/thread work without claiming speedups.
- feat(plans): added TC02 bounded typed DAG staging, up to three independent Read/List operations and serialized individually approved commands through the existing runner.
- feat(recovery): added TC05 bounded durable tool-plan history and reviewed fresh-input resume without replaying confirmed commands; blocked recovery on unknown effects and refused full history without eviction.
- feat(impact): added D01 offline conservative syntax-name reverse impact and inert targeted verification proposals, with broader workspace Cargo checks for unmapped/shared paths and explicit ignored-test commands.
- feat(evidence): added PK07 evidence-derived failure/pass/failure, source and support views with current spool-availability identity and a reviewed evidence-only Umbreon relay that granted no execution authority.
- fix(agents): routed ordinary create/edit/build/run/test intent to Implement while preserving explicit Plan/Review, readonly, quoted-source and negation boundaries; exposed reviewed model-callable command execution across supported native, controlled Codex, SDK and ACP routes.
- fix(sdk): separated real-MCP command transport from discovery, ordered submitted/tool-result receipts and kept uncertain post-write reconciliation pessimistic until verified finish.
- fix(sdk): removed ephemeral approval-order allocation from launch identity so unchanged previews revalidated while runtime/package/config/auth/project changes still refused.
- fix(safety): repaired source-freshness bypass, early writer release, continuation after unknown effects and read-plan quit ownership without relaxing exact approval or replaying confirmed commands.
- fix(plans): classified durable explicitly undispatched command refusals as failed/no-effect rather than lost-response unknown while retaining fail-stop recovery for genuinely interrupted ownership.
- fix(consent): allowed global `/deny` to resolve only the current lead's exact pending owned host-command callback through the existing denial authority, without releasing its provider writer or enabling unrelated work.
- fix(moves): recorded ordinary command evidence under its actual producer form, including Vaporeon and Flareon, separately from selectable form-specific definitions; removed the resulting critical-store quit blocker without bypassing storage or exit review.
- fix(runner): preserved reviewed argv0 while launching the frozen canonical image, restoring cargo/rustup multicall dispatch without PATH re-resolution or relaxed image/source/approval checks.
- fix(ux): deferred learned-move offers for active editors, exposed plan refusal reasons before long graphs and separated trusted detail lines without allowing untrusted control text to impersonate scope.
- fix(evidence): labelled plan call totals as recorded observations that could omit lost-response work rather than claiming an exact post-crash execution count.
- chore(verification): passed exact-source Check and all five native CI jobs for the Wave1–2 additions after repairing Windows lock handling, without publishing or replacing release assets.
- fix(recovery): read complete writer-lock bytes through the owning handle and used SQLite durability/close plus portable directory sync instead of a read-only Windows flush.
- test(windows): exercised native pinned-ancestor sharing denial while retaining POSIX exchange/staleness, changed-leaf and destination-collision coverage.
- feat(recovery): added complete offline format1 snapshots, read-only member verification and fresh-directory restore with private-data disclosure, unchanged source/backup bytes, current-reader admission and no replay.
- feat(evolution): added local pre-send appearance/operation/policy inspection using Submit's resolver while preserving exact drafts and recomputing on send.
- feat(tools): added reviewed exact regular-file deletion and same-project no-overwrite rename through the existing native/controlled Codex executor.
- feat(tools): replaced single-pair edit arguments with one full-digest-bound set of up to thirty-two original-snapshot literal replacements and one final-file approval.
- feat(review): disclosed Rust baseline/proposed syntax outcomes before writing without compiling, repairing, formatting or claiming verification.
- fix(verification): distinguished automatic arrival from selected consent, handled null cancellation and awaited rendered provider settlement before changing policy in focused mutation journeys.
- docs(plan): archived all seven accepted Wave1–2 specifications, retained thirty unfinished tasks and kept later waves and publication separately authorized.
- docs(plan): assigned all thirty-seven tasks to dependency-aware delivery waves and recorded authorization to implement the seven Wave1–2 contracts without starting later waves.
- docs(roadmap): added six evidence-linked reference adaptations with explicit consent boundaries and non-goals, deduplicated existing work and reconciled the thirty-seven-task backlog.
- chore(release): published v0.1.29 from exact-source Check/all-five-native qualification and verified all public assets, qualified package identities, installed lifecycle, genuine prior-version migration and actual runtime behavior.
- fix(verification): included the pinned local dependency in disposable upgrade and terminal-probe packages, then completed installed terminal and uninstall/reinstall acceptance without replacing public release assets.
- docs(roadmap): specified seven additional product capabilities and six Eevee-specific extensions after release, preserving the existing eighteen tasks and recording priorities, dependencies, bounded acceptance and non-goals.
- perf(ci): reduced repeated native runtime journeys from236 to100 with explicit shared/OS/architecture profiles, bounded two-driver concurrency and measured coverage reports while retaining all five native unit/build/install gates.
- perf(verification): stopped detail paging at its actual end and removed duplicate optimizer idle settling without weakening consent or outcome assertions.
- fix(verification): waited for rendered editor and pending-review ownership before selecting provider/catalog actions in concurrent native journeys.
- fix(artifacts): bound page/search/location cursors and late responses to their exact inspected handle and view, preserved selection across new captures and rendered purge consent from its frozen identity.
- fix(providers): kept goal-only Codex answers visible without adding empty user-history turns that blocked ordinary implementation follow-ups.
- fix(providers): preserved first-request capability and explicit read-only policy when the initial save assigned the current task its durable identity.
- fix(ci): kept early-failure evidence uploads scoped and explicitly released artifact-fixture writer locks before reopening.
- fix(terminal): invalidated uncovered neutral wide-character cells and shifted old glyph footprints without full-frame repainting, with the pinned Ratatui core patch and upstream license retained locally.
- feat(context): implemented T01C restart-safe dispatched-request receipts with source-only purge and preserved exact local counts.
- feat(context): implemented T02A/T02B reviewed budgeted ranking, syntax-aware ranges and honest text fallback with source-change dispatch refusal.
- feat(context): implemented T03A/T03B capture-identity citations across entry points and offline revision/token/assembly caches with source/configuration invalidation.
- feat(context): connected checked source-capture adoption to ordinary memory approval and explicit selection, preserved exact CRLF bytes and reserved mandatory note budget without duplicate instruction text.
- fix(context): retained exact covered-capture citation ranges and normalized real compact-ledger/handoff digest representations without conflating source identities.
- feat(context): implemented T04 deterministic evidence-linked compaction with retained failures, changed-source warnings and neutral cancellation.
- feat(tools): implemented TC01A/TC01B reviewed local trusted metadata search and adapter-scoped versioned schema exposure through existing host execution.
- feat(tools): implemented TC03A/TC03B immutable owned artifacts with exact paging, literal search, failure locations and provider retrieval through the same store writer.
- fix(providers): preserved public controlled-implementation conversation across fresh threads, honored explicit fresh-conversation requests and retained attributed responses through model changes.
- fix(sources): separated bounded observational reads from 64-KiB mutation eligibility and added recoverable directory-scoped discovery.
- fix(storage): ordered in-process read-only admission snapshots and writer commands before SQLite locks without widening foreign-contention timeouts or adding retries.
- fix(verification): separated animated asynchronous terminal actions from semantic completion and replaced thousands of no-op deletion keys with an exact input-size bound.
- fix(context): revalidated current exclusions for historical compaction and refreshed committed failed-run evidence instead of treating pending or failed history hydration as empty.
- fix(receipts): reserved bounded receipt capacity before provider admission and invalidated in-memory source views after committed artifact purges.
- fix(tools): scoped trusted catalog revocation to its own provider rather than unrelated connection failures.
- fix(privacy): limited provider artifact and historical-run metadata to numeric ownership, kept preparation/approval material local and retained full attribution in local evidence.
- fix(context): persisted large assembly manifests as bounded explicit metadata instead of silently dropping them at the cache-key limit.
- fix(context): reused exact intra-assembly token counts after budget rejection without duplicate revision writes, source-identity conflation or inflated persisted-cache hit counts.
- fix(ux): prioritized current optimizer overflow and preview-versus-applied state at minimum terminal size while retaining complete scrollable metrics.
- fix(artifacts): migrated the owned-run SQL reservation ceiling to 16 MiB and prioritized compact retained content while keeping full identity and purge scope inspectable.
- fix(ux): made busy receipt recovery reachable and separated command diagnostics under `/run-details` from the generic artifact inspector.
- fix(consent): rejected hidden affirmative execution choices for cancellation, navigation, purge and unknown-outcome exit until their current scope was visible.
- fix(planning): recognized short implementation requests after planning and carried bounded completed public plan context into fresh implementation without transferring opaque provider permissions.
- fix(providers): stopped implicit CLI credential import, distinguished missing/access-denied/unsafe authentication sources and accepted private Windows provider credentials with trusted elevated ownership and optional UTF-8 BOM.
- fix(tools): clarified host-executed project discovery, nested creation and saved edits independently of provider-shell read-only policy.
- test(platform): added real bilingual terminal file workflow gates on every native target, including ordinary planning followed by implementation and actual saved file bytes.
- test(context): passed all ten selected contracts through bilingual compact/wide terminal journeys, exact outgoing packets, real three-entry citations, persisted local cache, failed-check compaction and immutable artifact paging/search.
- fix(platform): corrected platform-native ledger fixtures and Linux-only path borrows, preserved Windows mutation limits independently of observation, and expanded the native qualification deadline without dropping acceptance steps.
- fix(verification): isolated native acceptance evidence from compiler-cache restoration and matched canonical project directories by filesystem identity without weakening owned-activity or trusted-catalog checks.
- fix(verification): made exact-source catalog fixtures byte-stable across native platforms and collected all independent tool failures while preserving a failing release gate.
- test(windows): paired active native console cells and wide-glyph attributes with VT captures to diagnose compact Korean redraw corruption without replacing visible assertions.
- docs(tasks): archived all ten accepted specifications and reconciled18 remaining tasks while keeping exact-source native qualification and publication separate.
- docs(release): recorded immutable v0.1.28 publication from `e18f65b`, verified all public asset digests and archives, and passed downloaded installation24/terminal34/workbench35 plus bilingual planning, project creation and evolution journeys.
- test(providers): preserved operating-system runtime variables in the isolated metadata diagnostic subprocess and reported child failures before fixture-thread failures.
- test(workbench): removed the obsolete forced-Espeon initialization expectation and exercised explicit HTTP 503 diagnostic recovery with scrollable compact details; all 35 real workbench groups passed without changing the qualified executable.

## 2026-10-23

- fix(init): prepared actual reviewed project-guide creation without installing a persistent read-only policy or changing selected paths and appearance.
- fix(providers): opened the local model picker for missing native model configuration while retaining exact requests and requiring a deliberate new send.
- feat(providers): supported 32 distinct reviewed files and bounded multi-round scaffolding with 128 tool calls, 129 HTTP rounds and 64 MiB cumulative request bodies while preserving 64 KiB files and 1 MiB individual bodies.
- fix(ux): opened actual file content directly from permission arrival and displayed operation-based capability status independently of companion appearance.
- fix(planning): recognized ordinary project/app planning and retained the nonwriting conversation on ambiguous follow-ups without requiring initialization or separate goal setup.
- feat(evolution): polished the localized nonmodal transition receipt with destination emphasis, compact edge placement and preserved input and permission priority.
- feat(lifecycle): added reviewed TUI updates and compatible offline retained-package rollback with full-scope consent, exact installation ownership, saved-task restart and read-only strict-format validation.
- test(lifecycle): passed four bilingual compact/wide runtime journeys and 24 acceptance groups, including checksum preservation, compatible cross-version rollback and byte-identical actual v0.1.21/v0.1.26 refusal followed by current-reader resume.
- feat(context): compared exact immutable same-turn full-request receipts after committed selection changes without dispatch, retained drafts and invalidated nonselection changes.
- fix(context): separated local-only receipt preparation from dispatch leases and refused Run capability for local previews across all adapters.
- test(workbench): passed 1,435 Rust tests/two ignored, strict source checks, direct native/controlled planning, bilingual project creation, exact local context comparison, reviewed lifecycle and final popup/motion journeys; kept live model conformance unclaimed.
- docs(tasks): archived P04A, P04B and T01B after actual acceptance and reconciled 28 remaining tasks.
- feat(providers): added provider-scoped actionable diagnostics for executable/version, authentication, access, policy, quota and transport failures without retaining private response/login output or replaying requests.
- feat(preferences)!: persisted compact/comfortable text density through the existing global preference writer while preserving CJK editing, consent facts and independent provider/motion choices; retained Schema 18 but required a complete backup because v0.1.26 refused Comfortable's strict JSON extension.
- feat(workflows): added reviewed schema-1 workflow authoring from user steps and actual retained passing commands through the existing store worker and create-only publisher, with inert cross-project plans and fresh effect approvals.
- fix(ux): prioritized current observed connection failures over older setup/auth success notices while preserving explicit recovery, method/editor feedback and exact drafts.
- test(platform): passed 1,392 Rust tests/two ignored, strict source checks, SDK44, final bilingual compact/wide diagnostics/density/workflow acceptance, genuine v0.1.26 refusal/resume and all ten native protocol variants/176 groups.
- docs(tasks): archived A08, UX04A and S04 after actual acceptance, retained 74 completed detailed specifications and reconciled 31 remaining tasks with validated dependencies and links without publishing a new release.

- fix(providers): decoupled native OpenAI account model defaults from external CLI configuration so unrelated unsafe or malformed files no longer blocked request preparation.
- fix(ux): exposed complete scrollable blockers and direct localized connection setup while retaining frozen requests, future drafts and explicit cancellation without automatic resend.
- test(providers): verified twelve bilingual compact/wide account-preparation and direct-recovery journeys/36 groups without dispatching inference, altering provider files or bypassing unsafe selected credentials.
- docs(release): published immutable v0.1.26 from qualified source `f6ed478` and verified eight public digests, seven checksum records, source installers and all five exact native archive identities.
- test(release): passed downloaded account recovery36, file126, native176, providerUX20 and cooperation24 groups plus installation24/34 installed-native scenarios, with byte-identical reinstalled/public executables.

- fix(forms): separated project coding capability from automatic/manual evolution, preserved explicit readonly policy across form/formation changes and retained same-policy conversation through cosmetic transitions.
- fix(context): supplied a bounded frozen current-folder filename observation across native, Codex, SDK and ACP requests without attaching source bodies or granting writes.
- fix(permissions): automatically presented required file, generic tool and prepared external-policy reviews with neutral arrival, localized controls and explicit one-shot consent.
- test(forms): passed all 72 nine-form bilingual/both-size coding journeys/576 groups and 24 ACP prepared/generic/file-permission journeys/72 groups with actual request context, denial and approved filesystem effects.
- docs(readme): replaced long onboarding prose with a compact project overview, daily-control and feature tables, visible safety guidance and optional advanced setup sections.
- docs(release): published immutable v0.1.25 from exact qualified source `8dabe90` and verified eight public digests, seven manifest entries, both source installers and all five native archive identities.
- test(release): passed downloaded nine-form576, ACP72, file126, native176, providerUX20, cooperation24 and bilingual evolution checks, plus installation24/34 installed-native scenarios and reinstalled/public byte identity.

- docs(release): published v0.1.24 from exact source `0f15d61` after unchanged Check/all-five-native qualification and immutable promotion; verified all eight public digests, seven manifest entries, source installers and exact qualified native archives.
- test(release): verified downloaded v0.1.24 permission/48, file workflows/126, native protocols/176, provider UX/20 and bilingual automatic evolution; passed all 24 installation groups/34 installed-native scenarios and matched reinstalled/public executable bytes.

- fix(files): routed explicit quoted filename changes and handoff-file creation through mutation tools after automatic read-only work while preserving explicit Plan/Review and literal-source boundaries.
- fix(approvals): made file decisions selectable in automatic popups on every safe home pane and kept long exact scope scrollable with fixed controls instead of permanently disabling compact approval.
- test(files): reproduced both missing-tool routes and the compact nested-path dead end in v0.1.23, then passed eight bilingual/both-size read/create/edit/handoff journeys with exact one-shot decisions and filesystem effects.

- docs(release): published v0.1.23 from exact source `48a578a` after Check/all-five-native qualification and immutable promotion; verified all eight public digests, seven manifest entries, source installers and exact target-specific qualified archive identities.
- test(release): verified downloaded v0.1.23 provider UX/20 groups, native protocols/176, bilingual file workflows/126, CLI auth/10 and workbench/35; passed all 24 installation groups/34 installed-native scenarios and matched the reinstalled executable to the public package.

- feat(providers): unified OpenAI account, API, custom endpoint and advanced CLI setup under one family while preserving durable routes and explicit billing/account boundaries.
- feat(auth): added standalone OpenAI browser PKCE and device login with reviewed session/private storage, bounded exchanges and owner-bound model continuation without a CLI prerequisite.
- fix(providers): made setup actionable and bilingual, simplified primary API fields, isolated private paste/carets and kept complete plaintext/not-keychain disclosures visible at minimum size.
- fix(auth): preserved unrelated conversations on native cancellation, deferred post-login route/model selection across small terminals, restored blocking accepted sockets and opened complete Windows authorization URLs without a command shell.
- fix(config): replaced stale selected account overrides after approved login, separated credential import from malformed model configuration and excluded custom-server defaults from subscription routing.
- test(providers): passed bilingual compact/wide connection UX, ten native protocol variants/176 groups, 24 generated-file journeys/126 groups and all 35 workbench cases; retained exact request/history, source deletion, draft/caret, no-send and explicit quit boundaries.

- docs(release): published v0.1.22 from exact source `eb83f9c` after complete same-attempt Check/all-five-native qualification and immutable promotion; verified eight public digests, seven manifest entries, source installers and all native package identities.
- test(release): verified downloaded bilingual compact/wide formations, every portable TM form/kind through two projects/restarts, motion/key/paste and actual previous-writer refusal/resume; passed all 24 installation groups including 34 installed-native scenarios and matched the reinstalled executable to the public package.

- feat(party): added reviewed create-only formation recipes and atomic explicit local role mapping while preserving nonempty drafts/carets, busy ownership and manual/automatic form policy.
- feat(moves): added bounded portable TOML TM export/import for every supported form and step kind, with explicit local teaching, collision/replacement review and fresh ordinary use-time approval.
- feat(preferences)!: persisted global reduced motion across partners/restarts and added explicit installer/update opt-out with launch-only CLI precedence; retained Schema 18 but required a full backup because older writers refused the extended preference JSON.
- feat(evolution): added a restrained 240 ms picker-only transition ending in the existing static receipt, with key/paste forwarding, priority cancellation and no idle/restart replay.
- fix(reviews): settled exact local autosaves before formation application and move validation, revoked stale queued intent and cleared obsolete export-success feedback without weakening ownership or consent.
- test(pokemon): verified actual bilingual compact/wide formations, all nine portable TM forms through fresh reviews/two projects/restarts, persistent motion and exact key/paste forwarding, real previous-writer refusal/current resume, 24 cooperation groups and automatic-evolution regressions.
- docs(tasks): archived four completed milestone specifications, preserved all 67 prior detailed sections and retained 34 unfinished tasks with validated counts, dependencies and links; clarified serialized-format-aware rollback requirements.

- docs(tasks): prioritized formations, portable TMs, persistent reduced motion and the remaining picker transition before general context/provider/refactor work; corrected export, authentication, schema and already-implemented foundation requirements.
- docs(tasks): separated 67 completed detailed specifications and the original foundation index into `tasks/COMPLETED.md`, archived UX03 and retained 38 unfinished tasks with checked dependency/link integrity.
- docs(release): published v0.1.21 from exact source `2043cae` after complete Check/all-five-native qualification and immutable promotion; verified all eight public asset digests, seven manifest entries, native identities and source installers without changing Schema 18 or complete SDK bridge 9.
- test(release): verified downloaded bilingual compact/wide navigation and tooltips, ten source-context cases, Korean generated-file/continuous-scroll journeys, ten native protocol variants/176 groups and 23 installation lifecycle groups including 34 installed-native scenarios; confirmed the reinstalled binary matched the public package.

- fix(ux): prioritized everyday searchable actions, collapsed duplicate alias rows and added locale-owned attachment, connection, cancellation and evidence keywords without a second dispatcher.
- fix(navigation): returned source previews and payloads directly to Files, corrected their status/hints and removed redundant command-reinvocation guidance.
- fix(tasks): returned to the already-active task without reloading or applying cross-task work guards, while preserving guards for another task.
- fix(models): skipped reasoning for unchanged model/effort selections, focused missing retained IDs on Custom and cleared armed review state when opening a picker.

- docs(release): published v0.1.20 from source `362f397` after complete exact-source Check/all-five-native qualification and immutable artifact promotion; verified all eight public assets, seven checksums and five native package identities with Schema 18/full-backup and complete SDK bridge 9 guidance.
- test(release): verified downloaded v0.1.20 project roots, bilingual generated-code/file approval/scroll/ACP/record/evolution journeys, ten native protocol variants, genuine Schema16/17 upgrades and 23 installation groups including 34 installed-native scenarios; confirmed the reinstalled binary matched the public package.
- fix(project): kept source inventory, exclusions, initialization and file operations inside the canonical launch folder instead of widening nested projects to Git toplevel.
- fix(context): excluded canonical application storage from project sources and refused new captures and historical private-storage attachments without rewriting retained evidence.
- feat(providers): added shared guarded ACP filesystem operations and filtered SDK discovery with explicit external-policy boundaries and truthful result states.
- feat(ui): separated live generated code with a fixed file identity and lifecycle, distinct code surface and actual-arrival writing-edge emphasis without simulated streaming or premature saved claims.
- feat(records): recorded optional evidence-linked first accepted reviews, verified handoffs and explicitly learned moves with actual producer attribution, durable hiding and local-only inspection.
- feat(storage)!: added Schema 18 immutable milestone references and purge-safe first-only tombstones on the existing transactional writer.
- feat(context): added scoped held file and approved-memory proposals with visible compact identities, removable visit chips, explicit context acceptance, revalidation and local-only receipt attribution.
- feat(storage)!: added Schema 17 held references without duplicating source/memory contents and retained transactional migration and older-writer refusal.
- docs(release): published v0.1.19 from source `c4ce4a2` after exact-source Check/all-five-native qualification and immutable promotion, retaining Schema 16 and complete SDK bridge 8.
- test(terminal): acknowledged the new one-time evolution receipt before checking preserved goal/edit/discard behavior in the actual compact installed runtime without changing the published executable.
- docs(verification): verified all public assets, sixteen bilingual automatic-review/file-progress journeys/64 groups, 24 file journeys/126 groups, evolution popups and preserved typing, scrolling/tooltips, native 176 groups, cooperation 24, six genuine schema upgrade/refusal/resume cases and 23 installation groups/all 34 installed terminal scenarios.

## 0.1.43

- feat(ui): showed code as it actually arrived inside dedicated filename/status boxes, retained numbered highlighted source and transcript navigation, and added no artificial typing delay.
- fix(graphics): restored original sprite pixels after window resize/full erase and hide/show cycles instead of reusing terminal image IDs whose pixels had been discarded.
- feat(ui): clarified inspection versus Deny/Allow-once/deferred states, kept Request drafts visible beside roomier file reviews and replaced heavy active frames with single rounded outlines and consistent selection emphasis.
- fix(evolution): distinguished English/Korean repair explanations from requested repairs in previews and submitted capability, without changing pinned appearances or overriding explicit read-only/review policy.
- feat(ui): added offline syntax colors for language-tagged code fences and file previews, plus readable error/warning emphasis in response/log output, without changing source bytes or treating colored text as verified execution evidence.
- fix(ui): opened ordinary responses onto the black canvas without a surrounding box, recovered seven text columns at 120-column width and two rows where the old frame appeared, and kept the original Eevee portrait at the same size in a quieter partner column.
- fix(ci): scanned exact Windows executable/archive bytes with refreshed Microsoft Defender intelligence and real-time/PUA/cloud protections enabled before qualifying packages; detections, missing protection, scan errors and changed bytes refused publication.
- fix(ci): replaced the failing PowerShell intelligence-update operation with one checked native update and retained update logs; protected unchanged-byte Windows diagnostics passed both initial and already-enabled invocations.
- ci(macos): migrated ARM64 build and terminal regression runners from retiring macOS14 to supported macOS15 without reducing native qualification.
- docs(windows): documented safe antivirus-block diagnostics without disabling protection, adding exclusions or claiming a clean CI scan resolved every device-specific detection.

## 0.1.42

- ci(smoke): kept five-platform core qualification on pushes/PRs and moved expanded protocol/tool/contract coverage to daily/manual same-source qualified-artifact runs without recompilation.
- feat(sessions)!: opened fresh local work by default; added `ev --continue`, `ev --resume [ID]` and non-sending `/new`/`/resume` navigation while retaining old tasks and exact drafts/carets.
- fix(ui): unified the TUI and sprite fallback on a solid-black canvas with readable light text, visible selections and unchanged native sprite alpha.
- fix(auth): suggested Device login for remote/WSL sessions, handled long hidden redirect pastes promptly and displayed safe login-stage/HTTP-status/recovery details without leaking private responses or concealing current save failures.
- fix(approvals)!: stopped session approval at fresh/resumed local-work boundaries instead of carrying it into a different saved task.
- fix(sessions): preserved a valid party owner for fresh work and retained explicit save/ownership/no-replay guards; no live-provider eligibility, billing or physical-terminal compatibility was inferred from controlled verification.

## 0.1.41

- fix(auth)!: made private local credential storage the default for native connection setup while retaining explicit session-only selection and complete plaintext/not-keychain disclosure; existing unsaved credentials were not retroactively persisted.
- fix(ui)!: used the terminal's own body foreground and background, retained highlighted selections, preserved transparent cell/Kitty sprites and kept Sixel's opaque fallback.
- fix(streaming): caught up live generated code after a review closed when the reader had never scrolled away, while retaining paused reading anchors.
- fix(ui): showed refused native todo results as readable error rows with their reason, retained unknown results as raw evidence, and removed the first transcript segment's duplicate attribution.
- fix(forms): resolved terse adopted todo labels from request intent, phase and role words without treating quoted or negated labels as fallback actions, and labelled todo-driven evolution.

## 0.1.40

- feat(ui): rendered provider tool calls as readable `[..]`/`[ok]`/`[!!]` rows with the tool, path or exit code and a two-line output preview instead of raw JSON, and listed them in a side `TOOLS` panel on wide terminals while `/verbose` kept every original observation.
- feat(approvals): added `/auto-approve-session` (and Shift+A in a review) for a standing in-memory approval of the lead's file changes and commands across tasks until quit, with an explicit `AUTO-APPROVE · task`/`· session` header label; questions, other partners, helper rounds and MCP calls still asked.
- fix(approvals): fitted command and permission reviews to their content, highlighted the exact command on its own row and replaced protocol jargon with plain decision copy while keeping neutral Deny focus and full Details.
- fix(forms): routed everyday questions, reported failures, reviews, docs, cleanup and UI changes to the matching form, diagnosed reported failures before re-running them, and gave every form a plain one-line description with example requests.
- fix(ui): drew header rows on the canvas without a surface band, framed and padded the active transcript, grouped same-request output under one attribution with blank separators, moved item IDs behind `/verbose`, and sized short sheets to their content.
- docs(readme): reorganized the README around highlights, quick start, everyday controls and a nine-form table with advanced details in collapsible sections.
- chore(release): advanced the package to 0.1.40.

## 0.1.39

- fix(ui): consolidated qualified native, Codex, ACP and SDK todo updates into readable request-owned cards with counts and status markers, while preserving original observations through `/verbose` and keeping refusals/errors distinct.
- fix(streaming): flushed actual pending code after quiet provider bursts through existing HTTP/WebSocket polling, bounded snapshot cadence and retained source-driven arrival emphasis without delayed or fabricated text.
- fix(approvals): attached compact file decisions immediately above Request, kept the draft and response visible with independent scroll positions, retained complete Details and exact scope guards, and matched paging to the short review body so every required path/directory row could be reviewed.
- fix(forms): recognized English/Korean UI/tool improvement and compound diagnosis/review-plus-fix requests without dropping latest automatic todo adoption, pinned appearance or explicit restrictive policy.
- chore(release): advanced the package to 0.1.39 and preserved all qualified 0.1.38 capabilities and existing release assets during concurrent-upstream integration.

## 0.1.38

- feat(delegation): added up to three bounded concurrent read-only investigations after one explicit round review, with ordered tool results, separate frozen/submitted receipts and usage, visible work and parent cancellation. Helpers used native source tools only; no writer, command, MCP or recursive delegation authority was inherited.
- feat(mcp): added user-registered unmanaged stdio servers with separate registration and launch reviews, explicit selected schemas, exact call review or user-created server/tool rules, 64-KiB bounded untrusted results, crash continuation and owned-tree cancellation. Unknown effects retained a conservative persistent manual-review floor.
- feat(profiles): enabled neutral editable form profiles, displayed exact instruction bytes, froze them into native/external request and review packets, and exposed `/form-profile off` plus per-form/one-Send controls. Recipe imports stayed disabled until reviewed; profiles entered handoffs only by explicit selection. No paired-benchmark quality improvement was claimed.
- feat(moves): added deterministic typed request parameters, exact observed-variant teaching review, explicit fill/substituted-text review, a 32-entry library/four quick slots and portable parameter-bearing TM2 while preserving literal TM1 imports.
- feat(providers): completed explicit mid-run steering and owner-bound queued Send, bounded safe native HTTP retry (`--retry off` disabled it), and truthful launch/task/request token and labelled local cost estimates.
- feat(approvals): added explicit project allow/deny rules for pinned direct commands and create/edit paths, with immediate revocation; delete/rename, Shell, selected commits, protected/foreign paths and unknown effects remained freshly reviewed.
- feat(storage): preserved ignorable task-workflow/receipt metadata and refused unknown critical fields; created up to three consistent database copies before major migration without pretending they were full evidence snapshots.
- fix(editor): released the validated temporary file handle before cleanup so native Windows Request/profile editing could reach returned-candidate review and remove its owned plaintext file.
- docs(compatibility): retained SQL 20, complete SDK bridge 11 and formation 2. New profile receipt metadata, delegated prepared/submitted receipt state, expanded move metadata and profile-bearing recipes could make older readers refuse. Readers through 0.1.37 did not gain forward compatibility retroactively. A complete `ev snapshot` was required before upgrade/rollback; no stored grants, provider sessions or automatic replay were restored.

## 0.1.37

- feat(game): added `/bag` with Items (Potion, Berry), TMs and Key items; every row opens an existing command or review and nothing runs by itself.
- feat(game): proposed learning a move after three similar Sends (case/whitespace/trailing-punctuation equal) with `/learn-move` opening the ordinary teach review and `/learn-dismiss` hiding the offer for the task.
- feat(game): added one-shot Berries for attachments and selected memories, removed after the lead's next dispatch acknowledgment.
- feat(game): added optional hash-pinned item sprites (Potion, Oran Berry, nine type TMs) downloaded to the sprite cache with text-icon fallbacks, and a static item notice for learned moves, imported TMs and used Berries.
- refactor(ui): split `ui.rs` into layout, chrome and workspace modules (RF04) without behavior changes.
- docs(storage): nonempty `workflows.game` is rejected by 0.1.36 strict readers; empty state writes no bytes.

## 0.1.36

Includes every change prepared as 0.1.35, which was tagged but never published.

- feat(ui): flashed newly received file lines, showed a blinking caret at the writing edge and a live received-line count while a file streams; static under reduced motion and `--no-animation`.
- feat(ui): moved response worker/transport origin lines behind `/verbose` (the original model stays visible), collapsed `default/default` in the header and replaced `/` in storage labels.
- fix(providers): stopped provider switches and request-only saves from staling handoffs, kept changed/foreign handoffs fail-closed with a `/handoff-clear` hint, and excluded `/tools` selections reviewed for another adapter instead of blocking every request.
- fix(auth): preserved saved-account expiry and private-source read diagnostics in recovery setup and Account Advanced settings.
- feat(ui): highlighted the selected choice in every review/confirmation and the focused provider question/permission option, keeping it scrolled into view at 60×18.
- fix(evolution): treated Korean descriptive verbs and "check whether it works" as verification and kept repairs of a diagnosed failure Implement-capable.
- feat(evolution)!: in automatic form mode, adopted provider todo updates automatically and chose the next Send's form from the current todo step; enabled the native phased-todo prelude by default (`/todo-eager off` writes a task opt-out that 0.1.34 refuses).
- feat(ui): marked an unconnected route in the header, gave `/todo` its own panel, listed everyday commands first, hid the advisory form strip in automatic mode and added `/todo`/`/evolution-preview` to help.
- feat(ui): separated footer key hints with ` | `, showed only everyday commands for an empty palette (Ctrl+K shows all), named Auto/Pinned form mode with an `a` toggle, kept the todo line visible in compact layouts, opened the full provider list on a first-run Send, moved repeated disclaimers behind `/verbose` and added a game-terms map to help.
- fix(suggestions): stopped suggesting Jolteon for files that were already dirty before Eevee observed any change.
- fix(journey): updated every route's `/journey` todo disclosure to automatic adoption in Auto and `/todo-adopt` when Pinned.

## 0.1.34

- feat(providers): added `--native-transport auto|http|websocket`, defaulted exact official public Responses requests to WebSocket, and retained HTTP for other native routes.
- feat(providers): retained one Run-owned connection across model/tool rounds, sent actual incremental tool results against completed response IDs, and froze the actual initial frame/destination through existing receipts.
- fix(providers): preserved attribution, bounded streaming and approved effect controls through protocol errors, disconnects and cancellation without automatic reconnect, fallback or replay; kept new explicit Sends limited to completed public history.
- feat(ux): retained per-request outcome and context-admission status after later requests, distinguished connection reuse from provider sessions and showed local no-output outcomes without fabricating provider text.
- fix(agents): routed concrete Codex/ACP/SDK process disconnects through owner-bound transport diagnostics while preserving cancellation, protocol, policy, deadline and storage classifications.
- docs(storage): retained SQL20, TM1, formation2 and complete SDK bridge11 without adding durable transport/session/status authority.

## 0.1.33

- feat(workflow): added `/journey` and one route/model-neutral request flow with explicit capability gaps, separate effort acknowledgment and unknown usage rather than silent substitution.
- feat(reasoning): added explicit `/effort auto`, bounded local English/Korean openness rules, a one-below-top ordinary ceiling, prose-only request-local `ultrathink`, and frozen preview/receipt resolution while preserving fixed effort behavior.
- feat(progress): added bounded task-owned native/Codex/ACP/SDK todo proposals, editable revision inspection and explicit adoption, with adopted active steps informing automatic forms only on ambiguous explicit follow-ups.
- feat(sdk)!: required complete bridge11 for strict structured progress events, refused bridge10 mixes before dispatch and admitted taskless metadata inspection without granting inference authority.
- fix(forms): kept negated `without` review tails nonwriting while preserving affirmative requests and independent later actions.
- fix(codex): retained complete public plan-snapshot text and credential redaction without fabricating item or task completion.
- feat(navigation): added project-private retained search, immutable partner contributions, unsent parked drafts, separately reviewed external editing and durable response landmarks without replay.
- feat(context): added explicitly reviewed bounded PNG/JPEG attachments on qualified native Responses routes, original-byte transport and honest image/retention/purge accounting.
- feat(git): added selected-only raw-byte local commits through exact one-shot consent and the existing writer/runner, excluding hooks/filters/signing/helpers and preserving unselected work.
- fix(platform): repaired Windows extended-length Git argument handling, native external-editor cancellation and compact complete-scope reviews; synchronized context smoke with real asynchronous completion.
- chore(history): reconciled rewritten public tags/release targets and verified all256 existing public assets without replacement.
- docs(storage)!: required whole-directory backup before SQL20 migration and strict progress/auto preference/pairing admission; older readers refused unsupported data without an in-place downgrade or restored grants.

## 0.1.32

- feat(ui): switched to an English-only interface with compiled static messages and removed the `--language` option, `EV_LANGUAGE` selection and runtime translation engine; Unicode requests and paths remained supported.
- fix(ux): simplified first-use guidance, kept completed responses visible at minimum height, preserved request return after neutral reviews, restored local command cancel-and-wait navigation, exposed artifact-review paging, corrected argument hints and blocked hidden provider selection after an empty search.
- feat(approvals): added explicit task-scoped auto-approve for the lead's file changes and agent commands, visible state and `/auto-approve-off`; questions, other partners, task changes and restart retained their separate boundaries.
- feat(execution): automatically opened typing-safe agent command reviews, wrapped readable commands and put verbose immutable identity behind `d`.
- feat(files): raised controlled limits to 1024 files/4 MiB per file and native tool loops to 1024 calls, with changed-region review and stamp-based unrelated-target revalidation.
- fix(providers): made ordinary requests coding-capable unless explicitly restricted, preserved planning continuity, streamed unfinished file lines and accepted compatible native tool-call variants and required continuation metadata.
- feat(moves): added MV09 complete semantic replacement/TM review and source-revision-bound teaching without rewriting original usage or synchronizing independent copies.
- feat(party): added PT12 cached mapped-party readiness and navigation through existing scoped inspectors without changing lead, dispatching or weakening atomic formation application.
- feat(held): added PK08 neutral old/new held-reference renewal with exact transactional revalidation, truthful unavailable old bodies and unchanged context selection/frozen requests.
- docs(storage): retained SQL19, TM1, formation2 and SDK bridge10 while documenting data-dependent older-reader refusal and mandatory full-directory backup.
- fix(party): reused authoritative frozen work ownership after native cancellation instead of treating unknown remote completion as an unreleased local writer; retained honest partial output and actual uncertain-effect blocks.
- fix(party): restored bounded arrow scrolling in compact mapped move inspection without selecting another partner or granting mutation.

## 0.1.31

- fix(terminal): eliminated two cursor-only idle frames after delayed genuine Git completion without weakening strict zero-output terminal acceptance; retained correlated record updates, visible evidence and model/pairing changes.
- fix(acp): removed Windows Instant-underflow assumptions from terminal expiry verification and preserved fail-stop behavior at exact lifetime/grace boundaries without sleeps or longer timeouts.
- docs(release): retained all Wave1–4 and reviewed native/Codex/SDK/ACP coding/build/run changes from v0.1.30 without replacing its published assets.

## 0.1.30

- feat(recovery): included previously unpublished Wave1–2 complete offline snapshots, read-only verification and fresh-directory restore without replay or source mutation.
- feat(evolution): included local pre-send operation/appearance/policy inspection with exact draft preservation and send-time recomputation.
- feat(tools): included reviewed exact deletion, same-project no-overwrite rename, digest-bound multi-replacement edits and prewrite Rust syntax disclosure without compilation or repair.
- feat(search): added RX03 bounded Rust expression-pattern observations with exact capture/source identities and explicit omissions, not semantic binding or rewrites.
- perf(tools): added TC04 request-private Read/Structural caching with real fingerprint costs and original observation times; left List uncached and made no thread-elimination or speedup promise.
- feat(plans): added TC02 typed 1–32-node DAGs with at most three independent Read/List operations and serialized exact-approved commands.
- feat(recovery): added TC05 durable bounded eight-plan history, fresh-input reviewed resume and no confirmed-command replay; unknown effects blocked continuation and retained writer ownership.
- feat(impact): added D01 offline conservative reverse-impact proposals and inert verification-plan staging with broader workspace checks where mapping was uncertain.
- feat(evidence): added PK07 evidence-derived failure/pass/failure, source/support views and a reviewed evidence-only Umbreon relay without transferring grants or treating historical resolution as current success.
- fix(agents): repaired ordinary create/edit/build/run routing and added Implement-only reviewed command tools through the shared runner for native HTTP, controlled Codex, Claude SDK host MCP and ACP terminals; retained explicit readonly boundaries and exact approval for every command.
- fix(sdk): separated command/discovery MCP transports, preserved receipt order, kept uncertain write reconciliation fail-stop and removed ephemeral approval counters from launch identity.
- fix(runner): restored cargo/rustup-style multicall execution with reviewed argv0 and frozen image identity, without PATH re-resolution.
- fix(consent): enabled exact current-owned host-command denial and preserved actual producer-form evidence independently of selectable move definitions.
- fix(safety): retained source/writer/unknown-effect boundaries, distinguished definite pre-dispatch refusal from lost responses and repaired active-read quit ownership.
- fix(ux): deferred automatic learning while editing and made full plan details, refusal reasons and incomplete post-crash counts explicit.
- docs(compatibility): retained SQL19 and Rust1.90.0, required complete SDK bridge10 and a full data-directory backup, and distinguished strict reader compatibility from SQL schema equality and local controlled-peer proof from live-provider conformance.

## 0.1.29

- feat(context): added restart-safe outgoing receipts, reviewed budgeted/symbol-aware selection, cross-entry-point capture deduplication, offline revision/token/assembly caching and evidence-linked compaction.
- feat(tools): added reviewed trusted local catalog search, supported-adapter lazy schemas, immutable tool artifacts, exact paging, literal search and failure locations through existing execution and storage boundaries.
- fix(providers): corrected short planning-to-implementation requests, removed implicit CLI credential import, improved explicit Windows credential diagnostics and retained public follow-up conversation without carrying grants.
- fix(sources): added scoped discovery and large-source observation while retaining exact-content mutation limits and fresh one-shot consent.
- fix(storage): prevented same-process SQLite admission/writer contention, reserved receipt capacity before transport and added exact rollback-proven unsaved-receipt recovery without resending.
- fix(verification): corrected asynchronous ConPTY capture and bounded literal input clearing without masking active work or widening final settling.
- fix(artifacts): preserved exact purge-review identity during concurrent captures and isolated pagination and cancelled inspection responses by immutable owner and view.
- fix(providers): allowed ordinary implementation follow-ups after goal-only Codex sessions without inventing empty user-history turns.
- fix(providers): preserved classified implementation and explicit read-only policy across the first durable task save.
- fix(terminal): repaired uncovered neutral and shifted wide-cell invalidation without full-frame redraws.
- perf(ci): consolidated duplicate cross-platform runtime coverage and ran independent drivers two at a time while retaining strict same-source native qualification.
- feat(storage)!: migrated Schema18 to Schema19 on the existing single writer; required a complete data-directory backup and refused incompatible older writers rather than supporting an in-place downgrade.
- docs(compatibility): retained complete SDK bridge9 and separated deterministic local/loopback evidence from paid authenticated-provider conformance.

## 0.1.28

- fix(planning): recognized ordinary English/Korean project-planning requests and retained planning history on ambiguous follow-ups without requiring `/init`, a separate goal or writing authority.
- fix(init): prepared reviewed project-guide creation without imposing a persistent read-only policy; preserved explicitly selected roles, paths and companion appearance.
- fix(ux): opened proposed file content directly from permission arrival, retained typing-safe one-shot approval and exposed actual coding/read-only status.
- feat(evolution): restyled the localized nonmodal transition receipt with elemental emphasis, compact edge placement and retained typing, portrait and reduced-motion behavior.
- feat(providers): supported 32 individually reviewed files across bounded multi-round scaffolding and retained requests through explicit missing-model recovery.
- feat(lifecycle): added full-scope reviewed updates, saved-task restart and compatible offline retained-package rollback; unknown or incompatible durable formats refused without rewriting data.
- feat(context): compared exact same-turn context receipts after attachment removal using undispatchable local-only preparation and explicit byte/estimate boundaries.
- feat(workbench): included unreleased connection diagnostics, persistent reading density and reviewed portable workflow authoring.
- docs(compatibility): retained Schema 18 and SDK bridge 9, required complete pre-upgrade data backups and kept authenticated-provider acceptance separate from deterministic runtime evidence.

## 0.1.27 — unreleased

- feat(providers): exposed localized failure categories and one explicit next step without hidden retries, authentication claims from installation or billing fallback.
- feat(preferences)!: added persistent compact/comfortable reading density and documented actual previous-writer refusal despite unchanged SQL schema.
- feat(workflows): added editable reviewed portable workflow export, honest historical provenance, collision-safe creation and separately reviewed cross-project application.
- docs(release): kept public downloads and immutable v0.1.26 assets unchanged; no new release was requested.

## 0.1.26

- fix(providers): resolved native OpenAI account connections from app-owned settings and explicit environment defaults without admitting unrelated external CLI model files.
- fix(ux): distinguished blocked preparation from active work and added direct connection recovery with complete reasons and retained request/draft ownership.
- docs(compatibility): retained strict selected credential/configuration checks, Schema 18, SDK bridge 9 and complete-data backup guidance without repairing existing provider files.

## 0.1.25

- fix(forms): enabled guarded project discovery, creation and modification in every form without forced evolution or capability-specific navigation.
- fix(context): included safe current-folder identity and bounded filenames in ordinary provider requests, preserving exclusions, frozen review and fresh next-request discovery.
- fix(conversation): retained same-policy history through cosmetic evolution while preserving explicit readonly and independent-review boundaries.
- fix(permissions): opened required owner-bound permissions automatically and kept typing, inspection, denial and exact approval distinct in English/Korean compact and wide layouts.
- docs(compatibility): retained Schema 18, complete SDK bridge 9, full-directory backup guidance and immutable prior releases; distinguished deterministic runtime evidence from live-provider acceptance.

## 0.1.24

- fix(files): enabled explicit filename creation/editing after discovery, including quoted paths and handoff files, without overriding read-only choices or treating quoted source as instructions.
- fix(approvals): presented actionable automatic file popups with visible Deny/Allow-once selection, deliberate Enter confirmation and scrollable complete path/parent scope at minimum terminal size.
- fix(ux): retained drafts and return focus on every safe home pane, preserved no-effect denial and prevented typing, repeat/paste or skipped scope from granting permission.
- docs(compatibility): retained Schema 18, complete SDK bridge 9, exact filesystem consent and full-backup guidance; distinguished local runtime proof from live-account acceptance.

## 0.1.23

- feat(providers): unified OpenAI setup and routed explicit account, API-key, custom and advanced CLI methods without silent billing/account fallback.
- feat(auth): added CLI-free browser/device account login, reviewed private persistence and scoped credential replacement; retained explicit reconnect on access-grant expiry.
- fix(ux): localized shallow connection actions, protected drafts/private paste and Unicode carets, and rendered complete compact storage disclosures before saving.
- fix(auth): preserved existing sessions on native cancellation, retained resize-delayed model continuation and removed Windows shell parsing from browser launch.
- docs(compatibility): retained Schema 18 and complete SDK bridge 9; kept full-backup guidance and distinguished deterministic local proof from live account acceptance.

## 0.1.22

- feat(party): saved and reused party formations through explicit local mapping and one atomic store transaction without starting work or replacing nonempty drafts.
- feat(moves): exported and imported inert versioned TM files across projects; retained fresh ordinary command, capture, request and task reviews on use.
- feat(accessibility): persisted reduced motion and honored POSIX/PowerShell installer and self-update opt-out; kept NO_COLOR independent and CLI overrides launch-local.
- feat(evolution): displayed optional bounded deliberate-picker motion while automatic/text-only/reduced-motion changes stayed static and input/approval ownership remained unchanged.
- docs(compatibility)!: retained Schema 18 and complete SDK bridge 9, but required a full data-directory backup before the new strict preference JSON; v0.1.21 refused that setting without mutation and downgrade required full backup restoration.

## 0.1.21

- fix(ux): put everyday actions first and removed duplicate alias rows while retaining exact commands and localized semantic search.
- fix(context): made Tab return directly from source preview/payload to Files without an Attachments detour; retained capture review, explicit attachment inspection and draft ownership.
- fix(tasks): resumed the current task without reloading its live response or unsent draft; kept full safety guards for switching to another task.
- fix(models): returned directly after accepting unchanged model/effort settings and kept changed-model reasoning/session reviews atomic; prevented reuse of an armed underlying review.
- docs(compatibility): retained Schema 18 and complete SDK bridge 9 without a data migration or provider-policy expansion. Upgrades from older schemas still required a complete data-directory backup.

## 0.1.20

- feat(project): unified project tasks, context paths, exclusions and file operations around the canonical launch folder, with optional enclosing-Git metadata and plain-folder browsing.
- feat(providers): added guarded project filesystem callbacks and explicit external-policy implementation for ACP, plus host-owned filtered SDK discovery and distinct reported-failure outcomes.
- fix(context): protected application storage from source enumeration, capture and historical attachment dispatch, including nested roots and canonical aliases.
- feat(ui): made actual generated code visibly progressive with a fixed filename/status, separate code surface and writing-edge emphasis while preserving continuous scrolling and future drafts.
- feat(context): added optional held file and approved-memory proposals with explicit ordinary-context acceptance and fresh source validation.
- feat(records): added hideable evidence-linked first review, verified handoff and learned-move history without scores, streaks or unlocks.
- feat(storage)!: migrated to Schema 18 through Schema 17; required a full data-directory backup before upgrade and restoration of that backup for downgrade. Older writers refused without changing the newer store.
- feat(sdk)!: required complete bridge revision 9 source, policy and dependency files together; old bridges refused before prompts. External MCP servers remained disabled.
- docs(scope): distinguished mediated filesystem effects from SDK/ACP provider-owned tools and retained separate authenticated interoperability requirements.

## 2026-10-22

- feat(evolution): displayed a localized one-time previous-to-next form popup without preempting file approval/live code, consuming typed drafts or replaying task restores.
- fix(approval): automatically presented owned file proposals at safe home surfaces with draft-preserving neutral engagement before exact one-shot consent.
- fix(ux): distinguished generated-file output from ordinary assistant responses with localized structural file labels and code gutters.
- docs(release): published v0.1.18 from source `e1e928a` after exact-source Check/all-five-native qualification and immutable package promotion, with unchanged Schema 16 and complete SDK bridge 8 upgrade guidance.
- docs(verification): verified every public asset, sixteen staged bilingual file-generation journeys/64 groups, 24 file journeys/126 groups, automatic roles, continuous scrolling, tooltips, native 176 groups, cooperation 24, six genuine Schema15→16 cases and 23 installation groups/all 34 installed terminal scenarios on the downloaded release.
- feat(ux): implemented v0.1.18 live file/code previews in the continuous transcript with truthful lifecycle states, compact viewport priority, cumulative privacy filtering and complete SDK bridge 8 support without changing Schema 16 or approval authority.
- docs(release): published v0.1.17 from exact-source Check/all-five-native qualified immutable packages, with Schema 16 full-backup/downgrade and SDK bridge 7 warnings.
- docs(verification): verified all eight public asset digests, seven manifest entries, five safe native archives and downloaded bilingual evolution/file/scrolling/tooltips, 176 native protocol groups, 24 cooperation groups, six genuine Schema 15 upgrade/refusal/resume cases and 23 installation groups with all 34 installed terminal scenarios.
- docs(release): published v0.1.14 by promoting the exact-commit Check/all-five-native qualified immutable packages and verified all eight public asset digests, seven manifest entries and five safe archive layouts.
- test(install): included the catalog build script and locale resources in the real source-upgrade fixture.
- test(terminal): required bounded startup stream quiescence before the fixed zero-output idle observation without restarting or filtering the measured window.
- docs(verification): verified the actual public v0.1.14 binary through 52 English/Korean Wave 6 case executions, both-size response/tooltips, 176 native-protocol groups, 24 cooperation groups, 26 Moves groups, three real Schema 14 upgrade/refusal/resume cases and 23 installation groups with all 34 installed terminal scenarios.

## 0.1.19

- fix(approval): automatically opened current-owner typed file reviews at safe home surfaces and required neutral Enter engagement before exact one-shot consent without navigating approval menus.
- fix(ux): separated generated-file cards from ordinary replies with localized file labels, structural row gutters and typed lifecycle styling, including monochrome.
- feat(evolution): added one-time themed actual-form-change popups with approval/live-code priority, draft-preserving input and no restore replay.
- docs(upgrade): retained Schema 16 and the complete SDK bridge revision 8 requirement; evolution and file previews granted no approval or new persistence.

## 0.1.18

- feat(ux): exposed per-file generation cards with decoded numbered code previews and explicit proposal, review and actual-result states in the continuous transcript.
- feat(stream): added bounded incremental file-argument display with cumulative privacy filtering, stable ownership and separate authority/persistence boundaries.
- feat(sdk)!: advanced the complete bridge to revision 8 for display-only tool-argument streaming while retaining mandatory full-input write policy and exact one-shot consent.
- docs(upgrade): retained Schema 16 and required complete SDK bridge 8 code, policy and dependency files without claiming live-provider conformance.

## 0.1.17

- fix(ux): exposed pending file reviews directly through owned Enter and FIFO Alt+A without interrupting drafts or searching commands.
- fix(approval): made neutral file-review Enter inspect contents instead of submitting the initially selected denial and required explicit one-time allow or denial keys.
- fix(i18n): displayed typed localized create/modify scope, parent directories and bounded actual code/diff excerpts on the initial file review.
- fix(feedback): distinguished waiting for review from editing/completed output and cleared acknowledged response notices without erasing unrelated errors.
- feat(evolution): added request-time automatic form selection with persistent manual overrides while preserving partner identity, selected connection and explicit read-only roles.
- feat(storage)!: migrated to Schema 16 to retain each partner's automatic/manual form mode and kept older-writer refusal nondestructive.
- feat(files): exposed bounded read/list capabilities to non-writing roles without write/edit tools, mutation targets or a writer lease.
- fix(evolution): retained source context across affirmative read-then-edit clauses, removed competing automatic advisory chrome and made transition feedback yield to deliberate input without changing drafts or frozen requests.
- docs(upgrade): required a full data-directory backup before Schema 16 migration, warned that older writers could not reopen migrated stores and retained the complete SDK bridge revision 7 requirement.

## 0.1.16

- fix(coding): enabled reviewed coding tools for ordinary Eevee requests on supported routes while preserving explicitly selected read-only roles and consistent form policies.
- feat(files): added bounded project discovery, source reading and read-hash-bound exact edits alongside approved file creation, preserving dirty bytes and CRLF.
- fix(response): replaced per-response pages with one attributed continuous transcript and retained paused reading anchors across streaming, later replies and reflow.
- fix(sdk)!: required complete bridge revision 7 files and independently checked project read boundaries before SDK tools, including read-only roles.
- test(coding): removed mandatory implementation-role setup from the real creation journey and exercised discovery, actual source reads and approved edits.
- fix(evidence): recorded verified post-write digests for mediated mutations instead of decoding obsolete prose; kept reads, denials and provider claims non-authoritative.
- fix(files): preserved native Unicode filename spelling in Git-backed source discovery and kept optional write restrictions directly accessible from ordinary coding.
- fix(files): returned portable forward-slash discovery paths and matched directory queries in the same wire spelling without normalizing native filename identity.
- docs(release): published v0.1.16 from corrected source `75a5a2b` after exact-commit Check/all-five-native qualification, promoted only immutable packages and verified all eight public asset digests, seven manifest entries and five safe archive layouts.
- test(runtime): verified the downloaded v0.1.16 binary through 24 bilingual ordinary coding journeys/122 behavior groups, 44 continuous-output groups, both-language/both-size tooltips, twelve mutation relay groups, three genuine migration/refusal/resume cases and 23 installation groups with all 34 installed terminal scenarios.

## 0.1.15

- feat(files): added shared approved file creation and replacement with exact absent/dirty baselines, reviewed missing-parent creation, sibling-parent authority and no-overwrite publication.
- feat(coding): enabled model-proposed workspace filenames without mandatory path preselection while retaining optional exact restrictions and per-file content/parent approval.
- fix(files): preserved literal CRLF, raised native/Codex files to 64 KiB with complete bounded review, and kept SDK approvals intact near the 256 KiB limit without duplicating large public tool arguments.
- fix(native): accepted complete ordinary-stop tool calls, returned zero-effect whole-batch semantic refusals for model correction and displayed bounded generation progress without exposing private arguments.
- feat(native): added scoped file tools and bounded native Responses, Chat Completions, Messages and Gemini continuations while retaining one writer lease, exact one-shot permissions, distinct reported round usage and public-only canonical history.
- feat(sdk)!: required complete bridge revision 6 files with frozen typed create/replace/content/ancestor authority and independently enforced mandatory pre-tool checks.
- fix(safety): retained blocking uncertainty for partial or ambiguous failed SDK writes instead of accepting a later successful model response.
- fix(sdk): normalized native exclusion prefixes for IPC and separated their syntax from writable-target grammar without weakening descendant protection or rejecting adjacent-prefix targets.
- fix(ux): exposed new nested targets through existing path selection and wrapped complete creation/replacement scope in neutral English/Korean permission summaries without requiring end-scrolling.
- fix(coding): prepared fresh controlled Codex threads for ordinary follow-up requests and kept compact once-only consent usable without hiding file or parent scope.
- docs(upgrade): retained Schema 15 and documented complete SDK bridge replacement, full-directory backups and the limits of external agent policy.
- docs(release): published v0.1.15 from the exact-commit Check/all-five-native qualified immutable packages and verified all eight public asset digests, seven manifest entries and five safe archives/notices.
- test(runtime): verified the downloaded release through 24 bilingual generation journeys/98 behavior groups, native/ownership/Moves and scrolling/tooltips regressions, real migration/refusal/resume and 23 installation groups with all 34 installed terminal scenarios.


## 2026-10-21

## 0.1.14

- feat(records): added bounded Schema 15 producer/artifact references, form routes, factual summaries and deduplicated activity with persistent flavor controls through the existing writer.
- feat(dex): retained project-local failed-run signatures and reviewed historical supported-diagnosis/source-transition/matching-pass relations without inferring causation.
- feat(memory): proposed habits from three distinct actual authored dispatches and required explicit project-memory consent and selected exact-revision binding for substitution.
- fix(memory): preserved literal Unicode codepoints and interior instruction bytes so exact-repeat memory substitution could not merge distinct code or path strings.
- feat(models): added explicit project/partner/form pairings independent of global defaults without automatic connection, fallback or permission.
- fix(models): preserved late committed global defaults across pairing restoration/removal and seeded new partners from the latest global model instead of a parked selection.
- feat(context): added exact-ID attachment inspection/removal and worker-observed freshness/wire budgets; retained the same eligible match set under cached form-specific ranking.
- fix(context): prevented settled unavailable repository inspection from permanently blocking saved connection setup while retaining source-save and active-work guards.
- feat(i18n): embedded extensible Fluent catalogs with generated typed IDs, named literal arguments, BCP47 discovery, per-key English fallback and cached static translations.
- feat(ux): added wheel/viewport response navigation and explicit pause/latest behavior while preserving reading anchors, drafts, carets and review ownership.
- fix(ux): measured scrollable viewports to keep compact detail rows reachable, retained learned move previews and pinned complete consent scope without mandatory end-scrolling.
- feat(usage): retained optional scoped native/Codex reports and required SDK bridge revision 5 correlation without fabricating totals or double-counting cumulative/subset counters.
- docs(upgrade): documented full-data-directory backup, unsupported Schema 15 downgrade and the complete SDK bridge revision 5 update; verified actual Schema 14 migration, byte-identical older-writer refusal and current resume.
- test(records): compared failure locations by native path identity instead of POSIX-only serialized separators during cross-platform qualification.


## 0.1.13

- feat(moves): added four-slot partner/form inventories for approved literal runs, reviewed pin selectors, submitted user-authored requests and task templates, with project/personal ownership and restart persistence.
- feat(ux): added direct grid/list move entry and ordinary review staging, independent Unicode naming, exact draft/caret return and saved move inventories in form-picker details.
- fix(ux): kept learning choices and Unicode naming responsive while the prompt-display receipt was persisting, queued decisions behind that receipt and retained ordinary mutation/approval guards.
- feat(learning): detected three distinct eligible approved runs or unordered dispatched pin sets locally and added idle-only learning, durable Never and three-more-use postponement.
- feat(moves): added scoped fifth-slot replacement, forgotten/postponed reminders, revalidated identical-step relearning and same-form party teaching with retained teacher provenance.
- feat(evidence): linked move records to actual committed journals and submission receipts, separated denied/cancelled outcomes and retained unknown provider completion without inventing exit-zero evidence.
- feat(storage)!: upgraded older stores transactionally to bounded Schema 14 move/reminder/source/dispatch/usage tables, preserved task/evidence facts and retained byte-identical older-writer refusal; required backups for unsupported downgrade.
- fix(providers): counted actual correlated native/CLI/ACP/SDK submission instead of queue acceptance, fenced receipt persistence against ownership release and required SDK bridge revision 4 without claiming live-account conformance.
- fix(security): revalidated current contained run/pin paths off the reducer, refused linked/excluded/escaping inputs and secret/environment command forms, and invalidated late or superseded move staging without carrying grants.
- docs(release): published Wave 5 as v0.1.13 from the exact-commit Check/all-five-native qualified immutable packages, verified public hashes/install/Moves/cooperation/native/schema behavior and retained explicit naming-rights/live-provider limits; left TM export/import and Wave 6 separate.
- docs(upgrade): required a full Eevee data-directory backup before the first Schema 14 open, documented backup restoration instead of in-place downgrade, and required complete SDK bridge revision 4 files rather than a dependency-only update.

## 0.1.12

- feat(providers): added masked native credential, endpoint, protocol and model setup with explicit session-only or owner-private plaintext storage, identity-bound forgetting and ten separately selectable native/CLI/SDK/ACP routes.
- fix(providers): retained canonical user/assistant conversation roles across native follow-ups, isolated history by task, partner, account and endpoint, and excluded reasoning, incomplete output and rendered UI text from replay.
- fix(providers): answered ordinary native requests without forcing planning output and retained fresh isolated managed reviews and explicit local chat reset.
- fix(security): anchored credential reads against parent-link replacement, enforced owner/mode/ACL privacy and preserved model-associated configured reasoning effort without silently reusing it for another model.
- feat(ux): added direct source, command, specialist, memory and handoff entry, reduced common editor entry/return depth and preserved exact Request drafts and carets after temporary editing.
- fix(ux): made connection, response, execution, source-search and history commands retain one meaning across surfaces; kept advanced session reviews separate from ordinary sends.
- fix(ux): preserved owned asynchronous actions and deferred model selection through required reviews without replaying requests or bypassing effects consent.
- fix(ui): reserved visible storage and return context around compact sheets, prioritized questions over technical correlation IDs and kept global command navigation available from the working-party board.
- fix(auth): retained the selected sign-in method after neutral cancellation and kept private typing/navigation responsive during saves while guarding deliberate connection mutations.
- fix(providers): released settled tool-free native work without erasing unknown remote completion or billing, while keeping unresolved tool-capable effects blocking across provider changes.
- fix(ui): aligned first actions, search and advanced-session guidance with their actual commands, retained compact Escape controls and kept model/effort visible in verbose headers.
- fix(providers): kept native responses distinct across recreated transports and retained blocked payload details for explicit inspection or local reset without dispatch.
- fix(memory): selected and edited already loaded approved notes without reopening their loading gate or implicitly approving changes.
- docs(storage): retained Schema 13 from v0.1.11 without an additional migration and warned that Schema 11/12 upgrades required backups because their older writers refused Schema 13.
- fix(ux): waited for idle preference/history persistence without an empty all-owner cancellation review, while preserving active-work, unknown-outcome, journal and unsaved-draft exit safeguards.

## 0.1.11

- feat(party): isolated concurrent request state and transports by partner, bounded work to three participants per task and preserved each owner's draft, receipt and cancellation.
- feat(storage)!: upgraded Schema 11/12 stores transactionally to Schema 13 with durable request-bound work ownership and one write lease per task; older writers refused before mutation, so backups were required for downgrade recovery.
- feat(execution): permanently marked command evidence revision moving whenever a writer overlapped it and excluded that evidence from current verification and retained baselines.
- feat(approvals): queued command approvals, permissions and questions in arrival order with owner-bound answers and non-answering deferral.
- feat(party): added lead-only cancellation, neutral all-owner cancel/quit reviews, terminal-and-journal settlement and crash recovery without replay.
- feat(ui): displayed a responsive working-party board, editing owner and approval queue position with independent per-request metadata and honest unknown billing.
- feat(party): released idle non-last partners through reviewed transactional deletion while repairing task leads and preserving evidence attribution snapshots.
- fix(providers): retained resumable session ownership across idle turns, invalidated parked old-account sessions and provided exact terminal-only unsaved-journal recovery without deleting committed evidence or replaying requests.
- fix(party): reconciled released-lead autosave revisions and live recipient intents while preserving other working owners and future drafts.
- fix(ui): kept queue and editing-owner context inside the command review layout instead of painting over its permission title, preserving neutral compact consent and exact-detail inspection.
- fix(ui): preserved compact command-editor refusal, storage and exit feedback outside the modal while retaining complete draft/caret scrolling.
- fix(journal): exposed acknowledged unsaved-write coverage loss in compact history and kept full memory-only ownership/error detail inspectable without presenting it as a stored observation.
- feat(execution): parsed bounded retained Rust, Python, Node, TypeScript and generic diagnostic locations without reading additional output or files.
- feat(context): pinned reviewed location ranges through existing source guards and retained their task-owned run provenance.
- feat(execution): prepared stale checks with exact retained argv/cwd, fresh one-shot approvals and immutable `rerun_of` links; refused irreversibly masked commands.
- feat(diagnosis): relayed supported hypotheses and current evidence into bounded Flareon fix drafts without sending requests or transferring permissions.
- feat(review): relayed unresolved request-changes findings into reviewed Flareon requirements and proposed paths.
- feat(review): marked only touched finding ranges addressed, staled verdicts and required independent re-review without automatically closing findings.
- feat(planning): converted deliberately chosen Espeon decisions into editable duplicate-aware unchecked criteria with durable, reconciled provenance.
- feat(refactor): offered eligible retained passing baselines with age, revision and exact command identities, plus a separately approved fresh fallback and distinct before/after durations.
- feat(party): staged source-linked relays and owning-form redirect references for idle matching partners without replaying actions or changing sender drafts, and grounded same-partner review labels in actual current controlled-write evidence.
- feat(forms): named an idle partner already in the recommended form and removed its availability hint while it owned work.
- feat(storage)!: fenced durable wave 3 provenance with a version-only Schema 11→12 migration that preserved existing rows and refused older writers.
- fix(ui): preserved visible project/storage status and safe-exit controls while specialist desks were open, kept complete decision criteria previews scrollable, and derived page strides from the actual detail viewport so compact keyboard navigation skipped no saved lines.

## 2026-10-20

## 0.1.10

- feat(forms): added factual empty-state actions and capability labels, deliberate owning-form redirects, and guarded Return to Eevee without replaying work or moving permissions.
- feat(party): added personal Unicode nicknames with local-only persistence, species-aware identity and zero automatically added flavor bytes.
- feat(forms): recommended forms from ordered local evidence, marked them in the picker and remembered exact evidence-specific dismissal across restart without automatically switching or running.
- feat(forms): showed carried state and capability differences after switches, preserved the next input and reopened exact records from Companion.
- feat(storage)!: upgraded task-local navigation metadata to Schema 11 without rewriting existing rows; Schema 10 binaries refused upgraded data, so backups were required for downgrade recovery.

## 0.1.9

- feat(party): attributed new command runs and provider journal records to the requesting partner with a name/form snapshot; older records read `partner unknown`.
- feat(party): kept provider requests, events and approvals with the partner that started them across lead switches, refused late events for other or released partners, and kept `/lead` and `/party` usable during a request.
- feat(party): named the asking partner in run approval/cancel, provider permission/approval and question dialogs at every supported size.
- feat(models): compacted model selection into model → reasoning with exact-first search, direct exact-ID/effort arguments and distinct current/focus markers.
- feat(context): added direct bounded attachment review/save/return with visible saved-file markers and local scoped path filtering.
- fix(install): reused the installation animation during self-update release lookup and preserved UTF-8 locale settings.

## 0.1.8

- feat(ux): sent ordinary requests directly from Enter after durable preparation, while retaining scoped approval for commands, writes and risky connections.
- fix(providers): grouped Codex native responses and CLI tools under one provider entry with explicit connection methods.
- feat(models): persisted last-used provider/model/effort in Schema 10, restored exact per-route choices, and removed the forced effort dialog after model selection.
- fix(ux): kept first-send preparation through pending context restoration and prevented cancelled model reviews from reopening an invisible input-owning picker.

## 0.1.7

- feat(providers): added native ChatGPT, OpenAI, Anthropic, Gemini and compatible-service discovery and streamed responses without installed agent runtimes.
- fix(models): separated discovery from exact configured/custom selection, made reasoning metadata optional, and retained previous catalogues on failed refreshes.
- feat(models): added local model search and exact-ID entry, and kept native service credentials and endpoints separate from external-agent controls.
- fix(agents): removed SDK/ACP model-list membership gates, accepted acknowledged custom IDs, and exposed SDK reasoning as requested values without claiming applied effort.
- fix(config): kept native user-scoped provider sources usable when launched from the verified home directory without relaxing other project-source or file-trust checks.

## 0.1.6

- fix(providers): exposed Codex executable/catalogue provenance, preserved configured defaults and showed complete newer-model choices without hardcoded names or silent fallback.
- feat(commands): added reviewed `/reset` with durable draft retention and `/init` for editable, separately approved project-guide proposals.
- fix(ux): restored the home partner, repaired fresh-home model loading and flattened local selection navigation.
- fix(responses): removed duplicate loading indicators and kept previous output distinct from current request state.

## 0.1.5

- feat(ux): replaced Goal-first setup with durable request input and streamed responses directly into the home workspace.
- feat(review): centered compact approval summaries with fixed actions, retained larger scrollable details, and guarded y/n and allow-once a shortcuts on visible scope without end-scroll gates.
- feat(store): migrated to Schema 9 for independent per-partner request drafts while preserving task facts and refusing older writers.
- feat(providers): replaced exact CLI/SDK release lockouts with reviewed installed identity and protocol/policy checks, and added explicit latest-stable setup/update paths.
- fix(requests): preserved committed input throughout active admission and permission checks, retained follow-up drafts, and kept previous response provenance distinct.

## 0.1.4

- feat(ux): shortened navigation, added fluent response streaming and activity indicators, and preserved draft/follow state across inspection.
- perf(tui): coalesced background saves, bounded event processing, synchronized frames and removed per-input Windows full-screen clears.
- feat(party): added persistent partner selection, form switching, a roster and per-partner drafts with transactional Schema 8 migration.
- fix(smoke): verified portable terminal resize, storage durability and published-version upgrade behavior without weakening safety gates.

## 0.1.3

- feat(auth): Devin website OAuth (authorization code + PKCE) with a memory-only session credential injected only into the launched `devin acp` child.
- feat(context): outgoing packets deduplicate repeated and overlapping captures (`same_bytes_as`, hoisted `source_root`), Codex edit baselines cite identical captures, and receipts disclose the local savings.
- fix(acp): oversized ACP tool observations are truncated with exact omitted-byte counts instead of aborting the provider session; session credentials are refused for non-Devin providers.
- fix(ci): clippy `-D warnings` passes on the pinned 1.90.0 toolchain.
- refactor(src): modules grouped by role (`store/`, `workspace/`, `providers/`, `platform/`), `store.rs` and `app.rs` split by responsibility, unit tests moved into sibling `tests.rs`. No behavior change.
- docs: party contract in DESIGN_RULES; backlog reorganized into `tasks/` with 105 small tasks.

## 2026-10-16

- chore(release): published v0.1.10 from `050da9a` after exact-commit Check and all five native rows passed (`38868170636`), promoted those immutable packages (`38869187969`), verified eight public assets/seven checksums and included Schema 11 downgrade warnings.
- fix(tests): canonicalized carry-over source fixture roots so native canonical-identity guards accepted valid evidence on Windows and macOS without weakening production checks.
- chore(release): prepared v0.1.10 and included version-specific changelog and Schema 11 downgrade warnings in publication notes without changing immutable artifact qualification.
- feat(forms): showed carried criteria, pins, open hypotheses/findings and capability differences after form switches, preserved the next input, reopened exact records from Companion, and deferred counts until evidence hydration without persisting or dispatching work.
- feat(forms): marked suggested forms without selecting them, persisted task-local evidence-specific dismissal across restart, resurfaced recommendations for new triggering runs, and migrated navigation metadata transactionally to Schema 11 with unchanged existing rows.
- feat(forms): recommended the next form from ordered local task/run/source/review evidence, showed the triggering fact without replacing responses, and invalidated current-pass suggestions after refreshed source changes without automatically switching or running work.
- feat(party): added personal Unicode nicknames with grapheme-safe local editing, unique bounded store writes, clearing/restart persistence, species-aware identity labels and zero automatically added nickname bytes in request receipts.
- feat(forms): added a top Return to Eevee picker action and guarded intake return, preserved task/draft/evidence bytes, and waited for explicitly cancelled owned work without treating unknown provider outcomes as completion.
- feat(forms): routed out-of-role command preparation to Jolteon and source-edit setup to Flareon with a disabled reason and deliberate switch, without replaying the action or granting permissions.
- fix(execution): kept run state and freshness visible in compact history after partner attribution was added.
- feat(forms): added a header capability chip per form from the role table (`read`, `read · run`, `read · edit`, `read · edit plans`, `read · edit docs`) that yields to higher-priority status text and leaves project/form names untouched.
- feat(forms): showed each form's `object → action` line and one primary action (criteria edit, file attach, command review, write paths, design question, diagnosis/refactor/review desks, handoff preview) on the empty home surface.
- chore(release): published v0.1.9 from `887c116` after Check and all five native rows passed (run `38841536756`), verified eight public assets and seven checksums, and passed the PT06 partner-attribution TUI journey on the published Linux binary at 120×36 and 60×18.
- feat(party): named the asking partner in run approval/cancel, provider permission/command approval and question dialogs (`Bolt (Jolteon) wants to run: …`) while keeping their choices visible at 60×18.
- feat(party): keyed provider request state by partner so requests, events and approvals stayed with their owner across lead switches, refused late events for other or released partners, returned failed requests only to the sender's draft, and kept `/lead` and `/party` usable during a request.
- feat(party): attributed new command runs and provider journal records to the requesting partner with an id plus name/form snapshot, showed it in approval, run history and journal views, and kept older records byte-identical as `partner unknown`.
- fix(install): reused the installation animation during self-update release lookup and preserved UTF-8 locale settings, monochrome motion and static redirected output.
- feat(models): compacted model selection into model → supported reasoning → retained editor, highlighted current choices separately from focus, retained model/effort in compact home headers, and moved complete metadata/errors behind optional details.
- feat(models): ranked exact matches first, preserved search when returning from reasoning, and added direct exact-ID and supported-effort command arguments without sending drafts.
- fix(ux): activated ready providers directly, retained explicit setup and owned-context reviews, and removed the intermediate connection drawer after local selection or cancellation.
- feat(context): added direct bounded attachment review/save/return, visible saved-file markers and path/range summaries, and direct range, search and neutral removal controls.
- fix(context): kept attachment filtering local, accepted scoped case-insensitive abbreviations and spaces, prevented path slashes from opening commands, and preserved compact error/status visibility.
- chore(release): published v0.1.8 from `eac0b9e` after Check and all five native rows passed, verified eight public assets and seven hashes, and passed 23 installation checks, 34 installed terminal scenarios, 33 workbench journeys, real model/effort restart/responses and Schema 9→10 downgrade-refusal checks.
- chore(release): published v0.1.7 from `ca4f87f` after Check and all five native build/test/install rows passed, verified eight public assets and seven checksums, and passed 23 installation checks, 34 installed terminal scenarios, 31 public workbench journeys and actual no-CLI GPT-6.1/default-model responses.
- feat(ux): made composer Enter save and send qualified ordinary requests without a second popup, kept actual effect approvals, and prevented repeat/modified Enter from submitting.
- fix(providers): presented one Codex provider with native/CLI methods while retaining distinct tool, credential and session boundaries.
- feat(models): added acknowledged durable per-route model/effort and last-used provider preferences, safe Schema 9→10 migration, explicit startup-route precedence and retryable save failures; model selection returned without a forced effort dialog.
- fix(ux): waited for matching local readiness on first direct sends and kept asynchronous metadata cancellation from stranding a hidden picker over the home editor.
- feat(providers): added native scoped HTTP connections with immutable request review, cancellable streaming, user-scoped endpoint configuration and no credential copying or implicit tool execution.
- fix(models): removed stale CLI-list membership and stable-release-only admission barriers, preserved exact configured/custom IDs and optional effort defaults, and made catalogue refresh failure nondestructive.
- feat(models): added searchable model pickers, safe custom-ID editing and scrollable native-provider selection on compact terminals.
- fix(smoke): made loopback fixture socket mode explicit on Darwin, created Windows security fixtures with atomic owner/DACL attributes, and asserted cancellation effects instead of transient notice wording.
- fix(agents): decoupled SDK/ACP catalogue membership from acknowledged model selection, preserved auth/tool-policy checks, exposed requested SDK effort, and required the updated revision-3 bridge.
- fix(config): corrected home-directory startup so private user provider configuration could load while other project-source boundaries and file-trust checks stayed enforced.

## 2026-10-15

- chore(release): published v0.1.6 from `012199c` after exact-commit Check and all five native build/test/install rows passed, verified all eight public assets and seven checksums, and passed 23 installation checks, 34 installed terminal scenarios and 23 workbench journeys against the public macOS package.
- fix(smoke): applied the existing POSIX shell-session ownership guard to self-update as well as bootstrap, preserving macOS terminal-restoration evidence after installer exec.
- fix(codex): read effective nonsecret model configuration, preserved configured defaults through catalogue revalidation, exposed installed CLI provenance and update guidance, and kept full native model/effort choices inspectable on compact screens.
- feat(commands): added neutral `/reset` with a durable-save barrier and recoverable old tasks, plus `/init` proposal drafts with explicit replacement review and no implicit execution or file writes.
- fix(ux): restored the persistent home partner card, returned model/provider selections directly to their invoking surface, and removed intermediate role/form navigation steps while preserving drafts.
- fix(providers): loaded model catalogues before task creation, retained visible loading/error pickers and retry paths, isolated metadata from task content, and accepted omitted optional Codex input modalities using the protocol default.
- fix(responses): consolidated live progress in the header, gave compact responses more usable rows, and kept previous partial output distinct from current streaming/model state.
- chore(release): published v0.1.5 from `97268c7` after exact-commit Check and all five native build/test/install rows passed, verified all eight public assets and seven manifest checksums, and passed 23 installation lifecycle checks plus 34 installed terminal scenarios on both Linux and native Windows.
- fix(runtime): completed deferred cancel-and-exit immediately after owned-process and journal acknowledgment instead of blocking for another key on an idle screen.
- fix(smoke): checked compact outgoing context against committed capture facts without pinning JSON key order, removed an obsolete navigation-cycle expectation, and kept native helper builds on the configured local target.
- feat(providers): accepted newer stable provider releases through observed identity and capability validation, switched Gemini to current `--acp`, and refreshed the optional Claude SDK through explicit latest setup while retaining its policy controls.
- fix(requests): deferred follow-up persistence until active-request acknowledgment, recovered pre-output failures without discarding typed follow-ups, and preserved per-response request ownership across retained turns.
- fix(review): rejected hidden source-purge shortcuts after resize and required the current target/effect summary to render before approval.
- fix(ux): retained saved task context before the first response, restored invoking focus when closing popups, and preserved specialist overlays and their underlying editor across restart.
- feat(ux): made the first screen accept requests directly, prepared reviews only after durable saves, preserved task facts across follow-ups, and returned approved responses to the full-width home workspace.
- feat(review): centered command and attachment choices, exposed concise effect summaries and fixed approval controls, removed mandatory end-scroll gates, and restricted y/n/a shortcuts to visible, current, non-editing confirmation scopes.
- feat(store): added durable per-partner Request drafts and Schema 9 migration with byte-preserving old-binary refusal.
- chore(release): published v0.1.4 from `88f0312` after exact-commit Check and all five native build/test/install rows passed; verified all eight public assets and checksum-covered files.
- fix(smoke): preserved existing installer checksum entries when exercising published manifests, instead of introducing duplicates in the local release fixture.
- fix(store): coalesced implicit draft, caret and navigation saves after 500ms of quiet with a 2s deferral bound, preserved immediate explicit saves and transition/exit flushes, and separated pending edits from in-flight storage and stale acknowledgments.
- fix(terminal): synchronized screen clears, text and native-image updates, released frames on errors and terminal lifecycle transitions, removed per-input Windows full-screen clears in favor of cell differences, and avoided unchanged image placement on spinner-only frames.
- perf(runtime): bounded worker-event batches to preserve input responsiveness, slept until deferred-save deadlines instead of polling idle storage, and retained cached response layout across activity ticks.
- fix(smoke): measured settled idle after deferred saves, refreshed startup readiness without losing raw-mode evidence, retained short-lived helper resource attribution after exit, and made native resize/draft checks independent of optional ConPTY hints and OSC filtering.
- feat(ux): flattened specialist and editor entry points, added multiword action search and visible blockers, kept drafts visible beneath the command chooser, and unwound repeated overlay visits instead of accumulating Back steps.
- feat(streaming): displayed credential-safe partial words before newlines across Codex, ACP and Claude, reduced SDK snapshot batching, and prioritized response text with cached wrapping, pauseable follow, new-output notices and inspectable provenance.
- feat(tui): added observed-stage activity spinners with a static `--no-animation` option, stopped animation for local decisions and idle screens, removed hidden workspace rendering behind provider responses, and corrected the live Escape cancellation hint.
- feat(providers): loaded the model catalogue automatically — a successful task-provider connection, or opening `/model`/`/effort` with nothing cached, runs the metadata-only catalogue inspection without a review page (it waits for a saved task, and preview blockers stop it with a one-line reason); the picker reopens once models arrive. `/models-refresh` stays the reviewed manual refresh.
- fix(ux): trimmed popups and repeated text — a committed, clean task exits without the Confirm exit popup; composer hints appear once (footer, bottom row) instead of in both the composer and the footer; a notice clears on the next key; `/help` became a short key/command table; task cards show relative update times and only true archive/masked flags; run, criteria, forms and inspector text was shortened, and the inspector's removed letter shortcuts (e/j/z) were replaced by slash commands.
- feat(party): retained per-(task, partner) drafts and exact carets, named the composer owner, and restored each partner's own previous-form memory. Existing drafts transferred to the task lead; discard reviews affected only the current draft. Schema 8 enlarged the reserved bounded draft column without reducing existing text limits.

- fix(ux): goal Enter stays on the composer — the automatic post-save action chooser is removed; `/` and Ctrl+K still open the same searchable choices deliberately, and the save surfaces a short "Goal saved" notice. The `Popup.after_goal` machinery and the save-failure popup dismissal it needed are gone; DESIGN_RULES first-use contract updated, and the PTY smoke now asserts no chooser after a goal save.

- feat(party): choose the task lead partner — `/lead <name>` resolves a nickname or `Eevee #n`/`#n`/bare id and bare `/lead` opens the roster, where Up/Down now select a row and Enter/`l` (or the contextual `/lead`) fronts that partner directly, no extra confirmation. `request_lead` swaps `App.lead` to the partner's stored row so the header and the form picker follow immediately, and the choice persists through the normal task save (`tasks.lead_partner` + the partner's own `form`). The toggle memory resets per lead (`previous_form` is the old lead's), and a guard refuses a switch while a party write is in flight or the current lead still owns live work — the hook PT06's per-partner slots will keep.

- feat(party): add read-only roster view — `/party` (and the companion drawer hint) opens a centered list of every partner: `Eevee #n` or nickname, current form, a derived `idle / working / waiting for approval` status and the task it is engaged with. `App::party` mirrors `Project.partners` on load/manage events, the lead row overlays the live form before a save lands, and `partner_status()` derives state from the single planning/execution slot so PT06/PT07 fill it in. No request fires and nothing is stored.
- feat(party): add new partners to the roster — the roster's `a` key and `/add` action queue `store::PartyRequest::Add` on the store worker; `State::add_partner` inserts an Eevee-form partner with a real `met_at` and the current project inside an Immediate transaction that re-checks the six-seat cap, so a seventh is refused with "at most 6 members" before anything commits. AUTOINCREMENT ids are never reused after a release, so `validate_partner`/`Snapshot.lead_partner` bounds relax to positive ids. `Event::Party` reports the committed roster; `party_request`/`party_inflight` prevent a second add while one is in flight, and the `/add` choice carries its disabled reason at capacity.
- feat(forms): previous-form toggle — `set_form` records the lead partner's prior form (persisted as `navigation.previous_form` in the task's existing bounded JSON, no schema bump), and Backspace on any non-text surface plus `/back-form` flip back through the persisted `SelectForm` path; inside text fields Backspace stays a plain delete, and the stored previous form survives a restart.
- feat(forms): named form commands — `/eevee`…`/sylveon` plus element aliases (`/normal`, `/water`, `/electric`, `/fire`, `/psychic`, `/dark`, `/grass`, `/ice`, `/fairy`) switch the lead partner's form through the same persisted `SelectForm` path as the picker; typed commands retain the composer draft and caret, pasted slash text stays literal, and a unit test pins the command+alias namespace free of duplicates.
- feat(store): Schema 7 adds a `partners` table plus `tasks.lead_partner` and a reserved `tasks.partner_drafts` (PK01 nickname and PT05B per-partner drafts share this one bump). Migrating a Schema 6 store derives partner #1 in the oldest task's form with a derived met date; `scripts/schema_upgrade_smoke.py` proves the Schema-6 binary refuses the new store byte-for-byte.
- refactor(app): the active form is now the task's lead partner (`store::Partner`) read through `App::form()`/`set_form()`; the header renders `Eevee #1 · <form>` via `lead_label()` (nickname-ready for PK01), and the stored form is the partner's form after restart.
- feat(install): redrew the install/update Poké Ball as 16×16 pixel art in half blocks (red shell with highlight, thin black band, white shell, lit button) with a caught-ball shake. POSIX uses 256 colors, Windows uses console colors; NO_COLOR draws monochrome blocks; non-UTF-8 locales and console code pages without block glyphs fall back to an ASCII ball. The POSIX installer now remembers the user's locale before forcing `LC_ALL=C`.
- refactor(app): split the single `impl App` in `app.rs` (2,328 lines) into `app/events.rs`, `app/tasks.rs`, `app/keys.rs`, `app/editing.rs` and `app/overlays.rs`; `app.rs` keeps the state types, constructor and accessors. No behavior change.
- refactor(src): grouped modules by role into `src/store/`, `src/workspace/`, `src/providers/` and `src/platform/` (artwork moved under `src/ui/`); split the 7,139-line `store.rs` into `tasks`, `memories`, `journal`, `runs`, `spool`, `schema`, `admission` and `recovery` submodules; moved the inline test modules of large files into sibling `tests.rs` files. No behavior change: 375 tests pass, 2 ignored, as before. README gained a source-layout table.
- docs(design): confirmed the party contract (PT01): up to 6 partners, up to 3 working on one task, one editing partner per task, per-partner requests/approvals/drafts, no autonomous partner work, flavor never sent to providers. Marked as pending implementation.
- docs(tasks): split the backlog into `tasks/A–H, R` section files with `task.md` as the index, and broke open work into 105 one-commit tasks (e.g. PT02 → PT02A/B, MV01 → MV01A/B/C), each with Needs / Builds on / Watch out. Added section R (RF01–RF09) to keep splitting large source files right before the features that touch them.
- docs(tasks): added party section PT01–PT11 for individually named partners that switch forms freely and cooperate on one task (contract update, Schema 7 partner model, instant switching, roster, lead switch with per-partner drafts, partner-routed requests, concurrent partners, single-writer edit lease, party board, partner-to-partner handoff, formations); revised EV/PK/MV tasks so moves, nicknames, routes, pairings and ribbons belong to individual partners and the carry-over card became a non-blocking strip.
- docs(tasks): reorganized `task.md` into open work only: removed the 25 completed task specs (kept as a one-line index and in git history) and the dropped T05; every open task now lists open `Needs`, completed `Builds on`, and `Watch out` cautions; added cross-cutting watch-outs (Schema 7 batching, flavor never in provider packets, no fake progression) and a wave-based recommended order.
- docs(tasks): added Pokémon-style partner tasks: moves taught and learned from repeated work with four slots per form, battle-style move menu, forgetting and Move Reminder, type-themed move names, observed move records, TM export/import (MV01–MV08), plus nickname, summary screen, Bug Dex, evolution transition, held items and ribbons (PK01–PK06).
- docs(tasks): extend section J with eight unimplemented form-relay tasks (EV10–EV17): pin failure locations from run output, form-ranked `@` candidates, Umbreon hypothesis → Flareon fix, Glaceon finding → Flareon fix → re-review, rerun stale checks at the current revision, Espeon decision → acceptance criteria, Leafeon baselines from existing runs and remembered per-form provider pairing. Updated the backlog to 25/66.
- docs(tasks): specify section J's nine unimplemented Eevee-identity tasks (EV01–EV09): evidence-based form suggestion, evolution carry-over card, form capability chip with owning-form redirect, form-specific empty states, party status from real exit evidence, non-evidence form route history, return to Eevee, deterministic partner lines for real events and bond proposals from repeated instructions. Updated the backlog to 25/58 without changing release gates.
- feat(context): deduplicate repeated/overlapping source captures inside an outgoing packet. Basket assembly emits `{source_root, captures:[…]}` — the shared repository root is hoisted once, `source_sha256` is hex, and a capture byte-covered by a wider capture of the same file revision carries a `same_bytes_as` citation to a text-bearing entry instead of resending identical bytes; every basket id still resolves, and identical text from a different path or revision is never conflated.
- feat(codex): `edit_baseline` entries cite a byte-identical whole-file `selected_sources` capture (`working_content_same_as_capture`) instead of embedding the file twice in one request.
- feat(receipt): the request receipt and basket drawer disclose local deduplication — citation count in the receipt lines, saved bytes in the payload detail — always labelled local-only, never as provider cache or billing.
- fix(acp): an oversized ACP tool observation no longer aborts the provider session; `rawOutput`/`content` fields are bounded to a labelled head/tail slice with `truncated_by_eevee`, `total_bytes` and exact `omitted_bytes`, preserving a bounded journal entry and completion state.
- fix(acp): a session credential attached to a non-Devin provider is now a preview blocker instead of being silently injected; injection itself is additionally gated on the Devin profile.
- fix(agents): a live Devin website credential now reports `Connected (session credential)` only while unexpired — the status checks the stored JWT expiry at render time instead of trusting the flag set at login.
- fix(auth): the Devin token exchange reads at most 64 KiB of response JSON, so a malformed or endless token endpoint cannot grow process memory while the login waits.
- test: cover capture dedup ordering/chains/revision separation, baseline citation eligibility, truncated tool snapshots and receipt disclosure.

- feat(auth): add an Eevee-owned website OAuth route for Devin (authorization code + PKCE against server.codeium.com; loopback callback on localhost, or pasted redirect/code for remote sessions). The returned Windsurf session credential lives only in process memory: it is never serialized, journaled or shown, its Debug output is redacted and its bytes are scrubbed on drop. Eevee injects it as `WINDSURF_API_KEY` into the launched `devin acp` child environment only, where it takes precedence over the CLI's stored credentials; the JWT `exp` minus a five-minute skew bounds injection, and expiry surfaces as a launch blocker on the next review. A successful native Devin CLI login clears the in-memory credential.
- feat(runner): add `spawn_piped_env` so reviewed launches can pass child-only environment overrides that are not recorded in the command spec; on Windows the overrides merge into a fresh sorted UTF-16 environment block passed with `CREATE_UNICODE_ENVIRONMENT`, so a stale or absent parent PATH/PATHEXT never reaches the child.
- fix(agents): keep in-session connection outcomes across `Refresh installed providers` and surface `Connected (session credential)` while a live website-OAuth credential can satisfy Devin ACP launches; `/connect` now syncs the hub's active provider like `/provider` so Model/Effort choices reflect the task provider.
- fix(planning): close an open model/effort picker and drop pending selection changes before clearing authentication state so a stale catalogue cannot survive a credential change; when a refreshed catalogue no longer advertises the selected model, the notice now names the stale selection instead of silently keeping it.
- fix(auth): report a misparsed authorization-code paste (`code` present without `state`, or `state` without `code`) as a Failed login instead of exchanging a malformed request, and reject non-JWT tokens or JWTs without a numeric `exp` as implausible before they reach a child environment.
- docs: document the website-login contract and credential handling in `docs/DESIGN_RULES.md` and the Devin row/README sign-in note.

## 0.1.2

- feat(providers): `/provider` and `/connect` open one hub that marks the task provider (●) with its model and effort, adds Choose model / Choose reasoning effort, and preselects the likely next step (Connect → Use for task → Choose model). Every connection, switch and request review is unchanged.
- feat(models): pickers open on the current value (or Refresh when nothing is inspected), mark it `(current)`, and choosing a model continues straight to its advertised efforts.
- refactor(providers): share provider identity through `Agent::index/from_index/command/from_command` and one `connectable` check instead of hard-coded lists and index comparisons.
- feat(tui): explanations are brief by default — the first sentence plus any `Next:` step, marked `…`; `/verbose` toggles full text. The header shows `provider · model · effort`. Consent reviews stay complete.
- fix(sprites): crop all nine forms to one shared box so they render at a single scale; keep the portrait visible while the `/` palette or `@` menu is open (the palette now stays left of the companion rail, so no Sixel full-screen erase).
- feat(sprites): `--images auto` falls back to cell art once the terminal is known to lack Sixel/Kitty; color cell art uses quadrant blocks with each cell's own two original colors, doubling horizontal detail.
- fix(install): document a Windows install that works under the default Restricted execution policy (script-block one-liner, or process-only `-ExecutionPolicy Bypass`); accept relative `-Archive`/`-Checksums`/`-InstallDir`; print the exact user-PATH command. README gives per-platform macOS, Linux/WSL, Windows and offline steps.

## 0.1.1

- feat(commands): replace action-letter, numeric and F-key shortcuts with one searchable slash shell and contextual provider/role/action choices. Goal Enter saves locally and opens neutral next steps; drafts/caret/paste, storage acknowledgement, busy/resize and once-only consent boundaries remain intact. Ctrl+K opens the same shell.
- feat(models): add provider-scoped model and reasoning pickers backed by reviewed official catalogue inspection. Snapshot selection into request consent, require live advertised model and setting acknowledgments, and offer Keep current/New session/Back for incompatible owned sessions. Inspection sends no task prompt, grants no resume ownership and consumes no model-turn budget.
- fix(claude): require bridge revision 2 before spawning runs; qualify explicit models through public SDK controls before prompt release. Refuse explicit effort when the SDK cannot acknowledge the effective pre-prompt setting after organization caps, rather than silently accepting a downgrade.
- test(commands): migrate acceptance journeys to semantic commands and add regressions for literal drafts, neutral popups, stale scope/save/busy gates, provider-scoped selections, catalogue bounds, unsupported choices and model/effort acknowledgments.
- feat(devin): add pinned Devin CLI 3000.11.3 as the fifth ACP provider with reviewed task switching, negotiated session inspection and native browser OAuth, explicit manual-token login and status. Credentials remain provider-owned; login never replays tasks. Validate the CLI release separately from its observed internal ACP agent version.
- feat(token-economy): show a local, offline request receipt in every provider preview. It splits the exact Eevee-sent payload into instructions, task facts, attachments, handoff and memories with exact bytes and a labelled `eevee-local-v1` CJK-aware estimate; provider-added context, usage and billing stay unknown, never zero. Source-basket envelopes use the same estimator.
- revert(token-economy): drop per-task budgets (`--max-provider-turns`, `--max-commands`, `--max-input-tokens`) and the repeated-command pause; the local request receipt stays.
- feat(claude): add the Anthropic Console OAuth route through the official `ant` CLI (browser or paste code, plus status). Claude API billing only; claude.ai subscription OAuth stays refused. The sidecar admits that profile exclusively and verifies the effective backend before releasing a prompt.
- test(auth): add an `--ant` Claude case to the live auth smoke.
- ci: run fmt/Clippy/script tests/SDK policy once on Linux and, per native row, tests, release build, packaging and an offline install check. PTY journeys and the lifecycle upgrade fixture move to local scripts; release qualification now requires `Check` plus five `Build` rows.
- docs(readme): shorten to quick start, commands, providers, install and development; details live in `docs/`.

## 2026-10-14

- docs(tasks): require local-only token optimization with no optimizer-initiated network/model calls or downloads; replace provider-cache-dependent T03 with local packet deduplication, remove model summarization from T04, keep TC01 discovery offline and require zero-attempt outbound verification. Reviewed user work and explicit live benchmarks remain separate.
- docs(tasks): specify twelve unimplemented token-economy and tool-calling improvements: usage receipts, budgeted symbol context, session deltas, evidence-linked compaction, budget/loop stops, lazy tool discovery, reviewed dependency plans, paged results, validated observation caching, failed-step recovery, impact-directed checks and paired quality/cost benchmarks. Record adapter limits, priorities, acceptance and the updated 25/49 backlog without changing release gates.
- fix(tui): shorten routine home/composer/status/help copy, reclaim a workspace row and keep action hints on deliberate lines; use compact connection pages and scrollable setup details without reducing consent or error information.
- feat(installer): replace the one-line spinner with a four-line Poké Ball wobble/button pulse and separate phase output in POSIX and PowerShell install/update; preserve monochrome, resize, plain-output and cursor-restoration behavior.
- docs(tasks): add six prioritized future improvements for searchable actions, attachment previews/budgets, connection diagnostics, readability/reduced motion, recipe authoring and reviewed update/rollback eligibility; keep them explicitly unimplemented and retain the 0.1.1 authentication hold.
- fix(ci): let the source-payload capture helper recognize double dialogue frames; preserve exact envelope/byte-count checks and all source/stored-reference revalidation scenarios.
- docs(auth): record fresh Claude SDK permitted-route and native Linux/Windows Gemini ACP authentication blockers, passing local handoff/section-F regressions, and the user's explicit 0.1.1 authentication-preparation hold.
- docs(release): describe online sprite-cache preparation accurately without changing exact-commit qualification or bundling image bytes.
- fix(sprites): replace automatic character-cell mosaics with negotiated original-pixel Sixel/Kitty rendering; preserve integer scale, omit too-small images, clear overlays correctly and show the renderer in F4. Verify the nine-form surface in actual Windows Terminal 1.24.12741.0 on WSL2.
- fix(input): keep graphics discovery and user input under one bounded reader, preserving typing/paste across split or late replies and resize; retain cell previews only through explicit `--images cells`.
- feat(tui): add a handheld-game-inspired sage/cream palette, square/double dialogue borders, field log, larger partner status card and evolution party styling without changing command or approval semantics.
- test(auth): verify actual Codex device authorization initiation/cancellation on WSL with callback port 1455 deliberately occupied; document the observed Windows reserved-port collision and preserve the user's system networking configuration.
- fix(sprites): use all nine pinned original pixel sprites with nearest-neighbor rendering and a separate cache; online installers verify/download them before publishing the executable and first launch loads them locally.
- feat(tui): replace the dashboard-first home with a restrained task/activity workspace, compact companion and full-width bottom composer while preserving narrow layouts and approval controls.
- feat(composer): add filtered `@` file attachment and `/` action pickers, including first-draft attachment, full-file capture review, persistent attachment counts and approval-gated `/run`.
- fix(auth): recommend official Codex device authorization on WSL/SSH, retain explicit browser login, and explain localhost callback recovery without silent authentication retries or credential capture.
- fix(ci): isolated ConPTY child standard handles from redirected runner pipes and moved native transport regressions before compilation.
- fix(ci): waited for actual bounded process exit when ConPTY cleanup raced an already-terminating Windows Job, retaining real termination errors.
- fix(ci): waited for committed task-card navigation before approving native task switches, preserving pending-save refusal and all ownership checks.
- feat(workflows): added evidence-linked diagnosis, bounded baseline/refactor comparison, independent read-only review and resumable unresolved findings.
- feat(handoff): included selected hypotheses and unresolved findings in reviewed portable handoffs without transferring grants or declaring completion.
- feat(memory): added explicitly approved task/project/personal notes with exact-content previews, separate outgoing-context selection and shared-memory-safe task deletion.
- feat(recipes): added strict versioned TOML previews and explicit plan-only application without running commands or expanding permissions.
- fix(storage): released the writer lock explicitly despite inherited descriptors and prevented late first-insert acknowledgements from resurrecting a cleared draft.
- test(acceptance): added native specialist/memory/recipe journeys, real independent-review checks, schema-upgrade refusal and measured release-performance workloads.
- fix(ci): based native quota-recovery fixtures on actual schema cost while retaining real exhaustion, draft-preservation and explicit-reclamation checks.
- chore(release): published 0.1.0 from five-target qualified immutable packages with both installers and combined checksums, and verified anonymous downloads plus the public installed schema-6 workbench.

## 0.1.0

- feat(ux): show the Goal composer and caret immediately; retain drafts across F1 help, F2 connections, F3 evolution, F4 images and the action palette.
- feat(connections): replace hidden shortcut-driven setup with provider/action/method lists, compact neutral consent, optional diagnostics and a visible reviewed “Use for task” action. Login remains separate from model submission.
- fix(artwork): trim transparent padding, preserve proportions and native alpha, composite cells against their actual panel surface without background boxes, and retain backing colors in ASCII mode. Invalidate native caches after reload; add explicit background download, progress, cancellation, missing-file resume and local reload for all nine forms.
- feat(distribution): add pinned HTTPS release installation, `ev update --check`, embedded-installer updates and owned uninstall with user-data preservation. Verify executable and legal-file ownership; retain rollback and locked-file refusal.
- feat(installer): show an original rolling Poké Ball text animation during interactive installation/update, with monochrome and plain-output modes and cursor cleanup.
- fix(platform): use Git's portable `/dev/null` isolation on Windows, accept only verified macOS system temporary-directory aliases, and decode SS3/CSI F1–F4 keys without turning them into typed text.
- ci(release): separated tag publication from native build and interactive smoke, and promoted exact-commit qualified archives with both installers and combined checksums.
- ci: move pinned workflow actions to their Node 24 majors, optimize SHA-256 in test builds so runner admission stays within bounded deadlines on loaded macOS hosts, and make process-tree fixtures beat before spawning descendants.
- docs: add release installation/update/uninstall instructions, replace the README sprite with a verified alpha-transparent illustration, and separate original code/text animation from third-party images, names and rights.

## 2026-10-13

- fix(ci): preserved split UTF-8 bytes in native Windows ConPTY smoke capture, replacing the lossy pywinpty transport without relaxing help-return surface equality.
- fix(ci): stopped hidden provider discovery from repainting the idle home, waited for complete saved terminal frames before idle checks, and retained failing-output diagnostics.
- ci(release): separated five native build jobs from installed-package smoke jobs and tag publication; required successful same-commit main-push qualification and immutable artifact provenance without rebuilding or repeating release smoke.
- ci: retained five native credential-free installation/TUI rows, added installed JSON/Markdown handoff and isolated Node 24 SDK policy coverage, pinned Rust dependency/tool caching with main-only saves, disabled persisted checkout credentials, and avoided duplicate branch-push/PR runs. OAuth and real provider/model smoke remain opt-in.
- feat(auth): added reviewed official Codex browser/device OAuth and status, OpenCode auth chooser/inventory, and explicitly external Gemini native Google/API-key/Vertex login without automatic task replay; removed the mixed-protocol ACP auth route after reproducing real OAuth output contamination.
- fix(terminal): restored native auth foreground/input ownership, neutral consent and stale-generation boundaries; removed cursor-response dependence when repainting after terminal handoff.
- feat(claude): supported explicit Bedrock bearer/web identity and opt-in AWS SSO/profile/workload or Vertex ADC chains, with credential-helper/network effects disclosed, isolated SDK configuration and effective-backend validation; claude.ai subscription OAuth remains prohibited.
- fix(providers): preserved authoritative terminal outcomes after cancellation, bounded concurrent approvals, rejected session/tool identity rewrites, serialized SDK writes with post-consent identity validation, and retained complete/partial journals without duplication or frame-loss.
- fix(workbench): separated session metadata from selectable decisions, made metadata Escape cancel unfinished inspection, kept unknown outcomes sticky, reset stale consent to Deny, guarded export/quit against pending work, and preserved exact imported decisions without duplicate labels or truncation.
- fix(storage): masked sanitized/legacy provider observations, rejected unsafe provenance, preserved execution recovery metadata and migration ID high-water marks, excluded provider credential filenames, and refused FIFO/reparse executable substitutions without hanging.
- docs(readme): redesigned the project entry point with an attributed pinned Eevee pixel sprite, custom geometric wordmark with light/dark exports, concise navigation, quick start, workflow/auth tables, collapsible references and truthful support limits; no decorative emoji or unsupported status badges.
- docs(licensing): separated Apache-2.0 original code/prose/wordmark from third-party Pokémon artwork and marks, recorded the pinned sprite's source/hash/upstream copyright, and incorporated project NOTICE into generated native-package dependency notices without packaging artwork.
- feat(implementation): added Codex selected-file `eevee_edit_file` replacement with exact dirty-baseline patch consent, anchored POSIX protected/link/stale rejection, provider-native schema-5 journals, diff review and separately chosen local checks.
- feat(agents): added optional pinned Claude Agent SDK 0.3.296 / CLI 2.1.296 TypeScript bridge with mandatory tool/config policy and permitted API/cloud auth; shared ACP1 OpenCode 1.18.0 / Gemini 0.28.0 transport with negotiated permissions/load/list and explicit external-tool boundaries. SDK/Gemini authenticated conformance remains credential-blocked.
- feat(handoff): added strict version-1 create-only JSON/Markdown review/import, idle provider/role switching with original-session retention and grant reset, unverified imported claims and dispatch-time task/source binding.
- fix(agents): made blocked-preview cancellation terminate cleanly, withheld generated provider-session provenance from all outbound task metadata, reconciled ACP native tool journals only at final/partial boundaries, and allowed Gemini's measured Node startup a disclosed bounded ten-second version probe.
- feat(planning): added pinned Codex 0.152.1 app-server Plan turns with exact context/trust previews, last-moment task/source/config revalidation, provider-owned account/model checks, correlated questions and one-time approvals, explicit resume/cancellation, and reviewed provenance-labelled Next action decisions.
- fix(planning): rendered consent controls after last-page review state updates, so reaching the end immediately shows the neutral available action rather than a stale locked footer.
- feat(agents): added versioned Codex/Claude SDK/ACP preflight profiles, passive discovery, neutral executable/configuration trust previews, bounded owned version probes, and explicit version/authentication/adapter/control blockers without model requests or credential-store access.
- fix(platform): removed a Linux-only redundant device-ID cast while retaining macOS unsigned artifact identity semantics.
- feat(context): added persisted source ranges, conservative exclusions, exact payload previews, and source/retained-reference revalidation without claiming provider isolation.
- feat(execution): added explicit argv/shell approval, quota-backed owned-process execution, bounded sanitized output, and cancellation-aware task/form/quit transitions.
- feat(evidence): persisted execution journals and exposed stale, ambiguous, interrupted, truncated, and unavailable results without replaying commands.
- fix(ux): retained search and nested-overlay focus, pinned compact capture warnings, preserved below-minimum cancellation, and reported post-commit cleanup failures without fictional rollback.
- feat(repository): added bounded read-only repository inspection, immutable dirty baselines, raw-byte identities and diffs, unattributed external changes, and non-Git task preservation without invoking repository helpers.
- feat(storage): added reversible task archival, neutral scoped deletion and retention preview, before-storage credential masking, and configurable SQLite quotas while preserving failed-save drafts.
- feat(tasks): added durable project-scoped task cards, criteria and next actions, per-task drafts/navigation, committed timestamps, guarded switching, and explicit completion/reopen transitions with transactional schema migration.
- docs(distribution): recorded five successful native installation rows, each with ownership/upgrade/failure-preservation checks and 34 installed-binary terminal scenarios; separated the subsequent account-billing CI blocker from code failures.
- feat(storage): persisted project goals and selected forms through a bounded SQLite worker, correlated committed and failed revisions, preserved unsaved edits on failure, and added single-writer exclusion, transactional migration/crash recovery, and read-only export.
- fix(installer): restored the prior Windows executable from its backup even when ReplaceFile reported failure after moving it, and retained recovery files when rollback failed.
- feat(distribution): added Apache-2.0 native verification packages, checksum-first offline POSIX/PowerShell installation, ownership-protected replacement, and installed-binary lifecycle coverage; withheld public Release and remote bootstrap.
- feat(cli): changed the executable and command-line contract to `ev` while preserving project/cache identities.
- docs(platform): recorded completed section-A acceptance and five verified native core baselines, including 34 Windows ConPTY scenarios and qualified graphics/provider/distribution limits.
- fix(windows): repainted state-changed console frames to prevent indexed-color blank cells from retaining prior editor/overlay text, while keeping idle rendering event-driven.
- test(platform): added native ConPTY alternate-buffer restoration checks using preserved primary-screen contents instead of requiring an unrelayed external VT marker.
- fix(windows): composed displayed console graphemes without changing editable text and invalidated reflowed console buffers on resize before repainting.

## 2026-10-12

- test(platform): synchronized bounded ConPTY captures with queued output and ordered resize notifications, retained strict overlay restoration checks, and preserved exact transcript newlines.
- fix(windows): preserved combining/astral text and literal bracketed paste through a bounded single-owner console-input decoder, and restored the exact original input mode on every terminal exit path.
- build(rust): raised the minimum toolchain to Rust 1.90 to match the pinned image-rendering dependency graph.
- perf(ui): reused borrowed goal lines and untruncated header text during redraws while preserving pinned actions and bounded scrolling.
- ci(platform): added pinned native macOS/Linux/Windows build, test, Clippy, and real PTY/ConPTY lifecycle jobs with host-qualified evidence artifacts and owned-process cleanup.
- feat(companion): delivered the sanctuary, pinned nine-species artwork cache, image-derived cells and qualified native Kitty rendering, deliberate grid/list handoffs, linear keyboard navigation, bounded scrolling, and safe Unicode draft/exit interactions; fixed escaped-image row width and nonregular-asset startup hangs.
- docs(platform): planned native macOS, Linux, and Windows build/runtime/distribution gates; expanded the backlog to thirty-one tasks; decoupled local UX and storage from unavailable graphics/platform runners; tightened persistence, task lifecycle, retention, cancellation, and request-preview acceptance.
- docs(ux): specified focus, editing, accessibility, approval, cancellation, and recovery contracts; separated evolution roles from execution agents; planned capability-qualified Codex, Claude Agent SDK, and ACP integration with reviewed cross-agent handoffs and twenty-seven incremental tasks.
- docs(design): refined the companion journey, sanctuary composition, and twenty-one dependency-ordered tasks, including actual species artwork, native terminal images, and source-derived cell fallbacks.
- feat(tui): added the Rust evolution workbench shell with nine forms, responsive elemental themes, keyboard navigation, and Unicode-safe session-local goal editing.
- fix(terminal): avoided cursor-position queries during fullscreen initialization and restored terminal modes on normal, error, and panic exits.
