// Local probe, 3 Dec 2026. Not part of michaelsutton/kaspa-ots-chain.
// Inserted into src/bin/receive_vault/tests.rs at kaspa-ots-chain 1ceab424
// and run with:
//   cargo test --locked --bin receive-vault -- allowance_can_be_paid_to_a_third_output_instead_of_the_fee
// Result: ok. The checkout was restored afterward.
//
// The names come from receive-vault.rs in that repository.

#[test]
fn allowance_can_be_paid_to_a_third_output_instead_of_the_fee() -> Result<()> {
    let builder = TxBuilder::new(artifact())?;
    let key = SigningKey::from_seed([0xc1; 32]);
    let next = [0xc2; 32];
    let vault = genesis(&builder, 0xc3, link(next, key.public_key()))?;
    let allowance = 40_000_000;
    let intent = Intent::sign(
        &vault,
        key,
        next,
        Mode::Direct,
        versioned_spk(&ordinary_spk()),
        allowance,
    )?;
    let sponsor = Funding::fixture(0xc4, 2_000_000_000);
    let context = intent
        .append_outputs(
            vault.append(sponsor.append(TxContext::new()), intent.call()),
            &vault,
            1,
        )?
        .output(ordinary_spk(), None, allowance)
        .output(ordinary_spk(), None, sponsor.entry.amount - FEE);
    let redirected = Executed::build(
        &builder,
        &context,
        vec![sponsor.entry.clone(), vault.output.utxo.clone()],
    )?;
    let fee = |p: &Executed| {
        p.entries.iter().map(|e| e.amount).sum::<u64>()
            - p.tx.outputs.iter().map(|o| o.value).sum::<u64>()
    };
    assert_eq!(fee(&redirected), FEE);
    assert_eq!(redirected.tx.outputs.len(), 4);
    assert_eq!(redirected.tx.outputs[2].value, allowance);
    let honest = build_batch(&builder, &[Leg::payment(&vault, &intent)], Some(&sponsor))?;
    assert_eq!(fee(&honest), FEE + allowance);
    assert_eq!(
        redirected.tx.inputs[1].signature_script,
        honest.tx.inputs[1].signature_script,
    );
    Ok(())
}
