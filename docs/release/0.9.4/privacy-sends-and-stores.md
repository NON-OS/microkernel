# Privacy in 0.9.4: what NØNOS sends and stores

What the browser, a network join, the name service, Tor, Nym and Wi-Fi
send over the network and keep on disk, line by line. Each line is held by the test it names, under
`userland/`, on main. Every test here runs on a host machine: none of it
is booted yet, so each line reads not booted until a booted run shows it
([what still needs a booted run](booted-run-list.md)).

A line here says only what its test shows. Anything no test holds is left
out, even where the code may already do it.

## The browser: what it sends

| What the test shows | Test | Booted |
|---|---|---|
| The browser fetches nothing that the person or a page they opened did not ask for | `capsule_browser_proofs/src/fetch_proofs/first_start_tests.rs::nothing_is_fetched_of_the_browsers_own_accord` | not booted |
| A fresh tab holds nothing queued to send | `capsule_browser_proofs/src/fetch_proofs/first_start_tests.rs::a_fresh_tab_holds_nothing_to_send` | not booted |
| Only the person, or a page they opened, starts a navigation | `capsule_browser_proofs/src/fetch_proofs/first_start_tests.rs::only_the_person_or_a_page_they_opened_queues_a_navigation` | not booted |
| The network is first reached by a navigation, not before | `capsule_browser_proofs/src/fetch_proofs/first_start_tests.rs::the_network_is_first_looked_up_by_a_navigation` | not booted |
| Every connection is a navigation, its redirect, or the images, scripts, style sheets and fonts of the page itself | `capsule_browser_proofs/tests/privacy_inventory.rs::every_connection_is_one_the_person_or_their_page_asked_for` | not booted |
| The only hosts named in the code are the search engine, the shortcuts of the start page, fetched only when clicked, and names that are compared and never fetched | `capsule_browser_proofs/tests/privacy_inventory.rs::no_host_is_named_but_these_and_none_is_fetched_unasked` | not booted |
| A request to a third-party site carries no cookie | `capsule_browser_proofs/src/fetch_proofs/third_party_tests.rs::a_tracker_on_another_site_carries_no_cookie` | not booted |
| A cookie set without SameSite, or with a value the browser does not know, is held as Lax | `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::without_the_attribute_a_cookie_is_lax`, `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::a_value_it_does_not_know_is_lax` | not booted |
| A cookie with SameSite=None is taken as None only when it is also Secure, and as Lax otherwise | `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::none_is_taken_only_with_secure` | not booted |
| A link, form or script on another site sends no Strict cookie, and a Lax one only when it opens a page by GET in the whole tab; a form POST from another site sends neither | `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::a_navigation_from_another_site_carries_lax_and_never_strict`, `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::which_request_carries_which_kind`, `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::the_jar_holds_back_what_samesite_says` | not booted |
| Addresses you type, bookmarks, history and Reload count as your own visit, and a redirect chain that crossed sites stays cross-site for every later hop | `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::where_a_navigation_is_made_from`, `capsule_browser_proofs/src/fetch_proofs/same_site_tests.rs::every_navigation_says_who_started_it` | not booted |
| The browser asks Google for fonts only when the script of the page calls the font loader, not when a page only names it | `capsule_browser_proofs/src/browser/fetch/webfont_shim_tests.rs::the_call_shown_as_text_asks_nothing` | not booted |
| No request carries a Referer, an Origin or any header beyond the same few, in the same order | `capsule_browser_proofs/tests/no_referrer.rs::no_request_carries_a_header_beyond_the_few` | not booted |
| A request reads the same whatever page asked for it | `capsule_browser_proofs/tests/no_referrer.rs::a_request_reads_the_same_from_any_page` | not booted |
| No code of the browser writes a referrer | `capsule_browser_proofs/tests/no_referrer.rs::no_code_of_the_browser_writes_a_referrer` | not booted |
| A page reads only the fixed navigator and screen fields, with no plugins, battery, memory, canvas read-back, audio or font list | `nonos_qjs/tests/page.rs::a_page_sees_no_surface_beyond_the_fixed_fields_and_the_window` | not booted |

## The browser: what it keeps

| What the test shows | Test | Booted |
|---|---|---|
| The browser writes to disk only the record of the person (bookmarks, tab groups, reader and appearance settings, the search choice) and the files they downloaded | `capsule_browser_proofs/tests/privacy_inventory.rs::only_the_person_s_own_record_and_their_downloads_are_written` | not booted |
| No history and no list of downloads is written to disk | `capsule_browser_proofs/src/history_clear_tests.rs::nothing_of_history_or_downloads_is_written_to_disk` | not booted |
| A cookie a third-party site sets is not kept | `capsule_browser_proofs/src/fetch_proofs/third_party_tests.rs::a_third_party_response_keeps_nothing_and_a_page_sets_its_site` | not booted |
| A file a script of the page sent the tab to is listed and not saved: a download is written only when the person started the load | `capsule_browser_proofs/src/dl_words_tests.rs::a_file_a_script_sent_the_tab_to_is_listed_and_nothing_kept`, `capsule_browser_proofs/tests/privacy_inventory.rs::a_file_a_script_sent_the_tab_to_is_not_written` | not booted |
| The log of a browsing session names no site or address that was visited | `capsule_browser_proofs/src/fetch_proofs/session_log_tests.rs::a_browsing_session_logs_no_place_it_visited` | not booted |
| Log lines of the browser come only from the places the test lists | `capsule_browser_proofs/src/fetch_proofs/session_log_tests.rs::the_log_is_written_in_these_places_only` | not booted |
| Clear history takes every kind of entry it lists | `capsule_browser_proofs/src/history_clear_tests.rs::clearing_takes_every_kind_and_says_so` | not booted |
| What Clear history lets go is wiped to zeros first: the visits, each way back, the page loads kept, the hosts remembered and the copy of the reader | `capsule_browser_proofs/src/history_clear_tests.rs::what_clear_history_lets_go_is_wiped_to_zeros_first` (5b0796b297) | not booted |
| The copy of a page the reader kept goes with history once the reader is closed | `capsule_browser_proofs/src/history_clear_tests.rs::the_readers_copy_of_a_page_left_goes_with_history` | not booted |
| Clear all takes history, every cookie jar and the list of downloads | `capsule_browser_proofs/src/fetch_proofs/clear_all_tests.rs::clear_all_takes_history_every_cookie_and_the_list` | not booted |
| Clear all wipes to zeros every byte of a download still waiting to be saved, so it is never written | `capsule_browser_proofs/src/fetch_proofs/clear_all_tests.rs::a_waiting_save_is_wiped_to_zeros` (18143eb59e) | not booted |
| After Clear all and a restart, nothing of a visited site can be read back, on disk or in memory | `capsule_browser_proofs/tests/clear_restart.rs::after_clear_all_and_a_restart_nothing_of_the_site_is_read_back` | not booted |

## Joining a network

| What the test shows | Test | Booted |
|---|---|---|
| A DHCP request sends no host name, vendor class or client id: only what a lease needs | `dhcp_proofs/src/names_tests.rs::a_discover_and_a_request_name_nothing_of_the_machine` | not booted |

## Names: what is looked up, and where

| What the test shows | Test | Booted |
|---|---|---|
| The name service uses no public resolver of its own | `dns_proofs/src/tests/no_resolver.rs::net_dns_starts_with_no_resolver_of_its_own` | not booted |
| With no resolver named by the network, a lookup is refused and nothing is sent | `dns_proofs/src/tests/no_resolver.rs::with_no_resolver_a_lookup_is_refused_and_nothing_is_sent` | not booted |
| The resolver comes only from the DHCP lease of the network | `dns_proofs/src/tests/no_resolver.rs::a_lookup_with_no_resolver_asks_the_lease_again_within_a_bound` | not booted |
| A `.onion` name never goes to a resolver | `dns_proofs/src/tests/onion.rs::an_onion_name_is_nxdomain_with_no_query_sent` | not booted |
| A page on Tor asks no resolver | `capsule_browser_proofs/src/fetch_proofs/dns_words_tests.rs::a_page_on_tor_asks_no_resolver_whatever_one_would_say` | not booted |
| A failed lookup is asked once, of the name service only, and never handed to another resolver | `capsule_browser_proofs/src/fetch_proofs/dns_words_tests.rs::each_failure_is_said_as_itself_after_one_ask_of_net_dns` | not booted |

## Tor and Nym

Tor and Nym start at every boot, not when a person first chooses them:
init starts both transports in every image that carries them
(`src/userspace/init/spawn_plan/network/spawn.rs`), before any app asks.
No host test holds this; the test-image row `route-capture`
(`tools/nonos_test_image/rows.toml`) expects, on a fresh boot, the Nym
gateway bound and Tor up, and it has not run on a booted image yet. Starting
them only when needed waits for a ruling and a landed commit.

| What the test shows | Test | Booted |
|---|---|---|
| On the Nym route, a name reaches the exit as the name it was asked by, not resolved first | `capsule_socks5_proofs/src/name_route_tests.rs::a_name_reaches_the_exit_as_the_name_it_was_asked_by` | not booted |
| The Nym route never asks the name service | `capsule_socks5_proofs/src/name_route_tests.rs::the_nym_path_never_asks_the_name_service` | not booted |
| No anonymous route (the SOCKS front end, Nym, Tor) asks the local resolver | `capsule_socks5_proofs/tests/quiet_paths.rs::no_anonymous_route_asks_the_local_resolver` | not booted |
| No anonymous route keeps anything on disk or in the event log | `capsule_socks5_proofs/tests/quiet_paths.rs::no_anonymous_route_keeps_anything_on_disk` | not booted |
| The only fixed addresses on those routes are the directory authorities of Tor, the Nym API and the first nodes Nym starts from | `capsule_socks5_proofs/tests/quiet_paths.rs::the_only_fixed_addresses_are_the_networks_own_directories_and_first_hops` | not booted |

## Wi-Fi

| What the test shows | Test | Booted |
|---|---|---|
| On Intel Wi-Fi, scans only listen: no probe goes on the air except for a network the person marked hidden, so the name of no saved network is broadcast | `iwlwifi_proofs/src/serve_tests/quiet.rs::sweeps_and_hunts_ask_only_for_passive_scans_and_queue_nothing` | not booted |
