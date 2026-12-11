# shell_trusted_proofs

Host-runnable proofs for the desktop shell half of the trusted path, on the
the rule files of shell (`../capsule_desktop_shell/src/state/`):

| Tests | What they hold |
|---|---|
| `attention_tests` | Ctrl+Alt+Delete opens the prompt of the system from anywhere but the hidden screen, the prompt hides the screen or goes back, and only the chord shows it again (`attention.rs`) |
| `band_tests` | the chrome is in the trusted band of the compositor exactly while a prompt, the system prompt or the hidden screen is up, and every move places before it takes (`trusted_rule.rs`) |
| `router_tests` | input is believed from the router the registry names alone; a window posing as it is refused; a restarted router is believed and its old pid is not; the router token comes only with a frame it believes (`input_source_rule.rs`) |
| `power_off_tests` | a power off is sent only on the Power Off of the router to a confirmation that is up, at most once per confirmation, over every sequence of up to ten asks and answers; its failure fits a toast (`power_off.rs`) |
| `power_off_frame_tests` | the 20-byte request to `power.off`, and that no answer is ever read as a power off (`../power_off_client/frame.rs`) |
| `trust_ask_tests`, `trust_prompt_tests` | ASK_TRUST_KEY is refused unless the Marketplace sends a 32-byte key, a printable name of 1 to 64 bytes and a `community.` listing id while no prompt is up; the prompt names the key as the Marketplace card does; no key approves it; Trust sends the market exactly the key; the toasts it leaves (`trust_ask.rs`, `trust_words.rs`) |
| `review_ask_tests` | ASK_REVIEW is refused unless the Marketplace sends a listing id, 1 to 5 stars and one line of words the review format takes while no prompt is up; Post sends the market exactly what the prompt showed; the words of each answer (`review_ask.rs`, `review_words.rs`) |
| `sealed` (doctests) | the router token and the permission to send cannot be built outside their modules, and the permission is used up by one send |

Run: `cargo test` in this directory.
