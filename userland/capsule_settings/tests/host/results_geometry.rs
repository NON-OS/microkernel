#[path = "../../src/settings/ui/metrics.rs"]
mod metrics;
#[path = "../../src/settings/ui/results_geom.rs"]
mod results_geom;

use metrics::metrics;
use results_geom::*;

fn main() {
    let m = metrics();
    let (card_head_h, row_h, head) = (m.card_head_h, m.row_h, m.head_h);
    assert_eq!(card_y(head), m.pane_pad_top + m.head_h, "card follows the page header");
    assert_eq!(row_y(0, head), card_y(head) + card_head_h, "first result follows the card header");
    assert_eq!(card_h(0), card_h(1), "an empty result set still draws a card body");

    for n in 1..40usize {
        assert_eq!(card_h(n), card_head_h + row_h * n as u32, "card_h({})", n);
        assert_eq!(
            row_y(n - 1, head) + row_h,
            card_y(head) + card_h(n),
            "last row must end the card"
        );
        for scroll in [0u32, 7, row_h, 500] {
            for i in 0..n {
                let top = row_y(i, head) as i32 - scroll as i32;
                assert_eq!(
                    index_at(top, scroll, n, head),
                    Some(i),
                    "top of row {} at scroll {}",
                    i,
                    scroll
                );
                let bottom = top + row_h as i32 - 1;
                assert_eq!(index_at(bottom, scroll, n, head), Some(i), "bottom of row {}", i);
            }
            let above = row_y(0, head) as i32 - scroll as i32 - 1;
            assert_eq!(index_at(above, scroll, n, head), None, "click above the first row");
            let below = row_y(n - 1, head) as i32 - scroll as i32 + row_h as i32;
            assert_eq!(index_at(below, scroll, n, head), None, "click below the last row");
        }
    }

    assert_eq!(max_scroll(1, u32::MAX, head), 0, "a tall view never scrolls");
    assert!(max_scroll(40, 400, head) > 0, "forty results must scroll in a 400px view");
    assert_eq!(content_h(0, head), card_y(head) + card_h(0) + m.card_gap, "content_h");

    println!("[RESULTS-GEOM] PASS");
}
