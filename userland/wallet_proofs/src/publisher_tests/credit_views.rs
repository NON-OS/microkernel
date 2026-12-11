// NONOS Operating System (AGPL-3.0-or-later)
//! Credit reads belong to one account and one network.

#[path = "../../../capsule_wallet_nonos/src/wallet/publish/views.rs"]
mod views;

#[test]
fn reads_only_update_the_selected_contract_and_owner() {
    let owner = [3; 20];
    let chain = 31337;
    let mut v = views::Views { chain_id: chain, account: owner, ..Default::default() };
    assert!(v.took(15, vec![[1; 32]]));
    assert!(v.took(22, vec![[2; 32]]));
    let current = v.for_account(chain, &owner).unwrap();
    assert_eq!(current.sale_credit, Some([1; 32]));
    assert_eq!(current.escrow_credit, Some([2; 32]));
    assert!(v.for_account(chain + 1, &owner).is_none());
    assert!(v.for_account(chain, &[4; 20]).is_none());
    assert!(!v.took(15, vec![]));
    assert!(!v.took(22, vec![[0; 32]; 2]));
    assert_eq!((v.sale_credit, v.escrow_credit), (None, None));
    assert!(!v.took(99, vec![[3; 32]]));
    assert!(v.allowance.is_none());
}

#[test]
fn the_next_view_uses_its_owner_and_retry_deadline() {
    use super::fixture::{entry, K, ME};
    use nonos_marketplace_abi::SettleMode;
    let e = entry(SettleMode::Escrow);
    let v = views::Views { chain_id: 31337, account: ME, next_ms: 10, ..Default::default() };
    assert!(v.next(&K, &e, &ME, 9).is_none());
    assert!(v.next(&K, &e, &[0; 20], 10).is_none());
    let ask = v.next(&K, &e, &ME, 10).unwrap();
    assert_eq!((ask.chain_id, ask.view), (31337, 30));
}

#[test]
fn the_bond_read_rejects_truncated_and_extended_replies() {
    let mut views = views::Views::default();
    for count in [0, 4, 6] {
        assert!(views.took(30, vec![[1; 32]; 5]));
        assert!(!views.took(30, vec![[1; 32]; count]));
        assert!(views.bond.is_none());
    }
}
