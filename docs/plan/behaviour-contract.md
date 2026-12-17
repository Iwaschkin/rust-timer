# Pomodoro timer: behaviour contract

Reader: the agent implementing `pomodoro`. This is the source of truth for tests.

Provider contracts: none. The program talks to no external service; the terminal
is a local resource owned as described in the plan.

Notation. `L` is the length of the current phase. `N` is the `--every` value.
`W`, `S` and `B` are a work phase, a short break and a long break. A reading is
a monotonic clock instant.

## Command line

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| C01 | no arguments | work 25 min, short break 5 min, long break 15 min, a long break after every 4th work phase | `defaults_are_classic_pomodoro` |
| C02 | `--work 1`, `--work 99`, `--short 1`, `--long 99`, `--every 1`, `--every 99`, `--work 025`, `--work=50` | accepted as 1, 99, 1, 99, 1, 99, 25 and 50 | `accepts_bounds_and_leading_zeros` |
| C03 | `--work 0`, `--short 100`, `--long abc`, `--every -1`, `--work ""`, `--work " 5"` | clap's error on stderr naming the flag and the rejected value, with the range 1 to 99 from the value's own check; exit 2; stdout empty | `rejects_out_of_range_or_non_numeric` |
| C04 | a flag as the last argument, such as `--work` | clap's error on stderr naming the flag and saying a value is required; exit 2; stdout empty | `rejects_missing_value` |
| C05 | `--wrok 5`, or a bare `5` | clap's error on stderr naming the unexpected argument, and `--work` as the near miss for `--wrok`; exit 2; stdout empty | `rejects_unknown_argument` |
| C06 | `--work 10 --work 20` | clap's error on stderr saying `--work` cannot be used more than once; exit 2; stdout empty | `rejects_repeated_flag` |
| C07 | an argument that is not valid Unicode, on Linux and on Windows | clap's error on stderr; exit 2; no panic | `rejects_non_unicode_argument` |
| C08 | `-h` or `--help`, with valid arguments or before any invalid one | clap's help on stdout: every flag with its range or values and its default, then the keys; stderr empty; exit 0; works without a terminal | `help_prints_usage` |
| C09 | valid arguments, stdout not a terminal | one line on stderr saying an interactive terminal is required; exit 1; stdout empty, so no escape sequence was written | `refuses_non_terminal_stdout` |
| C10 | invalid arguments, stdout not a terminal | the argument error is reported; exit 2 | `argument_errors_precede_terminal_check` |
| C11 | `--work 0 --wrok 5`, two wrong arguments | one error is reported and nothing runs; exit 2 | `stops_at_one_argument_error` |
| C12 | `--color` with `auto`, `truecolor`, `256`, `16` or `none` | accepted; without the flag, `auto` | `accepts_appearance_choices` |
| C13 | `--glyphs` with `auto`, `emoji`, `symbols` or `ascii` | accepted; without the flag, `auto` | `accepts_appearance_choices` |
| C14 | `--motion` with `on` or `off` | accepted; without the flag, `on` | `accepts_appearance_choices` |
| C15 | `--color 8`, `--glyphs fancy`, `--motion maybe` | clap's error on stderr naming the flag, the rejected value and the possible values; exit 2; stdout empty | `rejects_unknown_choice` |
| C16 | `--version` or `-V` | print the application name and Cargo version on stdout and exit 0, even without a terminal. Help lists the version flag | `version_works_without_a_terminal`, `help_prints_usage` |

## Timer

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| T01 | the program starts | phase W, round 1 of N, running, remaining `L`, progress 0 | `starts_running_first_work_phase` |
| T02 | running, a reading `t` after the start with `t < L` | remaining `L − t` | `remaining_counts_down` |
| T03 | running, the same total time elapsing in one step or in 1,000 uneven steps | identical remaining time | `uneven_ticks_do_not_drift` |
| T04 | a reading earlier than the phase start | remaining `L`, progress 0, no panic | `clock_before_start_reads_as_no_elapsed_time` |
| T05 | running; space; any time passes; space | pausing freezes remaining; the paused phase shows Paused; resuming counts down from the frozen value | `pause_freezes_remaining` |
| T06 | running, and a reading at or after the phase end | the phase end is reported exactly once; the next phase is loaded at full length and shows Ready, not running | `phase_end_reported_once` |
| T07 | N = 4, then N = 1, phases ended one after another | N = 4: W1 S W2 S W3 S W4 B W1 …; N = 1: W1 B W1 B … | `cycle_follows_long_break_interval` |
| T08 | any phase, whether running, paused or Ready; `s` | the next phase in the cycle, at full length, Ready; no phase end is reported, so no bell | `skip_moves_to_next_phase_silently` |
| T09 | running, next reading 3 hours after the phase end | exactly one phase end; the following phase is Ready at full length | `late_reading_ends_only_one_phase` |
| T10 | running, phase end passed but not yet observed; space | the phase end is reported first; space then starts the next phase | `command_after_phase_end_applies_to_next_phase` |
| T11 | Ready; space | running, counting down from full length | `space_starts_ready_phase` |
| T12 | a deadline is due when a key arrives | space starts the successor, `s` skips it, either with one bell for the expired phase and only the final state shown. Quit exits immediately without a tick | `skip_at_deadline_applies_to_the_waiting_break`, `deadline_keys_publish_only_the_resulting_phase` |

## Screen

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| D01 | remaining 25:00.000, 24:59.001, 24:59.000, 0:00.001, 0:00.000, 99:00.000 | the time shown as `25:00`, `25:00`, `24:59`, `00:01`, `00:00`, `99:00` | `remaining_label_rounds_up_to_whole_seconds` |
| D02 | elapsed 0, `L/2`, `L`; a reading before the start; a reading 3 hours after the end | progress 0, 0.5, 1, 0, 1; progress is never outside 0 to 1 | `progress_stays_within_unit_interval` |
| D03 | a 60 × 10 terminal | the frame shows the phase name (`Work`, `Short break` or `Long break`), the state (`Running`, `Paused` or `Ready`), `Round k of N`, the bar with its label, and the key help | `frame_shows_phase_state_round_and_keys` |
| D04 | terminals of 0 × 0, 1 × 1, 10 × 3 and 30 × 8, in every state, with and without the Ready popup | a frame is drawn; no panic | `renders_in_tiny_terminals` |
| D05 | the break after W2 with N = 4, and the long break | `Round 2 of 4` and `Round 4 of 4`; a break shows the round it follows | `break_shows_round_it_follows` |
| D06 | running or paused at 80 × 24 or larger | Afterglow with large shadowed pixel digits, a lookout, the phase and state, the round, elapsed and total time, percentage, bar, keys and configured next phase | `large_layout_shows_afterglow_and_next_phase`, `pixel_clock_shows_the_same_time_at_both_scales`, `next_phase_uses_custom_cycle_and_lengths` |
| D07 | running or paused at least 48 × 16 and below the large size | the landscape, smaller pixel clock, round, phase, state, progress and keys. From 18 rows, show elapsed and total time too | `medium_layout_fits_clock_progress_and_keys`, `pixel_clock_shows_the_same_time_at_both_scales` |
| D08 | smaller than the medium size | the compact layout: phase, state, `MM:SS` as text, the bar and the keys | `compact_layout_keeps_essentials` |
| D09 | phase progress p over w columns | a thin gradient fills floor(p·w) columns with a bright tip on the next column. In monochrome a line marks the empty track. The compact bar fills in eighths of a cell | `horizon_progress_has_a_bright_tip_and_a_monochrome_track`, `gradient_bar_fills_by_eighths` |
| D10 | a landscape with motion enabled | the sky, clouds, stars and reflections follow the phase clock. In the last fifth of work, eight lights come on in sequence across the lake. Pause freezes the scenery and resume continues from the same instant | `landscape_tracks_phase_time_and_respects_motion`, `nightfall_lights_the_shore_in_the_last_fifth_of_work` |
| D11 | running or paused at 80 × 32 or larger with room for each cycle segment | the ribbon shows 2N segments in proportion to their lengths. Passed phases are filled and the current one fills as it runs | `ribbon_shows_the_cycle` |
| D12 | Ready | an amber caption announces the loaded phase above its clock. The landscape footer replaces progress and Next with a centred Space prompt naming that phase, then skip and quit. Starting restores progress. Compact windows keep the popup and keys | `ready_announces_next_phase`, `ready_footer_focuses_on_the_loaded_phase_until_started` |
| D13 | Paused | the state reads Paused and the clock dims | `paused_screen_dims_the_clock` |
| D14 | Ready after expiry or skip, including successive skips | the notice says “Time's up” after expiry and “Phase skipped” after a skip. The last advance determines the heading until the phase starts | `notice_explains_the_last_advance_until_started`, `rapid_keys_keep_popup_and_signals_in_step` |
| D15 | running, paused or Ready at 36 × 10 | space offers pause, resume or start respectively. Skip and quit stay visible | `compact_keys_show_the_current_space_action_and_quit` |
| D16 | any fraction of a second into a phase | elapsed labels count completed seconds. Together with the rounded-up countdown they add up to the phase length, including while paused | `elapsed_label_counts_completed_seconds_even_when_paused` |
| D17 | Afterglow landscape | a cat visits the lookout in work round two at 80 × 24 or larger. Fireflies glow in the final fifth of work. The boat crosses during a short break. A shooting star appears once halfway through a long break. Pause freezes the scene and motion off keeps the opening positions | `lookout_cat_visits_round_two_and_blinks`, `cat_stands_out_against_the_sky_in_sixteen_colours`, `fireflies_glow_only_at_nightfall`, `sailboat_crosses_the_lake_over_the_configured_break`, `shooting_star_crosses_once_at_mid_break`, `landscape_details_use_only_phase_time` |

## Colour

The palette is designed in 24-bit colour. A tier decides what the terminal
receives.

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| P01 | no `--color` flag, and the first matching environment in this order: `NO_COLOR` set and not empty; `TERM=dumb`; `COLORTERM` containing `truecolor` or `24bit`; `WT_SESSION` set; a Windows console with VT output; `TERM` containing `256`; anything else | tiers none, none, truecolor, truecolor, truecolor, 256, 16; an empty `NO_COLOR` is ignored | `color_depth_follows_environment` |
| P02 | `--color` with a tier, whatever the environment, including `NO_COLOR` | the flag's tier | `color_flag_overrides_environment`, `backend_emits_the_selected_colours_even_if_disabled_at_entry` |
| P03 | text and borders in truecolor and 256 colours | text contrast at least 4.5:1 and borders at least 3:1 (WCAG 2.2). Text styles leave the surrounding sky intact | `palette_meets_contrast_targets`, `landscape_labels_keep_contrast`, `label_styles_do_not_repaint_the_sky` |
| P04 | any frame in the 256 tier, effects included | every colour is `Indexed` 16 to 255 or `Reset`; none is RGB | `frames_quantize_to_256` |
| P05 | any frame in the 16 tier | every colour is a named ANSI colour or `Reset` | `frames_quantize_to_16` |
| P06 | any frame in tier none | every foreground, background and underline colour is `Reset`, and bold and other modifiers stay | `no_color_keeps_modifiers` |
| P07 | any frame in the truecolor, 256 or 16 tier | every cell's background is painted; none is `Reset` | `background_is_painted` |
| P08 | the three phases | each has its own name and glyph. Work has a striped sun, short breaks a crescent and long breaks a full moon. Compact borders also differ by phase | `phases_differ_beyond_colour` |

## Glyphs

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| G01 | no `--glyphs` flag, and the first match of: `TERM` is `linux` or `dumb`; Windows with neither `WT_SESSION` nor `TERM_PROGRAM`; anything else | tiers ascii, symbols, emoji; the flag, when given, wins | `glyph_tier_follows_environment` |
| G02 | every glyph of the emoji tier | a single code point, with no U+FE0F or U+200D, that ratatui measures as 2 cells | `emoji_glyphs_are_wide_and_single` |
| G03 | every glyph of the symbols and ascii tiers | 1 cell each; the ascii tier is ASCII only | `fallback_glyphs_are_narrow` |

## Motion

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| E01 | `--motion on`, at start | an intro effect runs, and finishes within 1.5 s | `intro_effect_finishes` |
| E02 | a phase ends and the next waits | the Ready notice enters with an effect. Its amber caption or compact border pulses with a period of at least 1.5 s until a key acts | `alert_pulse_is_slow_enough`, `pulse_touches_only_the_alert_colour` |
| E03 | the loop choosing its next wake-up | 33 ms while an effect runs, otherwise the next whole second of the time left and never more than 250 ms. Subtract time already spent on the frame and poll without blocking if overdue | `wake_interval_follows_effects`, `slow_draw_does_not_delay_a_due_bell_until_after_quit` |
| E04 | `--motion off` | no effect runs and the landscape keeps its opening light and positions | `motion_off_runs_no_effects`, `landscape_tracks_phase_time_and_respects_motion` |
| E05 | any effect at any terminal size, 0 × 0 included | no panic | `effects_render_in_tiny_terminals` |

## Terminal integration

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| I01 | running, paused or ready | the window title is the phase glyph, `MM:SS` and the phase name while it counts, or the bell glyph, the phase name and "ready" while it waits; either ends with a dash and `pomodoro`; written only when its text changes | `title_follows_timer` |
| I02 | a terminal known to show OSC 9;4 progress: `WT_SESSION` set, `TERM_PROGRAM=vscode`, `TERM=xterm-kitty`, or `VTE_VERSION` at least 8000 | state 1 with the percentage while running, 4 while paused, 3 while ready; written when it changes and at least every 10 s | `progress_follows_state` |
| I03 | any other terminal | no OSC 9;4 is written | `progress_only_on_known_terminals` |
| I04 | every exit path | before raw mode ends: progress cleared with state 0, the title set to `pomodoro`, then the saved title restored where the terminal keeps a title stack; so no stopped countdown is left in the title | `finish_clears_progress_and_title`, and review of the finish path |

## Keys

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| K01 | a key press of space; `s` or `S`; `q`, `Q`, Esc or Ctrl-C | start or pause; skip; quit | `keys_map_to_commands` |
| K02 | a key release or key repeat of any key in K01 | no command | `ignores_key_release_and_repeat` |
| K03 | `c` without Ctrl, Ctrl-S, any other key, mouse, focus, paste and resize events | no command | `unbound_input_is_ignored` |

## Terminal lifecycle

| ID | Given | Then | Evidence |
| --- | --- | --- | --- |
| M01 | quitting with `q`, Esc or Ctrl-C | normal screen back, cursor visible, typed characters echo again; exit 0 | manual check on Windows Terminal and one Linux terminal |
| M02 | a terminal read or write failure while running | stop the loop immediately, attempt restoration, then report the failed step and cause on stderr and exit 1 | `run_error_names_step_then_cause`, `failed_bell_stops_before_another_frame_or_input` and review of the finish path |
| M03 | a phase ends | the terminal sounds the one bell pomodoro writes (M09) | manual check, same terminals as M01, recording the terminal's bell setting |
| M04 | the window is resized while running | the next frame fills the new size | manual check, same terminals as M01 |
| M05 | clearing title and progress or restoring the terminal fails | attempt both in order. Report each failed step and cause on stderr after any run error, one line per failure. Exit 1 | `restore_failure_follows_run_failure`, `failed_farewell_still_restores_and_preserves_each_cause` and review of the session's finish path |
| M06 | the demonstrator in Windows Terminal | colours, emoji, pixel digits, landscape, effects, title and taskbar progress look as designed | manual check by the owner |
| M07 | the demonstrator in VS Code's terminal | the same, with emoji aligned; the title and progress only if the tab title settings include them | manual check by the owner |
| M08 | the demonstrator in a Linux terminal | the same as M06, as far as that terminal supports | manual check by the owner |
| M09 | a running phase reaches its end, including after a pause longer than the phase | the loop writes exactly one bell, at the phase end, and the next phase waits; paused time does not count | `loop_rings_one_bell_at_phase_end` |

## Value distinctions

| ID | Value | Valid values | Routes in | Invariant and reason | Evidence |
| --- | --- | --- | --- | --- | --- |
| V01 | Phase length | whole minutes 1 to 99 | defaults; the `--work`, `--short` and `--long` values | never zero, so progress is always defined; two digits of minutes on screen | `defaults_are_classic_pomodoro`, `accepts_bounds_and_leading_zeros`, `rejects_out_of_range_or_non_numeric`; review: private field, fallible construction is the only route |
| V02 | Long-break interval `N` | 1 to 99 | default; the `--every` value | never zero, so the cycle always contains a work phase | as V01 |
| V03 | Round `k` | 1 to `N` | timer transitions only | the work phase's position in the cycle; never grows past `N` | `cycle_follows_long_break_interval`, `break_shows_round_it_follows` |
| V04 | Progress | 0 to 1 inclusive | computed from elapsed time and phase length only | bar lengths and the setting sun stay within the scene | `progress_stays_within_unit_interval` |
| V05 | Elapsed time | 0 to `L` | clock readings passed to timer operations | never exceeds `L`, whatever the reading | `late_reading_ends_only_one_phase`, `clock_before_start_reads_as_no_elapsed_time` |
| V06 | Timer state | Running, Paused, Ready | start, space, `s`, phase end | transitions as T05, T06, T08, T10–T12. Only Ready carries the reason for waiting | the tests of those rows and D14 |
| V07 | Phase | W, S, B | timer transitions only | order as T07 | `cycle_follows_long_break_interval` |
| V08 | Command | start or pause, skip, quit | key presses only | mapping as K01 to K03 | the tests of those rows |
| V09 | Colour tier | truecolor, 256, 16, none | `--color`, or detection as P01 | every drawn colour passes through the tier before it reaches the terminal | `frames_quantize_to_256`, `frames_quantize_to_16`, `no_color_keeps_modifiers` |
| V10 | Glyph tier | emoji, symbols, ascii | `--glyphs`, or detection as G01 | every glyph comes from the tier's table | `emoji_glyphs_are_wide_and_single`, `fallback_glyphs_are_narrow` |
| V11 | Motion | on, off | `--motion` | with off, no effect is ever started | `motion_off_runs_no_effects` |

Prohibition sentences without an ID: 0.
