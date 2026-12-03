// Local probes, 3 Dec 2026. Not part of michaelsutton/kaspa-ots-chain.
// Names come from src/bin/receive-vault.rs at commit 1ceab424.
// Engine: kaspa-txscript 2.2.0. Nothing was broadcast.
// The clone was restored afterward.
//
// Unpatched contract, these shapes verified:
//
//   one vault input, allowance 40_000_000
//   honest build_batch fee == 40_000_000
//   extra ordinary output of 40_000_000, fee == 0
//   the two vault signature scripts were equal
//   command:
//     cargo test --locked --bin receive-vault -- self_funded_allowance_moves_to_an_extra_output_with_one_input
//   result: ok
//
//   attacker input of 5_000_000, extra output of 40_000_000, fee == 5_000_000
//   vault signature script equal to the honest one-input witness
//   result: ok
//   5_000_000 is above the default relay floor that harness printed
//   for the self-funded fixture, about 2_000_000 sompi
//
// Patched with probe/fee-bound.ag:
//
//   cargo test --locked --bin receive-vault -- --skip checked_in
//   8 passed, 1 filtered (the checked-in SilverScript compare)
//   fee 0 redirect:
//     input 0 script failed: script ran, but verification failed
//   sponsor allowance 80_000_000, sponsor fee left at 50_000_000:
//     input 1 script failed: script ran, but verification failed
//   honest fee for that intent: 130_000_000
//   flat extraction still verified:
//     attacker input 40_000_000, output 40_000_000, fee 40_000_000
//     vault signature script equal to the honest one-input witness
//   upstream zero-allowance fee bump still verified
//   scenario still verified: top-up, two vaults, receipt, credit, self-paid
//
//   relayable redirect (fee 5_000_000, output 40_000_000) on the patched script:
//     cargo test --locked --bin receive-vault -- relayable_fee_below_the_allowance_fails_the_fee_bound
//     result: ok, and the error text contains
//     "script ran, but verification failed"
//
// Patched self-funded print from that scenario:
//   live redeem 7534 bytes (upstream 7073)
//   transient mass 39964 (upstream 38120)
//   empty-block quotient 25 (upstream 26)
//   receipt claim stayed 135 bytes

fn fee_of(tx: &Transaction, entries: &[UtxoEntry]) -> u64 {
    entries.iter().map(|e| e.amount).sum::<u64>() - tx.outputs.iter().map(|o| o.value).sum::<u64>()
}

#[test]
fn fee_bound_rejects_a_self_funded_redirect_and_keeps_the_honest_fee() -> Result<()> {
    let builder = TxBuilder::new(artifact())?;
    let key = SigningKey::from_seed([0xd1; 32]);
    let next = [0xd2; 32];
    let vault = genesis(&builder, 0xd3, link(next, key.public_key()))?;
    let allowance = 40_000_000;
    let intent = Intent::sign(
        &vault,
        key,
        next,
        Mode::Direct,
        versioned_spk(&ordinary_spk()),
        allowance,
    )?;
    let honest = build_batch(&builder, &[Leg::payment(&vault, &intent)], None)?;
    assert_eq!(honest.tx.inputs.len(), 1);
    assert_eq!(fee_of(&honest.tx, &honest.entries), allowance);

    let stolen = intent
        .append_outputs(vault.append(TxContext::new(), intent.call()), &vault, 0)?
        .output(ordinary_spk(), None, allowance);
    let rejected = Executed::build(&builder, &stolen, vec![vault.output.utxo.clone()]);
    let text = match rejected {
        Ok(_) => panic!("a zero fee must fail the allowance check"),
        Err(err) => err.to_string(),
    };
    eprintln!("self-funded redirect reject: {text}");
    assert!(!text.is_empty(), "the VM reject needs a visible reason");

    // The same witness still verifies when the assembler pays an equal fee
    // from a new input and takes the allowance as an ordinary output.
    // Profit is zero. The signed debit still leaves the vault.
    let attacker = Funding::fixture(0xd4, allowance);
    let flat = intent
        .append_outputs(
            vault.append(attacker.append(TxContext::new()), intent.call()),
            &vault,
            1,
        )?
        .output(ordinary_spk(), None, allowance);
    let flat = Executed::build(
        &builder,
        &flat,
        vec![attacker.entry.clone(), vault.output.utxo.clone()],
    )?;
    assert_eq!(flat.tx.inputs.len(), 2);
    assert_eq!(flat.tx.outputs[2].value, allowance);
    assert_eq!(fee_of(&flat.tx, &flat.entries), allowance);
    assert_eq!(
        flat.tx.inputs[1].signature_script,
        honest.tx.inputs[0].signature_script
    );
    Ok(())
}

#[test]
fn relayable_fee_below_the_allowance_fails_the_fee_bound() -> Result<()> {
    let builder = TxBuilder::new(artifact())?;
    let key = SigningKey::from_seed([0xd6; 32]);
    let next = [0xd7; 32];
    let vault = genesis(&builder, 0xd8, link(next, key.public_key()))?;
    let allowance = 40_000_000;
    let intent = Intent::sign(
        &vault,
        key,
        next,
        Mode::Direct,
        versioned_spk(&ordinary_spk()),
        allowance,
    )?;
    let honest = build_batch(&builder, &[Leg::payment(&vault, &intent)], None)?;
    // Above the default relay floor this harness printed for the self-funded
    // fixture (about 2_000_000 sompi). The script itself does not know that floor.
    let miner_fee = 5_000_000;
    let attacker = Funding::fixture(0xd9, miner_fee);
    let context = intent
        .append_outputs(
            vault.append(attacker.append(TxContext::new()), intent.call()),
            &vault,
            1,
        )?
        .output(ordinary_spk(), None, allowance);
    let built = Executed::build(
        &builder,
        &context,
        vec![attacker.entry.clone(), vault.output.utxo.clone()],
    );
    let text = match built {
        Ok(_) => panic!("a relayable fee below the allowance must fail the bound"),
        Err(err) => err.to_string(),
    };
    assert!(
        text.contains("script ran, but verification failed"),
        "unexpected reject: {text}"
    );
    assert_eq!(fee_of(&honest.tx, &honest.entries), allowance);
    Ok(())
}

#[test]
fn fee_bound_rejects_a_sponsor_redirect_larger_than_the_sponsor_fee() -> Result<()> {
    let builder = TxBuilder::new(artifact())?;
    let key = SigningKey::from_seed([0xe1; 32]);
    let next = [0xe2; 32];
    let vault = genesis(&builder, 0xe3, link(next, key.public_key()))?;
    let allowance = 80_000_000;
    let intent = Intent::sign(
        &vault,
        key,
        next,
        Mode::Direct,
        versioned_spk(&ordinary_spk()),
        allowance,
    )?;
    let sponsor = Funding::fixture(0xe4, 2_000_000_000);
    let honest = build_batch(&builder, &[Leg::payment(&vault, &intent)], Some(&sponsor))?;
    assert_eq!(fee_of(&honest.tx, &honest.entries), FEE + allowance);

    let redirected = intent
        .append_outputs(
            vault.append(sponsor.append(TxContext::new()), intent.call()),
            &vault,
            1,
        )?
        .output(ordinary_spk(), None, allowance)
        .output(ordinary_spk(), None, sponsor.entry.amount - FEE);
    let rejected = Executed::build(
        &builder,
        &redirected,
        vec![sponsor.entry.clone(), vault.output.utxo.clone()],
    );
    let text = match rejected {
        Ok(_) => panic!("a sponsor fee below the allowance must fail"),
        Err(err) => err.to_string(),
    };
    eprintln!("sponsor redirect reject: {text}");
    assert!(!text.is_empty());
    Ok(())
}
